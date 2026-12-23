use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result, bail};
use midir::{MidiOutput, MidiOutputConnection, MidiOutputPort};
use serde::{Deserialize, Serialize};

use crate::nux_params;

/// Canal MIDI utilisateur par défaut (1-16).
const DEFAULT_MIDI_CHANNEL: u8 = 1;
/// Nombre de canaux MIDI disponibles (1-16).
const MIDI_CHANNEL_COUNT: u8 = 16;
/// Valeur maximale autorisée pour un octet de données MIDI (7 bits).
const MIDI_DATA_MAX: u8 = 0x7F;
/// Valeur maximale autorisée pour le nibble de canal dans l'octet de statut (0-15).
const STATUS_CHANNEL_MAX: u8 = 0x0F;
/// Octet de statut de base Program Change (canal 1 = 0xC0).
const PROGRAM_CHANGE_STATUS: u8 = 0xC0;
/// Octet de statut de base Control Change (canal 1 = 0xB0).
const CONTROL_CHANGE_STATUS: u8 = 0xB0;
/// Tag stable préfixé aux erreurs d'absence/déconnexion du port NUX (tâche 5.1, détection UI).
pub const ERROR_TAG_NO_NUX_PORT: &str = "NUX_NO_PORT";
/// Tag stable préfixé aux erreurs d'initialisation du client MIDI système.
pub const ERROR_TAG_MIDI_INIT: &str = "NUX_MIDI_INIT";
/// Tag stable préfixé aux échecs d'ouverture/envoi sur un port (déconnexion en cours d'utilisation).
pub const ERROR_TAG_SEND_FAILED: &str = "NUX_SEND_FAILED";

/// Canal MIDI couramment utilisé pour l'envoi des messages (1-16).
static CURRENT_MIDI_CHANNEL: AtomicU8 = AtomicU8::new(DEFAULT_MIDI_CHANNEL);

/// Nom du port de sortie MIDI explicitement sélectionné (optionnel).
/// Si `None`, la détection automatique par nom "nux" est utilisée.
static SELECTED_OUTPUT_PORT: OnceLock<Mutex<Option<String>>> = OnceLock::new();

/// Initialise le stockage du port de sortie sélectionné (appelé une seule fois au démarrage).
fn selected_output_port_storage() -> &'static Mutex<Option<String>> {
    SELECTED_OUTPUT_PORT.get_or_init(|| Mutex::new(None))
}

/// Connexion MIDI de sortie maintenue ouverte et réutilisée entre les messages (tâche 5.2).
///
/// Reouvrir le port (`midiOutOpen`/`midiOutClose`) à chaque envoi est coûteux et peut
/// être instable ; la connexion n'est fermée que si le port ciblé change, si un
/// envoi échoue, ou à la fermeture de l'application.
struct CachedMidiOutputConnection {
    /// Nom exact du port MIDI actuellement ouvert.
    port_name: String,
    /// Connexion ouverte vers le port.
    connection: MidiOutputConnection,
}

/// Cache de la connexion MIDI de sortie (verrouillé : la `MidiOutputConnection` est `Send` mais pas `Sync`).
static CACHED_OUTPUT_CONNECTION: OnceLock<Mutex<Option<CachedMidiOutputConnection>>> =
    OnceLock::new();

/// Retourne le cache de la connexion MIDI de sortie (initialisé une seule fois).
fn cached_output_connection_storage() -> &'static Mutex<Option<CachedMidiOutputConnection>> {
    CACHED_OUTPUT_CONNECTION.get_or_init(|| Mutex::new(None))
}

/// Informations sur les ports MIDI détectés sur la machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvailableMidiPorts {
    /// Noms des ports MIDI d'entrée.
    pub inputs: Vec<String>,
    /// Noms des ports MIDI de sortie.
    pub outputs: Vec<String>,
}

/// Retourne la liste des noms des ports MIDI d'entrée disponibles.
pub fn list_input_ports() -> Result<Vec<String>> {
    let midi_in =
        midir::MidiInput::new("RustyNUX").context("Impossible d'initialiser le client MIDI d'entrée")?;
    let mut ports = Vec::new();

    for port in midi_in.ports() {
        let name = midi_in
            .port_name(&port)
            .context("Impossible de lire le nom d'un port MIDI d'entrée")?;
        ports.push(name);
    }

    Ok(ports)
}

/// Retourne la liste des noms des ports MIDI de sortie disponibles.
pub fn list_output_ports() -> Result<Vec<String>> {
    let midi_out = MidiOutput::new("RustyNUX")
        .context("Impossible d'initialiser le client MIDI de sortie")?;
    let mut ports = Vec::new();

    for port in midi_out.ports() {
        let name = midi_out
            .port_name(&port)
            .context("Impossible de lire le nom d'un port MIDI de sortie")?;
        ports.push(name);
    }

    Ok(ports)
}

/// Retourne les ports MIDI d'entrée et de sortie disponibles.
pub fn list_available_ports() -> Result<AvailableMidiPorts> {
    Ok(AvailableMidiPorts {
        inputs: list_input_ports()?,
        outputs: list_output_ports()?,
    })
}

/// Retourne le canal MIDI courant utilisé pour l'envoi des messages (1-16).
pub fn get_midi_channel() -> u8 {
    CURRENT_MIDI_CHANNEL.load(Ordering::Relaxed)
}

/// Configure le canal MIDI utilisé par `send_program_change` et `send_control_change`.
///
/// `channel` est un numéro de canal MIDI utilisateur compris entre 1 et 16.
pub fn set_midi_channel(channel: u8) -> Result<()> {
    validate_midi_channel(channel)?;
    CURRENT_MIDI_CHANNEL.store(channel, Ordering::Relaxed);
    log::info!(target: "midi", "Canal MIDI configuré: {channel}");
    Ok(())
}

/// Retourne le nom du port de sortie MIDI actuellement sélectionné, s'il a été défini explicitement.
pub fn get_selected_output_port() -> Option<String> {
    selected_output_port_storage()
        .lock()
        .ok()
        .and_then(|guard| guard.clone())
}

/// Définit le port de sortie MIDI à utiliser pour l'envoi des messages.
///
/// `port_name` doit correspondre exactement au nom d'un port de sortie disponible (tel que retourné par `list_output_ports()`).
/// Passer `None` réactive la détection automatique par nom "nux".
pub fn set_selected_output_port(port_name: Option<String>) -> Result<()> {
    // Si un nom est fourni, on vérifie qu'il existe dans les ports disponibles
    if let Some(ref name) = port_name {
        let ports = list_output_ports()?;
        if !ports.iter().any(|p| p == name) {
            bail!("Port de sortie MIDI introuvable: {name}");
        }
    }
    store_selected_output_port(port_name)
}

/// Stocke le port de sortie sélectionné sans vérifier son existence (chemin interne,
/// utilisé par les tests ; l'API publique `set_selected_output_port` vérifie le nom).
fn store_selected_output_port(port_name: Option<String>) -> Result<()> {
    let mut guard = selected_output_port_storage()
        .lock()
        .map_err(|_| anyhow::anyhow!("Impossible de verrouiller le port de sortie sélectionné"))?;

    match &port_name {
        Some(name) => log::info!(target: "midi", "Port de sortie MIDI sélectionné: « {name} »"),
        None => log::info!(
            target: "midi",
            "Port de sortie MIDI: sélection réinitialisée, auto-détection NUX réactivée"
        ),
    }
    *guard = port_name;
    Ok(())
}

/// État de connexion de l'ampli NUX, sérialisable pour l'affichage et les alertes UI (tâche 5.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NuxConnectionStatus {
    /// Un port de sortie MIDI NUX est actuellement détecté sur la machine.
    pub nux_port_available: bool,
    /// Nom du port NUX détecté, s'il est disponible.
    pub detected_nux_port: Option<String>,
    /// Port de sortie explicitement sélectionné, s'il y en a un.
    pub selected_port: Option<String>,
    /// Le port effectif (sélectionné, ou détecté sinon) est disponible.
    pub effective_port_available: bool,
    /// Conseil actionnable pour l'utilisateur, en cas de port absent/déconnecté.
    pub advice: Option<String>,
}

/// Retourne l'état de connexion de l'ampli NUX (tâche 5.1).
///
/// L'absence d'ampli n'est pas une erreur : elle est signalée par `nux_port_available`
/// et le conseil `advice` (tag `NUX_NO_PORT`). L'appel n'échoue que si le client MIDI
/// système ne peut pas être initialisé (tag `NUX_MIDI_INIT`).
pub fn check_nux_connection() -> Result<NuxConnectionStatus> {
    let midi_out = MidiOutput::new("RustyNUX").map_err(|error| {
        tagged_error(
            ERROR_TAG_MIDI_INIT,
            &format!(
                "Impossible d'initialiser le client MIDI de sortie ({error}). \
                 Vérifiez les pilotes système puis réessayez."
            ),
        )
    })?;

    let mut outputs = Vec::new();
    for port in midi_out.ports() {
        let name = midi_out
            .port_name(&port)
            .context("Impossible de lire le nom d'un port MIDI de sortie")?;
        outputs.push(name);
    }

    let selected = get_selected_output_port();
    let status = build_connection_status(&outputs, &selected);
    log::debug!(
        target: "midi",
        "Scan des ports MIDI de sortie: {} port(s), NUX disponible: {}, port effectif disponible: {}",
        outputs.len(),
        status.nux_port_available,
        status.effective_port_available
    );
    Ok(status)
}

/// Calcule l'état de connexion à partir des ports de sortie disponibles et du port sélectionné.
fn build_connection_status(outputs: &[String], selected: &Option<String>) -> NuxConnectionStatus {
    let detected_nux_port = outputs
        .iter()
        .find(|name| is_nux_port_name(name))
        .cloned();

    let effective_port_available = selected
        .as_ref()
        .or(detected_nux_port.as_ref())
        .is_some_and(|port| outputs.iter().any(|name| name == port));

    let advice = if effective_port_available {
        None
    } else if let Some(port) = selected.as_ref() {
        Some(format!(
            "{ERROR_TAG_NO_NUX_PORT}: Le port sélectionné « {port} » n'est plus disponible (ampli déconnecté ?). \
             Rebranchez le câble USB ou sélectionnez un port existant (set_selected_output_port)."
        ))
    } else {
        Some(format!(
            "{ERROR_TAG_NO_NUX_PORT}: Aucun port MIDI de sortie NUX détecté (ampli déconnecté ?). \
             Rebranchez le câble USB (port attendu : NUX NGA-20 MIDI OUT) puis réessayez."
        ))
    };

    NuxConnectionStatus {
        nux_port_available: detected_nux_port.is_some(),
        detected_nux_port,
        selected_port: selected.clone(),
        effective_port_available,
        advice,
    }
}

/// Construit une erreur `anyhow` préfixée d'un tag stable pour la détection côté UI (tâche 5.1).
fn tagged_error(tag: &str, message: &str) -> anyhow::Error {
    anyhow::anyhow!("{tag}: {message}")
}

/// Envoie un message MIDI Program Change au NUX Mighty connecté sur le canal configuré.
///
/// `id` est le numéro de programme MIDI (0-127).
pub fn send_program_change(id: u8) -> Result<()> {
    send_program_change_on_configured_channel_with(id, send_to_nux_output)
}

/// Envoie un message MIDI Program Change sur le canal spécifié (1-16).
///
/// `id` est le numéro de programme MIDI (0-127).
pub fn send_program_change_on_channel(channel: u8, id: u8) -> Result<()> {
    send_program_change_with(channel, id, send_to_nux_output)
}

/// Envoie un message MIDI Control Change au NUX Mighty connecté sur le canal configuré.
///
/// `id` est le numéro de contrôleur MIDI (0-127) et `val` sa valeur (0-127).
pub fn send_control_change(id: u8, val: u8) -> Result<()> {
    send_control_change_on_configured_channel_with(id, val, send_to_nux_output)
}

/// Envoie un message MIDI Control Change sur le canal spécifié (1-16).
///
/// `id` est le numéro de contrôleur MIDI (0-127) et `val` sa valeur (0-127).
pub fn send_control_change_on_channel(channel: u8, id: u8, val: u8) -> Result<()> {
    send_control_change_with(channel, id, val, send_to_nux_output)
}

/// Sélectionne un channel (1-7) et une scène (1-3) du NUX Mighty 20 MKII sur le canal configuré.
///
/// Séquence observée sur matériel : Program Change `channel × 3 + scène` puis `CC #76`
/// avec la valeur de scène (0-2).
pub fn send_channel_scene(channel: u8, scene: u8) -> Result<()> {
    send_channel_scene_with(get_midi_channel(), channel, scene, send_to_nux_output)
}

/// Construit et transmet la séquence Program Change + CC Pro Scene à l'émetteur fourni.
fn send_channel_scene_with<F>(midi_channel: u8, channel: u8, scene: u8, sender: F) -> Result<()>
where
    F: Fn(&[u8]) -> Result<()>,
{
    let program = nux_params::channel_scene_to_program(channel, scene)?;
    let scene_value = nux_params::scene_user_to_midi(scene)?;
    let program_change = build_program_change(midi_channel, program)?;
    let pro_scene = build_control_change(midi_channel, nux_params::CC_PRO_SCENE, scene_value)?;
    sender(&program_change)?;
    sender(&pro_scene)
}

/// Construit et transmet un Program Change sur le canal configuré à l'émetteur fourni.
fn send_program_change_on_configured_channel_with<F>(id: u8, sender: F) -> Result<()>
where
    F: FnOnce(&[u8]) -> Result<()>,
{
    send_program_change_with(get_midi_channel(), id, sender)
}

/// Construit et transmet un Control Change sur le canal configuré à l'émetteur fourni.
fn send_control_change_on_configured_channel_with<F>(id: u8, val: u8, sender: F) -> Result<()>
where
    F: FnOnce(&[u8]) -> Result<()>,
{
    send_control_change_with(get_midi_channel(), id, val, sender)
}

/// Construit et transmet un Program Change à l'émetteur fourni (canal 1-16).
fn send_program_change_with<F>(channel: u8, id: u8, sender: F) -> Result<()>
where
    F: FnOnce(&[u8]) -> Result<()>,
{
    let message = build_program_change(channel, id)?;
    sender(&message)
}

/// Construit et transmet un Control Change à l'émetteur fourni (canal 1-16).
fn send_control_change_with<F>(channel: u8, id: u8, val: u8, sender: F) -> Result<()>
where
    F: FnOnce(&[u8]) -> Result<()>,
{
    let message = build_control_change(channel, id, val)?;
    sender(&message)
}

/// Construit les octets d'un Program Change pour un canal utilisateur (1-16).
fn build_program_change(channel: u8, program: u8) -> Result<[u8; 2]> {
    program_change_message(channel_to_status_nibble(channel)?, program)
}

/// Construit les octets d'un Control Change pour un canal utilisateur (1-16).
fn build_control_change(channel: u8, controller: u8, value: u8) -> Result<[u8; 3]> {
    control_change_message(channel_to_status_nibble(channel)?, controller, value)
}

/// Construit les octets d'un message Program Change à partir du nibble de canal (0-15).
fn program_change_message(channel: u8, program: u8) -> Result<[u8; 2]> {
    validate_status_channel(channel)?;
    validate_data_byte("program", program)?;
    Ok([PROGRAM_CHANGE_STATUS | channel, program])
}

/// Construit les octets d'un message Control Change à partir du nibble de canal (0-15).
fn control_change_message(channel: u8, controller: u8, value: u8) -> Result<[u8; 3]> {
    validate_status_channel(channel)?;
    validate_data_byte("controller", controller)?;
    validate_data_byte("value", value)?;
    Ok([CONTROL_CHANGE_STATUS | channel, controller, value])
}

/// Vérifie qu'un numéro de canal MIDI utilisateur est dans l'intervalle valide (1-16).
fn validate_midi_channel(channel: u8) -> Result<()> {
    if channel == 0 || channel > MIDI_CHANNEL_COUNT {
        bail!("Canal MIDI invalide: {channel} (attendu 1-16)");
    }
    Ok(())
}

/// Convertit un canal MIDI utilisateur (1-16) en nibble de statut (0-15).
fn channel_to_status_nibble(channel: u8) -> Result<u8> {
    validate_midi_channel(channel)?;
    Ok(channel - 1)
}

/// Vérifie qu'un nibble de canal dans l'octet de statut est valide (0-15).
fn validate_status_channel(channel: u8) -> Result<()> {
    if channel > STATUS_CHANNEL_MAX {
        bail!("Nibble de canal MIDI invalide: {channel} (attendu 0-15)");
    }
    Ok(())
}

/// Vérifie qu'un octet de données MIDI est dans l'intervalle valide (0-127).
fn validate_data_byte(name: &str, value: u8) -> Result<()> {
    if value > MIDI_DATA_MAX {
        bail!("Valeur MIDI invalide pour {name}: {value} (attendu 0-127)");
    }
    Ok(())
}

/// Envoie le message MIDI fourni vers le port de sortie ciblé (sélectionné, ou détecté automatiquement).
///
/// La connexion du port est mise en cache (tâche 5.2) pour éviter de le réouvrir à
/// chaque message ; en cas d'échec d'envoi, le cache est purgé pour que le message
/// suivant re-tente l'ouverture du port.
fn send_to_nux_output(message: &[u8]) -> Result<()> {
    let target_name = resolve_target_output_port_name()?;
    let description = describe_midi_message(message);

    let mut cache = cached_output_connection_storage()
        .lock()
        .map_err(|_| anyhow::anyhow!("verrou du cache de connexion MIDI de sortie indisponible"))?;

    let connection = open_cached_output_connection(&mut cache, &target_name)?;
    let result = connection.send(message);

    match &result {
        Ok(_) => log::info!(
            target: "midi",
            "MIDI TX: {description} → port « {target_name} »"
        ),
        Err(error) => {
            // Un envoi en échec invalide la connexion en cache (port possiblement déconnecté) :
            // on purge le cache pour que le message suivant relance l'ouverture du port.
            log::warn!(
                target: "midi",
                "MIDI TX: échec d'envoi de {description} → port « {target_name} » ({error}) — \
                 cache de la connexion purgé, le port sera réouvert au prochain envoi"
            );
            cache.take();
        }
    }

    result.map_err(|error| {
        tagged_error(
            ERROR_TAG_SEND_FAILED,
            &format!(
                "Impossible d'envoyer le message MIDI sur « {target_name} » ({error}). \
                 L'ampli a peut-être été déconnecté : vérifiez le câble USB."
            ),
        )
    })
}

/// Résout le nom du port de sortie visé par les envois (tâche 3.6).
///
/// Renvoie le port explicitement sélectionné (`set_selected_output_port`) s'il est défini,
/// sinon le premier port NUX détecté par nom. Échoue avec le tag `NUX_NO_PORT`
/// si aucun port NUX n'est détecté.
fn resolve_target_output_port_name() -> Result<String> {
    if let Some(selected) = get_selected_output_port() {
        return Ok(selected);
    }

    let midi_out = MidiOutput::new("RustyNUX").map_err(|error| {
        tagged_error(
            ERROR_TAG_MIDI_INIT,
            &format!("Impossible d'initialiser le client MIDI de sortie ({error})."),
        )
    })?;

    for port in midi_out.ports() {
        let name = midi_out
            .port_name(&port)
            .context("Impossible de lire le nom d'un port MIDI de sortie")?;
        if is_nux_port_name(&name) {
            return Ok(name);
        }
    }

    bail!(
        "{ERROR_TAG_NO_NUX_PORT}: Aucun port MIDI de sortie NUX détecté (ampli déconnecté ?). \
         Rebranchez le câble USB (port attendu : NUX NGA-20 MIDI OUT) puis réessayez."
    )
}

/// S'assure que le port cible est ouvert dans le cache (tâche 5.2) et renvoie sa connexion.
///
/// Réutilise la connexion existante si elle pointe déjà vers le port cible ; sinon,
/// ferme l'ancienne connexion (s'il y en a une) et ouvre le port cible.
fn open_cached_output_connection<'a>(
    cache: &'a mut Option<CachedMidiOutputConnection>,
    target_name: &str,
) -> Result<&'a mut MidiOutputConnection> {
    if !cache
        .as_ref()
        .is_some_and(|cached| cached.port_name == target_name)
    {
        // Ferme l'ancien port éventuel, puis ouvre le port cible avec un client frais.
        if let Some(cached) = cache.take() {
            log::debug!(
                target: "midi",
                "Fermeture de la connexion MIDI de sortie: « {} »",
                cached.port_name
            );
            cached.connection.close();
        }

        let midi_out = MidiOutput::new("RustyNUX").map_err(|error| {
            tagged_error(
                ERROR_TAG_MIDI_INIT,
                &format!("Impossible d'initialiser le client MIDI de sortie ({error})."),
            )
        })?;
        let port = find_output_port_by_name(&midi_out, target_name)?;
        let connection = midi_out.connect(&port, "rustynux-output").map_err(|error| {
            tagged_error(
                ERROR_TAG_SEND_FAILED,
                &format!(
                    "Impossible d'ouvrir le port MIDI de sortie « {target_name} » ({error}). \
                     L'ampli a peut-être été déconnecté : rebranchez le câble USB puis réessayez."
                ),
            )
        })?;
        log::info!(target: "midi", "Ouverture de la connexion MIDI de sortie: « {target_name} »");

        *cache = Some(CachedMidiOutputConnection {
            port_name: target_name.to_string(),
            connection,
        });
    }

    cache
        .as_mut()
        .map(|cached| &mut cached.connection)
        .ok_or_else(|| anyhow::anyhow!("Connexion MIDI de sortie manquante dans le cache (invariant interne)"))
}

/// Recherche un port de sortie MIDI par son nom exact.
fn find_output_port_by_name(midi_out: &MidiOutput, port_name: &str) -> Result<MidiOutputPort> {
    for port in midi_out.ports() {
        let name = midi_out
            .port_name(&port)
            .context("Impossible de lire le nom d'un port MIDI de sortie")?;
        if name == port_name {
            return Ok(port);
        }
    }

    bail!(
        "{ERROR_TAG_NO_NUX_PORT}: Port de sortie MIDI '{port_name}' introuvable (ampli déconnecté ?). \
         Rebranchez le câble USB ou sélectionnez un port existant (set_selected_output_port)."
    )
}

/// Indique si un nom de port MIDI correspond vraisemblablement à un appareil NUX.
fn is_nux_port_name(name: &str) -> bool {
    name.to_lowercase().contains("nux")
}

/// Retourne le canal MIDI utilisateur (1-16) encodé dans le nibble de canal d'un octet de statut.
fn user_channel_of_status(status: u8) -> u8 {
    (status & STATUS_CHANNEL_MAX) + 1
}

/// Décrit un message MIDI envoyé pour le journal de validation matérielle (tâche 5.3).
///
/// La description inclut le type de message (PC/CC), le canal MIDI, la valeur brute et le
/// paramètre logique (table `nux_params`) ou le mapping channel/scène pour un programme NUX.
fn describe_midi_message(message: &[u8]) -> String {
    match message.first() {
        None => "message vide".to_string(),
        Some(&status) => {
            let channel = user_channel_of_status(status);
            let content = match status & 0xF0 {
                PROGRAM_CHANGE_STATUS => {
                    let program = message.get(1).copied().unwrap_or(0);
                    describe_program_change(program)
                }
                CONTROL_CHANGE_STATUS => {
                    let control = message.get(1).copied().unwrap_or(0);
                    let value = message.get(2).copied().unwrap_or(0);
                    describe_control_change(control, value)
                }
                _ => format!("message non identifié (octets {})", hex_bytes(message)),
            };
            format!("canal {channel} | {content}")
        }
    }
}

/// Décrit un Program Change avec le mapping preset NUX (channel 1-7 × scène 1-3, PC 0-20).
fn describe_program_change(program: u8) -> String {
    match nux_params::program_to_channel_scene(program) {
        Ok((channel, scene)) => format!("PC {program} (preset channel {channel}, scène {scene})"),
        Err(_) => format!("PC {program} (hors plage NUX 0-20)"),
    }
}

/// Décrit un Control Change avec l'identifiant du paramètre logique (table `nux_params`).
fn describe_control_change(control: u8, value: u8) -> String {
    let param = nux_params::param_name(control);
    format!("CC {control} ({param}) = {value}")
}

/// Formate des octets en hexadécimal espacé pour le journal (ex. `C0 03`).
fn hex_bytes(message: &[u8]) -> String {
    message
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    /// Sérialise les tests qui modifient le canal MIDI global.
    static CHANNEL_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn list_available_ports_does_not_panic() {
        // Le résultat dépend du matériel connecté, mais l'appel ne doit pas échouer.
        let result = list_available_ports();
        assert!(result.is_ok());
    }

    #[test]
    fn program_change_message_builds_expected_bytes() {
        assert_eq!(program_change_message(0, 5).ok(), Some([0xC0, 5]));
    }

    #[test]
    fn control_change_message_builds_expected_bytes() {
        assert_eq!(control_change_message(0, 10, 127).ok(), Some([0xB0, 10, 127]));
    }

    #[test]
    fn messages_use_channel_in_status_byte() {
        assert_eq!(program_change_message(2, 1).ok().map(|m| m[0]), Some(0xC2));
        assert_eq!(control_change_message(2, 1, 2).ok().map(|m| m[0]), Some(0xB2));
    }

    #[test]
    fn message_builders_reject_out_of_range_values() {
        let program = program_change_message(0, 128);
        let control_id = control_change_message(0, 128, 0);
        let control_val = control_change_message(0, 0, 128);
        let channel = control_change_message(16, 0, 0);

        assert!(program.is_err());
        assert!(control_id.is_err());
        assert!(control_val.is_err());
        assert!(channel.is_err());
    }

    #[test]
    fn channel_to_status_nibble_converts_user_channels() {
        assert_eq!(channel_to_status_nibble(1).ok(), Some(0));
        assert_eq!(channel_to_status_nibble(16).ok(), Some(15));
        assert!(channel_to_status_nibble(0).is_err());
        assert!(channel_to_status_nibble(17).is_err());
    }

    #[test]
    fn set_midi_channel_updates_configured_channel() {
        let _guard = CHANNEL_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        assert!(set_midi_channel(7).is_ok());
        assert_eq!(get_midi_channel(), 7);

        // Restaure le canal par défaut pour ne pas affecter les autres tests.
        assert!(set_midi_channel(DEFAULT_MIDI_CHANNEL).is_ok());
        assert_eq!(get_midi_channel(), DEFAULT_MIDI_CHANNEL);
    }

    #[test]
    fn set_midi_channel_rejects_out_of_range_channels() {
        let _guard = CHANNEL_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        assert!(set_midi_channel(0).is_err());
        assert!(set_midi_channel(17).is_err());
        assert_eq!(get_midi_channel(), DEFAULT_MIDI_CHANNEL);
    }

    #[test]
    fn configured_channel_is_used_to_build_messages() {
        let _guard = CHANNEL_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        assert!(set_midi_channel(4).is_ok());
        let Ok(nibble) = channel_to_status_nibble(get_midi_channel()) else {
            panic!("le canal configuré doit être valide");
        };
        assert_eq!(program_change_message(nibble, 3).ok(), Some([0xC3, 3]));
        assert_eq!(control_change_message(nibble, 7, 100).ok(), Some([0xB3, 7, 100]));

        assert!(set_midi_channel(DEFAULT_MIDI_CHANNEL).is_ok());
    }

    #[test]
    fn explicit_channel_senders_reject_invalid_values_before_port_access() {
        assert!(send_program_change_on_channel(0, 1).is_err());
        assert!(send_program_change_on_channel(17, 1).is_err());
        assert!(send_program_change_on_channel(1, 128).is_err());
        assert!(send_control_change_on_channel(0, 1, 1).is_err());
        assert!(send_control_change_on_channel(17, 1, 1).is_err());
        assert!(send_control_change_on_channel(1, 1, 128).is_err());
    }

    #[test]
    fn detects_nux_port_name_case_insensitively() {
        assert!(is_nux_port_name("NUX NGA-20 MIDI OUT"));
        assert!(is_nux_port_name("nux device"));
        assert!(!is_nux_port_name("Microsoft GS Wavetable Synth"));
    }

    #[test]
    fn connection_status_flags_missing_nux_port_with_actionable_advice() {
        let status =
            build_connection_status(&["Microsoft GS Wavetable Synth".to_string()], &None);

        assert!(!status.nux_port_available);
        assert!(!status.effective_port_available);
        assert!(status.detected_nux_port.is_none());
        assert!(status.selected_port.is_none());
        assert!(status
            .advice
            .as_deref()
            .is_some_and(|advice| advice.contains(ERROR_TAG_NO_NUX_PORT)));
    }

    #[test]
    fn connection_status_reports_detected_nux_port_without_advice() {
        let status = build_connection_status(&["NUX NGA-20 MIDI OUT".to_string()], &None);

        assert!(status.nux_port_available);
        assert!(status.effective_port_available);
        assert_eq!(
            status.detected_nux_port.as_deref(),
            Some("NUX NGA-20 MIDI OUT")
        );
        assert!(status.advice.is_none());
    }

    #[test]
    fn connection_status_flags_selected_port_missing_from_outputs() {
        let status = build_connection_status(&[], &Some("NUX NGA-20 MIDI OUT".to_string()));

        assert!(!status.effective_port_available);
        assert!(status
            .advice
            .as_deref()
            .is_some_and(|advice| {
                advice.contains(ERROR_TAG_NO_NUX_PORT) && advice.contains("NUX NGA-20 MIDI OUT")
            }));
    }

    #[test]
    fn check_nux_connection_reports_without_panic() {
        // Le résultat dépend du matériel connecté, mais l'appel ne doit pas échouer.
        assert!(check_nux_connection().is_ok());
    }

    /// Sérialise les tests qui modifient le port de sortie sélectionné.
    static SELECTED_PORT_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn resolve_target_output_port_name_prefers_selected_port() {
        let _guard = SELECTED_PORT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        // Chemin sélectionné : aucun client MIDI ni énumération de ports n'est nécessaire.
        store_selected_output_port(Some("NUX NGA-20 MIDI OUT".to_string())).ok();
        let name = resolve_target_output_port_name();
        assert_eq!(name.ok(), Some("NUX NGA-20 MIDI OUT".to_string()));

        // Restaure la détection automatique pour ne pas affecter les autres tests.
        store_selected_output_port(None).ok();
        let auto = resolve_target_output_port_name();
        let auto_ok = match &auto {
            Ok(name) => is_nux_port_name(name),
            Err(error) => error
                .to_string()
                .contains(ERROR_TAG_NO_NUX_PORT)
                || error.to_string().contains(ERROR_TAG_MIDI_INIT),
        };
        assert!(
            auto_ok,
            "la détection automatique doit renvoyer un port NUX ou un tag d'erreur stable, résultat: {auto:?}"
        );
    }

    #[test]
    fn set_selected_output_port_rejects_unknown_port() {
        let _guard = SELECTED_PORT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        let result = set_selected_output_port(Some("PORT MIDI INEXISTANT 12345".to_string()));
        assert!(result.is_err());
        assert_eq!(get_selected_output_port(), None);
    }

    /// Enregistre les octets transmis à l'émetteur pour vérifier le message complet.
    fn capture_sent_bytes<F>(send: F) -> Result<Vec<u8>>
    where
        F: FnOnce(&dyn Fn(&[u8]) -> Result<()>) -> Result<()>,
    {
        let captured = std::cell::RefCell::new(Vec::new());
        let emitter = |bytes: &[u8]| -> Result<()> {
            captured.borrow_mut().extend_from_slice(bytes);
            Ok(())
        };
        send(&emitter)?;
        Ok(captured.into_inner())
    }

    #[test]
    fn program_change_sender_emits_expected_bytes() {
        let cases: [(u8, u8, [u8; 2]); 5] = [
            (1, 0, [0xC0, 0x00]),
            (1, 5, [0xC0, 0x05]),
            (1, 127, [0xC0, 0x7F]),
            (10, 42, [0xC9, 42]),
            (16, 127, [0xCF, 0x7F]),
        ];

        for (channel, id, expected) in cases {
            let sent = capture_sent_bytes(|emitter| send_program_change_with(channel, id, emitter));
            assert_eq!(sent.ok(), Some(expected.to_vec()));
        }
    }

    #[test]
    fn control_change_sender_emits_expected_bytes() {
        let cases: [(u8, u8, u8, [u8; 3]); 5] = [
            (1, 0, 0, [0xB0, 0x00, 0x00]),
            (1, 7, 100, [0xB0, 0x07, 100]),
            (1, 127, 127, [0xB0, 0x7F, 0x7F]),
            (10, 71, 64, [0xB9, 71, 64]),
            (16, 10, 127, [0xBF, 0x0A, 0x7F]),
        ];

        for (channel, id, val, expected) in cases {
            let sent =
                capture_sent_bytes(|emitter| send_control_change_with(channel, id, val, emitter));
            assert_eq!(sent.ok(), Some(expected.to_vec()));
        }
    }

    #[test]
    fn configured_channel_senders_emit_expected_bytes() {
        let _guard = CHANNEL_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        assert!(set_midi_channel(4).is_ok());
        let program = capture_sent_bytes(|emitter| {
            send_program_change_on_configured_channel_with(9, emitter)
        });
        let control = capture_sent_bytes(|emitter| {
            send_control_change_on_configured_channel_with(7, 100, emitter)
        });

        assert_eq!(program.ok(), Some(vec![0xC3, 9]));
        assert_eq!(control.ok(), Some(vec![0xB3, 7, 100]));

        assert!(set_midi_channel(DEFAULT_MIDI_CHANNEL).is_ok());
    }

    #[test]
    fn channel_scene_sends_program_change_then_pro_scene() {
        let sent = capture_sent_bytes(|emitter| send_channel_scene_with(1, 1, 2, emitter));
        assert_eq!(sent.ok(), Some(vec![0xC0, 0x01, 0xB0, 0x4C, 0x01]));

        let sent = capture_sent_bytes(|emitter| send_channel_scene_with(1, 7, 3, emitter));
        assert_eq!(sent.ok(), Some(vec![0xC0, 0x14, 0xB0, 0x4C, 0x02]));

        let sent = capture_sent_bytes(|emitter| send_channel_scene_with(10, 2, 1, emitter));
        assert_eq!(sent.ok(), Some(vec![0xC9, 0x03, 0xB9, 0x4C, 0x00]));
    }

    #[test]
    fn channel_scene_rejects_invalid_values_without_emitting() {
        for (channel, scene) in [(0, 1), (8, 1), (1, 0), (1, 4)] {
            let sent = capture_sent_bytes(|emitter| send_channel_scene_with(1, channel, scene, emitter));
            assert!(sent.is_err());
        }
    }

    #[test]
    fn user_channel_of_status_decodes_status_nibble() {
        assert_eq!(user_channel_of_status(0xC0), 1);
        assert_eq!(user_channel_of_status(0xC9), 10);
        assert_eq!(user_channel_of_status(0xCF), 16);
        assert_eq!(user_channel_of_status(0xB1), 2);
        assert_eq!(user_channel_of_status(0xD0), 1);
    }

    #[test]
    fn describe_midi_message_identifies_program_change_with_preset_mapping() {
        assert_eq!(
            describe_midi_message(&[0xC0, 3]),
            "canal 1 | PC 3 (preset channel 2, scène 1)"
        );
        assert_eq!(
            describe_midi_message(&[0xC9, 20]),
            "canal 10 | PC 20 (preset channel 7, scène 3)"
        );
        assert_eq!(
            describe_midi_message(&[0xC0, 21]),
            "canal 1 | PC 21 (hors plage NUX 0-20)"
        );
    }

    #[test]
    fn describe_midi_message_identifies_control_change_with_logical_param() {
        assert_eq!(describe_midi_message(&[0xB0, 73, 64]), "canal 1 | CC 73 (MASTER) = 64");
        assert_eq!(describe_midi_message(&[0xB1, 23, 127]), "canal 2 | CC 23 (AMP_KNOB_1) = 127");
        assert_eq!(describe_midi_message(&[0xB0, 76, 2]), "canal 1 | CC 76 (PRO_SCENE) = 2");
    }

    #[test]
    fn describe_midi_message_falls_back_to_hex_for_unknown_or_empty() {
        assert_eq!(
            describe_midi_message(&[0xD0, 1, 2]),
            "canal 1 | message non identifié (octets D0 01 02)"
        );
        assert_eq!(describe_midi_message(&[]), "message vide");
    }

    #[test]
    fn hex_bytes_formats_uppercase_with_spaces() {
        assert_eq!(hex_bytes(&[0xC0, 3]), "C0 03");
        assert_eq!(hex_bytes(&[0xB0, 73, 64]), "B0 49 40");
        assert_eq!(hex_bytes(&[]), "");
    }

    #[test]
    fn senders_do_not_emit_invalid_messages() {
        let invalid_program = [
            (0, 1),
            (17, 1),
            (1, 128),
            (16, 255),
        ];
        for (channel, id) in invalid_program {
            let sent = capture_sent_bytes(|emitter| send_program_change_with(channel, id, emitter));
            assert!(sent.is_err());
            assert_eq!(sent.ok(), None);
        }

        let invalid_control = [
            (0, 1, 1),
            (17, 1, 1),
            (1, 128, 0),
            (16, 0, 128),
        ];
        for (channel, id, val) in invalid_control {
            let sent =
                capture_sent_bytes(|emitter| send_control_change_with(channel, id, val, emitter));
            assert!(sent.is_err());
            assert_eq!(sent.ok(), None);
        }
    }
}
