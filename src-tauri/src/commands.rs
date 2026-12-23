use std::sync::Mutex;

use tauri::State;

use crate::amp_state::AmpState;
use crate::midi;
use crate::nux_params;
use crate::protocol::{self, ParameterProtocolStatus};

/// État partagé de l'ampli géré par Tauri.
pub type SharedAmpState = Mutex<AmpState>;

/// Retourne l'état courant connu de l'ampli.
#[tauri::command]
pub fn get_amp_state(state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let guard = state
        .lock()
        .map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    Ok(guard.clone())
}

/// Sélectionne un channel (1-7) et une Pro Scene (1-3) via Program Change + CC #76, puis met à jour l'état.
#[tauri::command]
pub fn change_channel_scene(
    channel: u8,
    scene: u8,
    state: State<'_, SharedAmpState>,
) -> Result<AmpState, String> {
    if let Ok(program) = nux_params::channel_scene_to_program(channel, scene) {
        log::debug!(
            target: "midi_command",
            "Commande change_channel_scene: channel {channel} / scène {scene} → PC {program} + CC #76"
        );
    }
    midi::send_channel_scene(channel, scene).map_err(|error| error.to_string())?;

    let mut guard = state
        .lock()
        .map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard
        .set_channel_scene(channel, scene)
        .map_err(|error| error.to_string())?;
    Ok(guard.clone())
}

/// Envoie un Control Change MIDI brut (diagnostic).
///
/// `control` et `value` sont des octets MIDI 7 bits (0-127). Préférer `set_parameter`
/// pour les paramètres documentés : il convertit la plage UI et refuse les index non envoyables.
#[tauri::command]
pub fn change_control_parameter(control: u8, value: u8) -> Result<(), String> {
    log::debug!(
        target: "midi_command",
        "Commande change_control_parameter: CC {control} = {value} ({})",
        nux_params::param_name(control)
    );
    midi::send_control_change(control, value).map_err(|error| error.to_string())
}

/// Règle le volume master (index interne 73, valeur MIDI brute 0-127) puis met à jour l'état.
///
/// Confirmé sur matériel : `CC 73 = value` agit sur le volume master.
#[tauri::command]
pub fn set_master_volume(value: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    log::debug!(
        target: "midi_command",
        "Commande set_master_volume: valeur brute {value} (CC {control})",
        control = nux_params::INDEX_MASTER
    );
    midi::send_control_change(nux_params::INDEX_MASTER, value).map_err(|error| error.to_string())?;

    let mut guard = state
        .lock()
        .map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard
        .set_master(value)
        .map_err(|error| error.to_string())?;
    Ok(guard.clone())
}

/// Règle un paramètre documenté (index 0-127) à une valeur UI (0-100 ou plage propre au paramètre).
///
/// Envoie `CC index = valeur brute` (hypothèse CC = index confirmée sur matériel). Renvoie la valeur brute envoyée.
#[tauri::command]
pub fn set_parameter(index: u8, ui_value: u8) -> Result<u8, String> {
    let raw = nux_params::parameter_cc_value(index, ui_value).map_err(|error| error.to_string())?;
    log::debug!(
        target: "midi_command",
        "Commande set_parameter: index {index} ({param}) valeur UI {ui_value} → valeur brute {raw}",
        param = nux_params::param_name(index)
    );
    midi::send_control_change(index, raw).map_err(|error| error.to_string())?;
    Ok(raw)
}

/// Retourne l'état de validation du protocole d'application des paramètres.
///
/// Permet au frontend d'afficher clairement ce qui est confirmé vs expérimental.
#[tauri::command]
pub fn get_parameter_protocol_status() -> ParameterProtocolStatus {
    protocol::parameter_protocol_status()
}

/// Retourne la liste des ports MIDI d'entrée et de sortie disponibles.
#[tauri::command]
pub fn get_available_ports() -> Result<midi::AvailableMidiPorts, String> {
    midi::list_available_ports().map_err(|error| error.to_string())
}

/// Retourne le nom du port de sortie MIDI explicitement sélectionné.
///
/// `None` si la détection automatique (premier port contenant `nux`) est utilisée.
#[tauri::command]
pub fn get_selected_output_port() -> Option<String> {
    midi::get_selected_output_port()
}

/// Sélectionne explicitement le port de sortie MIDI utilisé pour les envois.
///
/// `port_name` doit correspondre exactement à un port retourné par `get_available_ports`.
/// Passer `null` (None) réactive la détection automatique par nom `nux`.
#[tauri::command]
pub fn set_selected_output_port(port_name: Option<String>) -> Result<Option<String>, String> {
    midi::set_selected_output_port(port_name).map_err(|error| error.to_string())?;
    Ok(midi::get_selected_output_port())
}

/// Retourne l'état de connexion de l'ampli NUX (tâche 5.1).
///
/// L'UI l'utilise pour afficher une alerte claire en cas de déconnexion USB/absence
/// du port NUX (tag `NUX_NO_PORT` dans `advice`) et pour le re-scan périodique.
/// L'appel n'échoue que si le client MIDI système est indisponible (tag `NUX_MIDI_INIT`).
#[tauri::command]
pub fn get_nux_connection_status() -> Result<midi::NuxConnectionStatus, String> {
    midi::check_nux_connection().map_err(|error| error.to_string())
}

/// Retourne le canal MIDI utilisateur actuellement configuré (1-16).
#[tauri::command]
pub fn get_midi_channel() -> u8 {
    midi::get_midi_channel()
}

/// Configure le canal MIDI utilisateur utilisé pour les envois (1-16).
#[tauri::command]
pub fn set_midi_channel(channel: u8) -> Result<u8, String> {
    midi::set_midi_channel(channel).map_err(|error| error.to_string())?;
    Ok(midi::get_midi_channel())
}

/// Règle l'activation de la boîte à rythmes (index 77, UI 0/1 → brut 0/127).
#[tauri::command]
pub fn set_drum_enabled(enabled: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_DRUM_ENABLE, enabled).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_DRUM_ENABLE, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_drum_enabled(enabled).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le niveau de la boîte à rythmes (index 79, UI 0-100).
#[tauri::command]
pub fn set_drum_level(level: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_DRUM_LEVEL, level).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_DRUM_LEVEL, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_drum_level(level).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle les EQ de la boîte à rythmes (index 106/107/108, UI 0-100).
#[tauri::command]
pub fn set_drum_eq(bass: u8, middle: u8, treble: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw_bass = nux_params::parameter_cc_value(nux_params::INDEX_DRUM_BASS, bass).map_err(|e| e.to_string())?;
    let raw_middle = nux_params::parameter_cc_value(nux_params::INDEX_DRUM_MIDDLE, middle).map_err(|e| e.to_string())?;
    let raw_treble = nux_params::parameter_cc_value(nux_params::INDEX_DRUM_TREBLE, treble).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_DRUM_BASS, raw_bass).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_DRUM_MIDDLE, raw_middle).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_DRUM_TREBLE, raw_treble).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_drum_bass(bass).map_err(|e| e.to_string())?;
    guard.set_drum_middle(middle).map_err(|e| e.to_string())?;
    guard.set_drum_treble(treble).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le niveau du looper (index 80, UI 0-100).
#[tauri::command]
pub fn set_looper_level(level: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_LOOP_LEVEL, level).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_LOOP_LEVEL, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_looper_level(level).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle l'auto-record du looper (index 109, UI 0/1 → brut 0/127).
#[tauri::command]
pub fn set_looper_auto_record(auto_record: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_LOOP_AUTORNR, auto_record).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_LOOP_AUTORNR, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_looper_auto_record(auto_record).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le volume du microphone (index 84, UI 0-100).
#[tauri::command]
pub fn set_mic_volume(volume: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_MIC_VOLUME, volume).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_MIC_VOLUME, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_usb_audio_mic_volume(volume).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le mute du microphone (index 85, UI 0/1 → brut 0/127).
#[tauri::command]
pub fn set_mic_mute(mute: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_MIC_MUTE, mute).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_MIC_MUTE, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_usb_audio_mic_mute(mute).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le niveau d'enregistrement USB (index 86, UI 0-100).
#[tauri::command]
pub fn set_recording_level(level: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_RECORDING_LV, level).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_RECORDING_LV, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_usb_audio_recording_level(level).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le niveau de lecture USB (index 87, UI 0-100).
#[tauri::command]
pub fn set_playback_level(level: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_PLAYBACK_LV, level).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_PLAYBACK_LV, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_usb_audio_playback_level(level).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le mode audio USB (index 88, 0-2).
#[tauri::command]
pub fn set_audio_mode(mode: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_AUDIO_MODE, mode).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_AUDIO_MODE, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_usb_audio_audio_mode(mode).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le Dry/Wet USB (index 89, UI 0-100).
#[tauri::command]
pub fn set_dry_wet(dry_wet: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_DRY_WET, dry_wet).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_DRY_WET, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_usb_audio_dry_wet(dry_wet).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le mute AUX (index 90, UI 0/1 → brut 0/127).
#[tauri::command]
pub fn set_aux_mute(mute: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_AUX_MUTE, mute).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_AUX_MUTE, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_usb_audio_aux_mute(mute).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle la phase AUX (index 91, UI 0/1 → brut 0/127).
#[tauri::command]
pub fn set_aux_phase(phase: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_AUX_PHASE, phase).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_AUX_PHASE, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_usb_audio_aux_phase(phase).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le groupe EQ Auxiliaire (index 82, 0-3).
#[tauri::command]
pub fn set_aux_eq_group(group: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_AUXEQ_GROUP, group).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_AUXEQ_GROUP, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_usb_audio_aux_eq_group(group).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle une bande de l'EQ Auxiliaire (index 92-103, UI 0-100).
#[tauri::command]
pub fn set_aux_eq_band(index: u8, value: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(index, value).map_err(|e| e.to_string())?;
    midi::send_control_change(index, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_aux_eq_band(index, value).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle l'activation du Noise Gate global (index 110, UI 0/1 → brut 0/127).
#[tauri::command]
pub fn set_global_nr_enabled(enabled: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_NR_ENABLE, enabled).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_NR_ENABLE, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_global_nr_enabled(enabled).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle la sensibilité du Noise Gate global (index 111, UI 0-100).
#[tauri::command]
pub fn set_global_nr_sens(sens: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_NR_SENS, sens).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_NR_SENS, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_global_nr_sens(sens).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le decay du Noise Gate global (index 112, UI 0-100).
#[tauri::command]
pub fn set_global_nr_decay(decay: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_NR_DECAY, decay).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_NR_DECAY, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_global_nr_decay(decay).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle le groupe EQ Haut-parleur (index 113, 0-3).
#[tauri::command]
pub fn set_spk_eq_group(group: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(nux_params::INDEX_SPK_EQ_GROUP, group).map_err(|e| e.to_string())?;
    midi::send_control_change(nux_params::INDEX_SPK_EQ_GROUP, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_spk_eq(nux_params::INDEX_SPK_EQ_GROUP, group).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

/// Règle une bande de l'EQ Haut-parleur (index 114-125, UI 0-100).
#[tauri::command]
pub fn set_spk_eq_band(index: u8, value: u8, state: State<'_, SharedAmpState>) -> Result<AmpState, String> {
    let raw = nux_params::parameter_cc_value(index, value).map_err(|e| e.to_string())?;
    midi::send_control_change(index, raw).map_err(|e| e.to_string())?;
    let mut guard = state.lock().map_err(|_| "Impossible de verrouiller l'état de l'ampli".to_string())?;
    guard.set_spk_eq(index, value).map_err(|e| e.to_string())?;
    Ok(guard.clone())
}
