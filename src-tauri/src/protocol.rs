use serde::Serialize;

/// Etat de validation du protocole d'application des paramètres NUX Mighty 20 MKII.
///
/// Cette structure distingue explicitement ce qui est confirmé (capture USB-MIDI,
/// test matériel, documentation) de ce qui reste à valider sur matériel réel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParameterProtocolStatus {
    /// Les Program Change 0-20 (7 channels × 3 scènes) sont confirmés.
    pub program_change_channel_scene_confirmed: bool,
    /// Le CC #76 (`0x4C`) pour sélectionner la Pro Scene (0-2) est confirmé.
    pub pro_scene_cc76_confirmed: bool,
    /// Le CC 73 (master) répond sur matériel.
    pub master_cc73_confirmed: bool,
    /// La table d'index internes (0-127) est confirmée comme documentation interne extraite.
    pub internal_index_table_confirmed: bool,
    /// `CC numéro = index interne` est confirmé sur matériel pour les familles testées
    /// (master, potentiomètres par bloc, interrupteurs, niveaux globaux).
    pub control_change_internal_index_confirmed: bool,
    /// Le format SysEx NUX pour modifier un paramètre interne est confirmé sur matériel.
    pub sysex_parameter_write_confirmed: bool,
    /// Stratégie backend appliquée.
    pub recommended_backend_strategy: &'static str,
    /// Notes de traçabilité.
    pub notes: &'static str,
}

/// Retourne l'état de validation actuel du protocole paramètre.
///
/// Le protocole `CC numéro = index interne` est confirmé pour les familles testées sur matériel.
/// SysEx n'est pas nécessaire pour ces paramètres. Le changement de scène reste réservé à
/// `change_channel_scene` (PC + CC #76), et une valeur CC n'est pas persistante (réinitialisée au changement de scène).
pub fn parameter_protocol_status() -> ParameterProtocolStatus {
    ParameterProtocolStatus {
        program_change_channel_scene_confirmed: true,
        pro_scene_cc76_confirmed: true,
        master_cc73_confirmed: true,
        internal_index_table_confirmed: true,
        control_change_internal_index_confirmed: true,
        sysex_parameter_write_confirmed: false,
        recommended_backend_strategy: "Envoyer les paramètres documentés via set_parameter (CC numéro = index, valeur convertie depuis la plage UI). Refuser blocs, index réservés, DYNAMIC et Pro Scene (76, réservé à change_channel_scene). Les valeurs ne sont pas persistantes : elles sont réinitialisées au changement de scène.",
        notes: "Sources : capture USB-MIDI NUX NGA-20 (PC 0-20, CC #76), tests matériel (CC 73 master ; CC 13, 23, 31, 53, 61 ; CC 77, 11, 110 ; CC 79, 80, 111, 112 ; échelle linéaire 0-127 <-> 0-100 ; pas d'effet de bord), extraction binaire NUX Mighty Editor v2.4.3.12 (table index 0-127). Les autres index documentés n'ont pas été testés individuellement.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_status_confirms_cc_internal_index_and_marks_sysex_unconfirmed() {
        let status = parameter_protocol_status();
        assert!(status.program_change_channel_scene_confirmed);
        assert!(status.pro_scene_cc76_confirmed);
        assert!(status.master_cc73_confirmed);
        assert!(status.control_change_internal_index_confirmed);
        assert!(!status.sysex_parameter_write_confirmed);
        assert!(status.recommended_backend_strategy.contains("set_parameter"));
    }
}
