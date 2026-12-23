//! Cartographie des parametres internes du NUX Mighty 20 MKII.
//!
//! Toutes les constantes et metadonnees de la table [`PARAMS`] sont tracees vers
//! `MIDI_TABLE_NUX_MIGHTY_20_MKII.md`.
//!
//! Protocole (valide sur materiel, `MIDI_TABLE_NUX_MIGHTY_20_MKII.md` sections 4-5) :
//! - confirme : Program Change `0-20` (7 channels x 3 scenes), CC #76 (Pro Scene),
//!   et "CC numero = index interne" pour les familles testees (master 73, knobs
//!   13/23/31/53/61, interrupteurs 11/77/110, valeurs globales 79/80/111/112) ;
//! - non confirme : les autres index documentes (la regle s'applique par famille),
//!   les index DYNAMIC (78, 81, 83) et toute ecriture SysEx ; les valeurs CC ne
//!   sont pas persistantes (reinitialisees au changement de scene).
//!
//! Les parametres `DYNAMIC` sont marques via [`UiRange::Dynamic`] et refuses par
//! les conversions UI ; leur representation brute est definie par [`DynamicValue`] (tache 2.8).

use anyhow::{Result, bail};
use serde::Serialize;

/// Nombre de channels (presets physiques) sur le NUX Mighty 20 MKII.
pub const CHANNEL_COUNT: u8 = 7;
/// Nombre de scenes par channel.
pub const SCENES_PER_CHANNEL: u8 = 3;
/// Nombre total d'emplacements adressables (7 channels x 3 scenes).
pub const SLOT_COUNT: u8 = CHANNEL_COUNT * SCENES_PER_CHANNEL;

/// Premier channel utilisateur (numero UI).
pub const CHANNEL_USER_MIN: u8 = 1;
/// Dernier channel utilisateur (numero UI).
pub const CHANNEL_USER_MAX: u8 = 7;
/// Premiere scene utilisateur (numero UI).
pub const SCENE_USER_MIN: u8 = 1;
/// Derniere scene utilisateur (numero UI).
pub const SCENE_USER_MAX: u8 = 3;

/// Valeur Program Change minimale.
pub const PRESET_PROGRAM_MIN: u8 = 0;
/// Valeur Program Change maximale (21 emplacements = PC 0-20).
pub const PRESET_PROGRAM_MAX: u8 = 20;

/// Valeur MIDI brute maximale (7 bits) et nombre d'index internes documentes.
pub const MIDI_RAW_MAX: u8 = 0x7F;
/// Valeur UI maximale standard des parametres NUX (pourcentage).
pub const MIDI_UI_MAX: u8 = 100;
/// Nombre d'index internes couverts par la table (0-127).
pub const INDEX_COUNT: usize = 128;

/// Index interne - volume master general.
pub const INDEX_MASTER: u8 = 0x49; // 73
/// Index interne / CC confirme - selection de Pro Scene (0-2).
pub const INDEX_PRO_SCENE: u8 = 0x4C; // 76
/// CC MIDI confirme pour la selection de Pro Scene.
pub const CC_PRO_SCENE: u8 = 0x4C; // 76
/// Index interne - etat de l'accordeur (0-1).
pub const INDEX_TUNER_STATE: u8 = 0x0B; // 11
/// Index interne - activation du noise gate global (0-1).
pub const INDEX_NR_ENABLE: u8 = 0x6E; // 110
/// Index interne - sensibilite du noise gate global.
pub const INDEX_NR_SENS: u8 = 0x6F; // 111
/// Index interne - decay du noise gate global.
pub const INDEX_NR_DECAY: u8 = 0x70; // 112
/// Index interne DYNAMIC - style / motif de la boite a rythmes.
pub const INDEX_DRUM_TYPE: u8 = 0x4E; // 78
/// Index interne - activation de la boite a rythmes (0-1).
pub const INDEX_DRUM_ENABLE: u8 = 0x4D; // 77
/// Index interne - niveau de la boite a rythmes (UI 0-100).
pub const INDEX_DRUM_LEVEL: u8 = 0x4F; // 79
/// Index interne - EQ basses de la boite a rythmes (UI 0-100).
pub const INDEX_DRUM_BASS: u8 = 0x6A; // 106
/// Index interne - EQ mediums de la boite a rythmes (UI 0-100).
pub const INDEX_DRUM_MIDDLE: u8 = 0x6B; // 107
/// Index interne - EQ aigus de la boite a rythmes (UI 0-100).
pub const INDEX_DRUM_TREBLE: u8 = 0x6C; // 108
/// Index interne DYNAMIC - etat du looper.
pub const INDEX_LOOP_STATE: u8 = 0x51; // 81
/// Index interne - niveau du looper (UI 0-100).
pub const INDEX_LOOP_LEVEL: u8 = 0x50; // 80
/// Index interne - auto-record du looper (0-1).
pub const INDEX_LOOP_AUTORNR: u8 = 0x6D; // 109
/// Index interne DYNAMIC - plage des presets actifs.
pub const INDEX_PRESET_RANGE: u8 = 0x53; // 83
/// Index interne - groupe EQ Auxiliaire (0-3).
pub const INDEX_AUXEQ_GROUP: u8 = 0x52; // 82
/// Index interne - volume micro (UI 0-100).
pub const INDEX_MIC_VOLUME: u8 = 0x54; // 84
/// Index interne - mute micro (0-1).
pub const INDEX_MIC_MUTE: u8 = 0x55; // 85
/// Index interne - niveau enregistrement USB (UI 0-100).
pub const INDEX_RECORDING_LV: u8 = 0x56; // 86
/// Index interne - niveau lecture USB (UI 0-100).
pub const INDEX_PLAYBACK_LV: u8 = 0x57; // 87
/// Index interne - mode audio USB (0-2).
pub const INDEX_AUDIO_MODE: u8 = 0x58; // 88
/// Index interne - Dry/Wet USB (UI 0-100).
pub const INDEX_DRY_WET: u8 = 0x59; // 89
/// Index interne - mute AUX (0-1).
pub const INDEX_AUX_MUTE: u8 = 0x5A; // 90
/// Index interne - phase AUX (0-1).
pub const INDEX_AUX_PHASE: u8 = 0x5B; // 91
/// Index interne - groupe EQ Haut-parleur (0-3).
pub const INDEX_SPK_EQ_GROUP: u8 = 0x71; // 113

/// Index internes des blocs d'effets (etat/modele), table extraite de l'editeur NUX.
pub const INDEX_BLOCK_COMP: u8 = 0x01;
pub const INDEX_BLOCK_EFX: u8 = 0x02;
pub const INDEX_BLOCK_AMP: u8 = 0x03;
pub const INDEX_BLOCK_EQ: u8 = 0x04;
pub const INDEX_BLOCK_NR: u8 = 0x05;
pub const INDEX_BLOCK_MOD: u8 = 0x06;
pub const INDEX_BLOCK_DLY: u8 = 0x07;
pub const INDEX_BLOCK_RVB: u8 = 0x08;
pub const INDEX_BLOCK_CAB: u8 = 0x09;

/// Categorie fonctionnelle d'un parametre interne NUX.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ParamCategory {
    /// Bloc d'effets (activation / selection de modele, index 1-9).
    Block,
    /// Accordeur (etat, note, numero de corde, cents).
    Tuner,
    /// Potentiometre d'un bloc d'effets (index 13-70).
    Knob,
    /// Volume master general (index 73).
    Master,
    /// Pro Scene / selection de scene (index 76).
    Scene,
    /// Boite a rythmes (activation, type, niveau, EQ).
    Drum,
    /// Looper (niveau, etat, auto-record).
    Looper,
    /// Audio USB, microphone et routage.
    UsbAudio,
    /// Groupe et 12 bandes de l'EQ auxiliaire.
    AuxEq,
    /// Noise gate global (index 110-112).
    GlobalNr,
    /// Groupe et 12 bandes de l'EQ haut-parleur.
    SpkEq,
    /// Reglage systeme (plage de presets).
    System,
    /// Index `NULL` reserve ou absent de la table de reference.
    Reserved,
}

/// Plage de valeurs cote interface utilisateur telle que documentee dans la table NUX.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum UiRange {
    /// Intervalle numerique borne (`min..=max`).
    Fixed { min: u8, max: u8 },
    /// Borne inferieure connue, borne superieure non precisee (`1-...`).
    Min { min: u8 },
    /// Valeur `DYNAMIC` non bornee : representation brute via [`DynamicValue`], sans conversion UI (tache 2.8).
    Dynamic,
    /// Index `NULL` explicitement reserve / vide.
    Reserved,
    /// Index absent de la table de reference (non documente).
    Undefined,
}

/// Plage de valeurs MIDI brutes (7 bits) documentee pour un index interne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RawRange {
    /// Intervalle de valeurs brutes (`min..=max`).
    Range { min: u8, max: u8 },
    /// Valeurs brutes discretes autorisees (ex. `0x00` / `0x7F` pour l'accordeur).
    Discrete(&'static [u8]),
    /// Aucune valeur brute exploitable (reserve ou non documente).
    None,
}

/// Metadonnees completes d'un index interne du NUX Mighty 20 MKII.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ParamMeta {
    /// Index interne 7 bits (0-127) extrait de la table.
    pub index: u8,
    /// Identifiant stable cote logiciel (en majuscules, separe par `_`).
    pub name: &'static str,
    /// Libelle exact de la table de reference.
    pub label: &'static str,
    /// Categorie fonctionnelle du parametre.
    pub category: ParamCategory,
    /// Plage UI documentee.
    pub ui_range: UiRange,
    /// Plage MIDI brute documentee.
    pub raw_range: RawRange,
}

// Constructeurs constants allegeant la table tout en gardant les plages explicites.
const fn percent(
    index: u8,
    name: &'static str,
    label: &'static str,
    category: ParamCategory,
) -> ParamMeta {
    ParamMeta {
        index,
        name,
        label,
        category,
        ui_range: UiRange::Fixed {
            min: 0,
            max: MIDI_UI_MAX,
        },
        raw_range: RawRange::Range {
            min: 0x00,
            max: MIDI_RAW_MAX,
        },
    }
}

const fn knob(index: u8, name: &'static str, label: &'static str) -> ParamMeta {
    percent(index, name, label, ParamCategory::Knob)
}

const fn flag(
    index: u8,
    name: &'static str,
    label: &'static str,
    category: ParamCategory,
) -> ParamMeta {
    ParamMeta {
        index,
        name,
        label,
        category,
        ui_range: UiRange::Fixed { min: 0, max: 1 },
        raw_range: RawRange::Range {
            min: 0x00,
            max: MIDI_RAW_MAX,
        },
    }
}

const fn block(index: u8, name: &'static str) -> ParamMeta {
    ParamMeta {
        index,
        name,
        label: name,
        category: ParamCategory::Block,
        ui_range: UiRange::Min { min: 1 },
        raw_range: RawRange::Range {
            min: 0x00,
            max: MIDI_RAW_MAX,
        },
    }
}

const fn dynamic(index: u8, name: &'static str, category: ParamCategory) -> ParamMeta {
    ParamMeta {
        index,
        name,
        label: name,
        category,
        ui_range: UiRange::Dynamic,
        raw_range: RawRange::Range {
            min: 0x00,
            max: MIDI_RAW_MAX,
        },
    }
}

const fn reserved(index: u8, name: &'static str, ui_range: UiRange) -> ParamMeta {
    ParamMeta {
        index,
        name,
        label: "NULL",
        category: ParamCategory::Reserved,
        ui_range,
        raw_range: RawRange::None,
    }
}

/// Table complete des parametres internes, indexee directement par l'index `0-127`.
///
/// Source : `MIDI_TABLE_NUX_MIGHTY_20_MKII.md`. Les index `104`, `105`,
/// `126` et `127` ne sont pas documentes dans cette table et sont marques
/// [`UiRange::Undefined`].
pub const PARAMS: [ParamMeta; INDEX_COUNT] = [
    // Blocs d'effets (activation / modele) : 0-10
    reserved(0, "NULL_0", UiRange::Reserved),
    block(1, "CMP"),
    block(2, "EFX"),
    block(3, "AMP"),
    block(4, "EQ"),
    block(5, "NR"),
    block(6, "MOD"),
    block(7, "DLY"),
    block(8, "RVB"),
    block(9, "CAB"),
    reserved(10, "NULL_10", UiRange::Reserved),
    // Accordeur : 11-12, 71-72
    ParamMeta {
        index: 11,
        name: "TUNER_STATE",
        label: "Tuner State",
        category: ParamCategory::Tuner,
        ui_range: UiRange::Fixed { min: 0, max: 1 },
        raw_range: RawRange::Discrete(&[0x00, 0x7F]),
    },
    ParamMeta {
        index: 12,
        name: "TUNER_NOTE",
        label: "Tuner Note",
        category: ParamCategory::Tuner,
        ui_range: UiRange::Fixed { min: 1, max: 12 },
        raw_range: RawRange::Range { min: 1, max: 12 },
    },
    // Potentiometres par bloc : 13-70
    knob(13, "CMP_KNOB_1", "CMP Knob 1"),
    knob(14, "CMP_KNOB_2", "CMP Knob 2"),
    knob(15, "CMP_KNOB_3", "CMP Knob 3"),
    knob(16, "CMP_KNOB_4", "CMP Knob 4"),
    knob(17, "EFX_KNOB_1", "EFX Knob 1"),
    knob(18, "EFX_KNOB_2", "EFX Knob 2"),
    knob(19, "EFX_KNOB_3", "EFX Knob 3"),
    knob(20, "EFX_KNOB_4", "EFX Knob 4"),
    knob(21, "EFX_KNOB_5", "EFX Knob 5"),
    knob(22, "EFX_KNOB_6", "EFX Knob 6"),
    knob(23, "AMP_KNOB_1", "AMP Knob 1"),
    knob(24, "AMP_KNOB_2", "AMP Knob 2"),
    knob(25, "AMP_KNOB_3", "AMP Knob 3"),
    knob(26, "AMP_KNOB_4", "AMP Knob 4"),
    knob(27, "AMP_KNOB_5", "AMP Knob 5"),
    knob(28, "AMP_KNOB_6", "AMP Knob 6"),
    knob(29, "AMP_KNOB_7", "AMP Knob 7"),
    knob(30, "AMP_KNOB_8", "AMP Knob 8"),
    knob(31, "EQ_KNOB_1", "EQ Knob 1"),
    knob(32, "EQ_KNOB_2", "EQ Knob 2"),
    knob(33, "EQ_KNOB_3", "EQ Knob 3"),
    knob(34, "EQ_KNOB_4", "EQ Knob 4"),
    knob(35, "EQ_KNOB_5", "EQ Knob 5"),
    knob(36, "EQ_KNOB_6", "EQ Knob 6"),
    knob(37, "EQ_KNOB_7", "EQ Knob 7"),
    knob(38, "EQ_KNOB_8", "EQ Knob 8"),
    knob(39, "EQ_KNOB_9", "EQ Knob 9"),
    knob(40, "EQ_KNOB_10", "EQ Knob 10"),
    knob(41, "EQ_KNOB_11", "EQ Knob 11"),
    knob(42, "EQ_KNOB_12", "EQ Knob 12"),
    knob(43, "NR_KNOB_1", "NR Knob 1"),
    knob(44, "NR_KNOB_2", "NR Knob 2"),
    knob(45, "NR_KNOB_3", "NR Knob 3"),
    knob(46, "NR_KNOB_4", "NR Knob 4"),
    knob(47, "MOD_KNOB_1", "MOD Knob 1"),
    knob(48, "MOD_KNOB_2", "MOD Knob 2"),
    knob(49, "MOD_KNOB_3", "MOD Knob 3"),
    knob(50, "MOD_KNOB_4", "MOD Knob 4"),
    knob(51, "MOD_KNOB_5", "MOD Knob 5"),
    knob(52, "MOD_KNOB_6", "MOD Knob 6"),
    knob(53, "DLY_KNOB_1", "DLY Knob 1"),
    knob(54, "DLY_KNOB_2", "DLY Knob 2"),
    knob(55, "DLY_KNOB_3", "DLY Knob 3"),
    knob(56, "DLY_KNOB_4", "DLY Knob 4"),
    knob(57, "DLY_KNOB_5", "DLY Knob 5"),
    knob(58, "DLY_KNOB_6", "DLY Knob 6"),
    knob(59, "DLY_KNOB_7", "DLY Knob 7"),
    knob(60, "DLY_KNOB_8", "DLY Knob 8"),
    knob(61, "RVB_KNOB_1", "RVB Knob 1"),
    knob(62, "RVB_KNOB_2", "RVB Knob 2"),
    knob(63, "RVB_KNOB_3", "RVB Knob 3"),
    knob(64, "RVB_KNOB_4", "RVB Knob 4"),
    knob(65, "CAB_KNOB_1", "CAB Knob 1"),
    knob(66, "CAB_KNOB_2", "CAB Knob 2"),
    knob(67, "CAB_KNOB_3", "CAB Knob 3"),
    knob(68, "CAB_KNOB_4", "CAB Knob 4"),
    knob(69, "CAB_KNOB_5", "CAB Knob 5"),
    knob(70, "CAB_KNOB_6", "CAB Knob 6"),
    // Accordeur (suite) : 71-72
    ParamMeta {
        index: 71,
        name: "TUNER_NUMBER",
        label: "Tuner Number",
        category: ParamCategory::Tuner,
        ui_range: UiRange::Fixed { min: 1, max: 6 },
        raw_range: RawRange::Range { min: 1, max: 6 },
    },
    percent(72, "TUNER_CENT", "Tuner Cent", ParamCategory::Tuner),
    // Master, reserves, Pro Scene, boite a rythmes & looper : 73-81
    percent(73, "MASTER", "MASTER", ParamCategory::Master),
    reserved(74, "NULL_74", UiRange::Reserved),
    reserved(75, "NULL_75", UiRange::Reserved),
    ParamMeta {
        index: 76,
        name: "PRO_SCENE",
        label: "PRO_SCENE",
        category: ParamCategory::Scene,
        ui_range: UiRange::Fixed { min: 0, max: 2 },
        raw_range: RawRange::Range {
            min: 0x00,
            max: 0x02,
        },
    },
    flag(77, "DRUMENABLE", "DRUMENABLE", ParamCategory::Drum),
    dynamic(78, "DRUMTYPE", ParamCategory::Drum),
    percent(79, "DRUMLEVEL", "DRUMLEVEL", ParamCategory::Drum),
    percent(80, "LOOPLEVEL", "LOOPLEVEL", ParamCategory::Looper),
    dynamic(81, "LOOPSTATE", ParamCategory::Looper),
    // Audio USB, micro, aux & groupes EQ : 82-91
    ParamMeta {
        index: 82,
        name: "AUXEQ_GROUP",
        label: "AUXEQ GROUP",
        category: ParamCategory::AuxEq,
        ui_range: UiRange::Fixed { min: 0, max: 3 },
        raw_range: RawRange::Range {
            min: 0x00,
            max: MIDI_RAW_MAX,
        },
    },
    dynamic(83, "PRESETRANGE", ParamCategory::System),
    percent(84, "MICVOLUME", "MICVOLUME", ParamCategory::UsbAudio),
    flag(85, "MICMUTE", "MICMUTE", ParamCategory::UsbAudio),
    percent(86, "RECORDING_LV", "RECORDING LV", ParamCategory::UsbAudio),
    percent(87, "PLAYBACK_LV", "PLAYBACK LV", ParamCategory::UsbAudio),
    ParamMeta {
        index: 88,
        name: "AUDIO_MODE",
        label: "AUDIO MODE",
        category: ParamCategory::UsbAudio,
        ui_range: UiRange::Fixed { min: 0, max: 2 },
        raw_range: RawRange::Range {
            min: 0x00,
            max: MIDI_RAW_MAX,
        },
    },
    percent(89, "DRY_WET", "DRY WET", ParamCategory::UsbAudio),
    flag(90, "AUX_MUTE", "AUX MUTE", ParamCategory::UsbAudio),
    flag(91, "AUX_PHASE", "AUX PHASE", ParamCategory::UsbAudio),
    // EQ auxiliaire 12 bandes : 92-103
    percent(92, "AUX_EQ1", "AUX EQ1", ParamCategory::AuxEq),
    percent(93, "AUX_EQ2", "AUX EQ2", ParamCategory::AuxEq),
    percent(94, "AUX_EQ3", "AUX EQ3", ParamCategory::AuxEq),
    percent(95, "AUX_EQ4", "AUX EQ4", ParamCategory::AuxEq),
    percent(96, "AUX_EQ5", "AUX EQ5", ParamCategory::AuxEq),
    percent(97, "AUX_EQ6", "AUX EQ6", ParamCategory::AuxEq),
    percent(98, "AUX_EQ7", "AUX EQ7", ParamCategory::AuxEq),
    percent(99, "AUX_EQ8", "AUX EQ8", ParamCategory::AuxEq),
    percent(100, "AUX_EQ9", "AUX EQ9", ParamCategory::AuxEq),
    percent(101, "AUX_EQ10", "AUX EQ10", ParamCategory::AuxEq),
    percent(102, "AUX_EQ11", "AUX EQ11", ParamCategory::AuxEq),
    percent(103, "AUX_EQ12", "AUX EQ12", ParamCategory::AuxEq),
    // Index non documentes : 104-105
    ParamMeta {
        index: 104,
        name: "UNDEFINED_104",
        label: "(non documente)",
        category: ParamCategory::Reserved,
        ui_range: UiRange::Undefined,
        raw_range: RawRange::None,
    },
    ParamMeta {
        index: 105,
        name: "UNDEFINED_105",
        label: "(non documente)",
        category: ParamCategory::Reserved,
        ui_range: UiRange::Undefined,
        raw_range: RawRange::None,
    },
    // EQ drum, looper & NR global : 106-112
    percent(106, "DRUM_BASS", "DRUM BASS", ParamCategory::Drum),
    percent(107, "DRUM_MIDDLE", "DRUM MIDDLE", ParamCategory::Drum),
    percent(108, "DRUM_TREBLE", "DRUM TREBLE", ParamCategory::Drum),
    flag(109, "LOOPARNR", "LOOPARNR", ParamCategory::Looper),
    flag(110, "NR_ENABLE", "NR ENABLE", ParamCategory::GlobalNr),
    percent(111, "NR_SENS", "NR SENS", ParamCategory::GlobalNr),
    percent(112, "NR_DECAY", "NR DECAY", ParamCategory::GlobalNr),
    // EQ haut-parleur : 113-125
    ParamMeta {
        index: 113,
        name: "SPK_EQ_GROUP",
        label: "SPK EQ GROUP",
        category: ParamCategory::SpkEq,
        ui_range: UiRange::Fixed { min: 0, max: 3 },
        raw_range: RawRange::Range {
            min: 0x00,
            max: MIDI_RAW_MAX,
        },
    },
    percent(114, "SPK_EQ1", "SPK EQ1", ParamCategory::SpkEq),
    percent(115, "SPK_EQ2", "SPK EQ2", ParamCategory::SpkEq),
    percent(116, "SPK_EQ3", "SPK EQ3", ParamCategory::SpkEq),
    percent(117, "SPK_EQ4", "SPK EQ4", ParamCategory::SpkEq),
    percent(118, "SPK_EQ5", "SPK EQ5", ParamCategory::SpkEq),
    percent(119, "SPK_EQ6", "SPK EQ6", ParamCategory::SpkEq),
    percent(120, "SPK_EQ7", "SPK EQ7", ParamCategory::SpkEq),
    percent(121, "SPK_EQ8", "SPK EQ8", ParamCategory::SpkEq),
    percent(122, "SPK_EQ9", "SPK EQ9", ParamCategory::SpkEq),
    percent(123, "SPK_EQ10", "SPK EQ10", ParamCategory::SpkEq),
    percent(124, "SPK_EQ11", "SPK EQ11", ParamCategory::SpkEq),
    percent(125, "SPK_EQ12", "SPK EQ12", ParamCategory::SpkEq),
    // Index non documentes : 126-127
    ParamMeta {
        index: 126,
        name: "UNDEFINED_126",
        label: "(non documente)",
        category: ParamCategory::Reserved,
        ui_range: UiRange::Undefined,
        raw_range: RawRange::None,
    },
    ParamMeta {
        index: 127,
        name: "UNDEFINED_127",
        label: "(non documente)",
        category: ParamCategory::Reserved,
        ui_range: UiRange::Undefined,
        raw_range: RawRange::None,
    },
];

/// Retourne la table complete des parametres internes (128 entrees, index `0-127`).
pub fn all_params() -> &'static [ParamMeta] {
    &PARAMS
}

/// Retourne les metadonnees d'un index interne NUX (0-127).
pub fn param_by_index(index: u8) -> Result<&'static ParamMeta> {
    if index > MIDI_RAW_MAX {
        bail!("Index interne NUX invalide: {index} (attendu 0-127)");
    }
    PARAMS
        .get(usize::from(index))
        .ok_or_else(|| anyhow::anyhow!("Index interne NUX absent de la table: {index}"))
}

/// Recherche un parametre par identifiant ou libelle (insensible a la casse et aux separateurs).
pub fn param_by_name(name: &str) -> Option<&'static ParamMeta> {
    PARAMS
        .iter()
        .find(|param| normalized_eq(param.name, name) || normalized_eq(param.label, name))
}

/// Retourne l'identifiant d'un index interne pour les logs et le diagnostic (ex. `MASTER`).
///
/// Sert a tracer le parametre logique dans les journaux de validation materielle (tache 5.3).
pub fn param_name(index: u8) -> String {
    match param_by_index(index) {
        Ok(meta) => meta.name.to_string(),
        Err(_) => format!("index inconnu {index}"),
    }
}

/// Itere sur les parametres appartenant a une categorie donnee.
pub fn params_by_category(category: ParamCategory) -> impl Iterator<Item = &'static ParamMeta> {
    PARAMS
        .iter()
        .filter(move |param| param.category == category)
}

/// Verifie qu'une valeur UI est conforme a la plage documentee du parametre.
pub fn validate_ui_value(param: &ParamMeta, value: u8) -> Result<()> {
    match param.ui_range {
        UiRange::Fixed { min, max } => {
            if !(min..=max).contains(&value) {
                bail!(
                    "Valeur UI invalide pour {}: {value} (attendu {min}-{max})",
                    param.name
                );
            }
            Ok(())
        }
        UiRange::Min { min } => {
            if value < min {
                bail!(
                    "Valeur UI invalide pour {}: {value} (attendu >= {min})",
                    param.name
                );
            }
            Ok(())
        }
        UiRange::Dynamic => bail!(
            "Parametre DYNAMIC {} : aucune valeur UI (representation brute via DynamicValue)",
            param.name
        ),
        UiRange::Reserved => bail!("Index reserve {} : aucune valeur UI", param.name),
        UiRange::Undefined => bail!("Index {} : non documente dans la table NUX", param.name),
    }
}

/// Verifie qu'une valeur MIDI brute est conforme a la plage documentee du parametre.
pub fn validate_raw_value(param: &ParamMeta, value: u8) -> Result<()> {
    match param.raw_range {
        RawRange::Range { min, max } => {
            if !(min..=max).contains(&value) {
                bail!(
                    "Valeur MIDI brute invalide pour {}: {value} (attendu {min}-{max})",
                    param.name
                );
            }
            Ok(())
        }
        RawRange::Discrete(values) => {
            if !values.contains(&value) {
                bail!(
                    "Valeur MIDI brute invalide pour {}: {value} (attendu {:?})",
                    param.name,
                    values
                );
            }
            Ok(())
        }
        RawRange::None => bail!("Index {} : aucune plage MIDI brute documentee", param.name),
    }
}

/// Convertit une valeur UI en valeur MIDI brute selon les plages du parametre.
pub fn ui_to_raw(param: &ParamMeta, ui_value: u8) -> Result<u8> {
    validate_ui_value(param, ui_value)?;
    match (param.ui_range, param.raw_range) {
        (
            UiRange::Fixed { min, max },
            RawRange::Range {
                min: raw_min,
                max: raw_max,
            },
        ) => {
            let scaled = scale_linear(
                u32::from(ui_value),
                u32::from(min),
                u32::from(max),
                u32::from(raw_min),
                u32::from(raw_max),
            );
            u8::try_from(scaled)
                .map_err(|_| anyhow::anyhow!("Valeur MIDI brute hors plage pour {}", param.name))
        }
        (UiRange::Fixed { min, max }, RawRange::Discrete(values)) => {
            let last = values
                .len()
                .checked_sub(1)
                .ok_or_else(|| anyhow::anyhow!("Plage discrete vide pour {}", param.name))?;
            let position = scale_linear(
                u32::from(ui_value),
                u32::from(min),
                u32::from(max),
                0,
                u32::try_from(last).map_err(|_| {
                    anyhow::anyhow!("Plage discrete trop grande pour {}", param.name)
                })?,
            );
            values
                .get(usize::try_from(position).unwrap_or(usize::MAX))
                .copied()
                .ok_or_else(|| anyhow::anyhow!("Position discrete invalide pour {}", param.name))
        }
        (UiRange::Min { .. }, _) => bail!(
            "Borne superieure UI inconnue pour {} : conversion non definie",
            param.name
        ),
        (_, RawRange::None) => bail!("Index {} : aucune plage MIDI brute documentee", param.name),
        _ => bail!("Conversion UI -> brut non definie pour {}", param.name),
    }
}

/// Convertit une valeur MIDI brute en valeur UI selon les plages du parametre.
pub fn raw_to_ui(param: &ParamMeta, raw_value: u8) -> Result<u8> {
    validate_raw_value(param, raw_value)?;
    match (param.ui_range, param.raw_range) {
        (
            UiRange::Fixed { min, max },
            RawRange::Range {
                min: raw_min,
                max: raw_max,
            },
        ) => {
            let scaled = scale_linear(
                u32::from(raw_value),
                u32::from(raw_min),
                u32::from(raw_max),
                u32::from(min),
                u32::from(max),
            );
            u8::try_from(scaled)
                .map_err(|_| anyhow::anyhow!("Valeur UI hors plage pour {}", param.name))
        }
        (UiRange::Fixed { min, max }, RawRange::Discrete(values)) => {
            let position = values
                .iter()
                .position(|value| *value == raw_value)
                .ok_or_else(|| anyhow::anyhow!("Valeur brute absente de la plage discrete"))?;
            let last = values.len().saturating_sub(1);
            let scaled = scale_linear(
                u32::try_from(position)
                    .map_err(|_| anyhow::anyhow!("Position discrete trop grande"))?,
                0,
                u32::try_from(last).map_err(|_| {
                    anyhow::anyhow!("Plage discrete trop grande pour {}", param.name)
                })?,
                u32::from(min),
                u32::from(max),
            );
            u8::try_from(scaled)
                .map_err(|_| anyhow::anyhow!("Valeur UI hors plage pour {}", param.name))
        }
        (UiRange::Min { .. }, _) => bail!(
            "Borne superieure UI inconnue pour {} : conversion non definie",
            param.name
        ),
        (_, RawRange::None) => bail!("Index {} : aucune plage MIDI brute documentee", param.name),
        _ => bail!("Conversion brut -> UI non definie pour {}", param.name),
    }
}

/// Met a l'echelle une valeur bornee avec arrondi au plus proche.
fn scale_linear(value: u32, in_min: u32, in_max: u32, out_min: u32, out_max: u32) -> u32 {
    let in_span = in_max - in_min;
    if in_span == 0 {
        return out_min;
    }
    let out_span = out_max - out_min;
    out_min + ((value - in_min) * out_span + in_span / 2) / in_span
}

/// Compare deux identifiants en ignorant la casse ASCII, les espaces, `_` et `-`.
fn normalized_eq(left: &str, right: &str) -> bool {
    let mut left_chars = left
        .chars()
        .filter(|character| !matches!(character, '_' | ' ' | '-'));
    let mut right_chars = right
        .chars()
        .filter(|character| !matches!(character, '_' | ' ' | '-'));
    loop {
        match (left_chars.next(), right_chars.next()) {
            (None, None) => return true,
            (Some(a), Some(b)) if a.eq_ignore_ascii_case(&b) => continue,
            _ => return false,
        }
    }
}

/// Convertit un numero de channel (1-7) et de scene (1-3) en Program Change (0-20).
///
/// Formule (doc NUX): `PC = (channel - 1) * 3 + (scene - 1)`.
pub fn channel_scene_to_program(channel: u8, scene: u8) -> Result<u8> {
    if !(CHANNEL_USER_MIN..=CHANNEL_USER_MAX).contains(&channel) {
        bail!("Channel invalide: {channel} (attendu 1-7)");
    }
    if !(SCENE_USER_MIN..=SCENE_USER_MAX).contains(&scene) {
        bail!("Scene invalide: {scene} (attendu 1-3)");
    }
    Ok((channel - 1) * SCENES_PER_CHANNEL + (scene - 1))
}

/// Convertit une valeur Program Change (0-20) en (channel, scene) UI (1-7, 1-3).
pub fn program_to_channel_scene(program: u8) -> Result<(u8, u8)> {
    validate_preset_program(program)?;
    let channel = (program / SCENES_PER_CHANNEL) + 1;
    let scene = (program % SCENES_PER_CHANNEL) + 1;
    Ok((channel, scene))
}

/// Verifie qu'une valeur Program Change correspond a un emplacement NUX Mighty 20 MKII (0-20).
pub fn validate_preset_program(program: u8) -> Result<()> {
    if program > PRESET_PROGRAM_MAX {
        bail!("Program Change invalide: {program} (attendu 0-20 pour les 7 channels x 3 scenes)");
    }
    Ok(())
}

/// Verifie qu'une scene utilisateur est valide (1-3).
pub fn validate_scene(scene: u8) -> Result<()> {
    if !(SCENE_USER_MIN..=SCENE_USER_MAX).contains(&scene) {
        bail!("Scene invalide: {scene} (attendu 1-3)");
    }
    Ok(())
}

/// Verifie qu'un channel utilisateur est valide (1-7).
pub fn validate_channel(channel: u8) -> Result<()> {
    if !(CHANNEL_USER_MIN..=CHANNEL_USER_MAX).contains(&channel) {
        bail!("Channel invalide: {channel} (attendu 1-7)");
    }
    Ok(())
}

/// Convertit une scene utilisateur (1-3) en valeur MIDI (0-2).
pub fn scene_user_to_midi(scene: u8) -> Result<u8> {
    validate_scene(scene)?;
    Ok(scene - 1)
}

/// Calcule la valeur MIDI brute (0-127) a envoyer en Control Change `CC = index`
/// pour un parametre documente et une valeur UI.
///
/// Confirme sur materiel (CC 73 master, CC 13/23/31/53/61, CC 77/11/110, CC 79/80/111/112).
/// Refuse les index non envoyables directement : blocs, reserves, DYNAMIC et non documentes
/// (via [`ui_to_raw`]), ainsi que Pro Scene (76), qui doit passer par `change_channel_scene`
/// (Program Change + CC #76).
pub fn parameter_cc_value(index: u8, ui_value: u8) -> Result<u8> {
    let param = param_by_index(index)?;
    if param.index == INDEX_PRO_SCENE {
        bail!("PRO_SCENE (76) doit etre change via change_channel_scene (PC + CC #76)");
    }
    ui_to_raw(param, ui_value)
}

/// Convertit une valeur UI 0-100 en valeur MIDI brute 0-127.
pub fn ui_percent_to_midi(value: u8) -> Result<u8> {
    if value > MIDI_UI_MAX {
        bail!("Valeur UI invalide: {value} (attendu 0-100)");
    }
    let scaled = (u16::from(value) * u16::from(MIDI_RAW_MAX) + 50) / 100;
    u8::try_from(scaled).map_err(|_| anyhow::anyhow!("Conversion MIDI hors plage"))
}

/// Convertit une valeur MIDI brute 0-127 en valeur UI 0-100.
pub fn midi_to_ui_percent(value: u8) -> Result<u8> {
    if value > MIDI_RAW_MAX {
        bail!("Valeur MIDI brute invalide: {value} (attendu 0-127)");
    }
    let scaled = (u16::from(value) * 100 + u16::from(MIDI_RAW_MAX) / 2) / u16::from(MIDI_RAW_MAX);
    u8::try_from(scaled).map_err(|_| anyhow::anyhow!("Conversion UI hors plage"))
}

/// Parametre `DYNAMIC` : valeur non bornee dont l'interpretation n'est pas confirmee.
///
/// Representation retenue (tache 2.8) : seule la valeur MIDI brute 7 bits est transportee
/// ([`DynamicValue`]). Aucune valeur UI ni libelle d'etat n'est mappe tant que le protocole
/// n'est pas confirme sur materiel : ces parametres ne sont pas exposes a l'interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DynamicParam {
    /// Style / motif rythmique de la boite a rythmes (index 78).
    DrumType,
    /// Etat du looper, documente : Rec, Play, Dub, Stop, Undo, Clear (index 81).
    LoopState,
    /// Plage des presets actifs (index 83).
    PresetRange,
}

impl DynamicParam {
    /// Retourne le parametre DYNAMIC correspondant a un index interne, si l'index en est un.
    pub fn from_index(index: u8) -> Option<Self> {
        match index {
            INDEX_DRUM_TYPE => Some(Self::DrumType),
            INDEX_LOOP_STATE => Some(Self::LoopState),
            INDEX_PRESET_RANGE => Some(Self::PresetRange),
            _ => None,
        }
    }

    /// Index interne 7 bits du parametre.
    pub fn index(self) -> u8 {
        match self {
            Self::DrumType => INDEX_DRUM_TYPE,
            Self::LoopState => INDEX_LOOP_STATE,
            Self::PresetRange => INDEX_PRESET_RANGE,
        }
    }
}

/// Valeur brute d'un parametre `DYNAMIC`, exposable au frontend sans interpretation UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DynamicValue {
    /// Parametre DYNAMIC auquel la valeur appartient.
    param: DynamicParam,
    /// Valeur MIDI brute 7 bits (0-127), telle que recue ou envoyee.
    raw: u8,
}

impl DynamicValue {
    /// Construit une valeur brute DYNAMIC en verifiant qu'elle tient sur 7 bits.
    pub fn new(param: DynamicParam, raw: u8) -> Result<Self> {
        if raw > MIDI_RAW_MAX {
            bail!("Valeur brute DYNAMIC invalide pour {param:?}: {raw} (attendu 0-127)");
        }
        Ok(Self { param, raw })
    }

    /// Parametre DYNAMIC auquel la valeur appartient.
    pub fn param(&self) -> DynamicParam {
        self.param
    }

    /// Valeur MIDI brute 7 bits.
    pub fn raw(&self) -> u8 {
        self.raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Retourne les metadonnees d'un index de test (echec explicite si hors table).
    fn param(index: u8) -> &'static ParamMeta {
        match param_by_index(index) {
            Ok(meta) => meta,
            Err(_) => panic!("index de test hors table: {index}"),
        }
    }

    #[test]
    fn channel_scene_maps_to_program_change_like_doc_table() {
        assert_eq!(channel_scene_to_program(1, 1).ok(), Some(0));
        assert_eq!(channel_scene_to_program(1, 2).ok(), Some(1));
        assert_eq!(channel_scene_to_program(1, 3).ok(), Some(2));
        assert_eq!(channel_scene_to_program(2, 1).ok(), Some(3));
        assert_eq!(channel_scene_to_program(3, 1).ok(), Some(6));
        assert_eq!(channel_scene_to_program(7, 3).ok(), Some(20));
    }

    #[test]
    fn channel_scene_rejects_out_of_range_values() {
        assert!(channel_scene_to_program(0, 1).is_err());
        assert!(channel_scene_to_program(8, 1).is_err());
        assert!(channel_scene_to_program(1, 0).is_err());
        assert!(channel_scene_to_program(1, 4).is_err());
    }

    #[test]
    fn program_change_round_trips_to_channel_scene() {
        for program in 0..=PRESET_PROGRAM_MAX {
            let Ok((channel, scene)) = program_to_channel_scene(program) else {
                panic!("PC {program} doit etre valide");
            };
            assert_eq!(channel_scene_to_program(channel, scene).ok(), Some(program));
        }
        assert!(program_to_channel_scene(21).is_err());
        assert!(validate_preset_program(21).is_err());
        assert!(validate_preset_program(20).is_ok());
    }

    #[test]
    fn scene_is_converted_to_midi_value() {
        assert_eq!(scene_user_to_midi(1).ok(), Some(0));
        assert_eq!(scene_user_to_midi(3).ok(), Some(2));
        assert!(scene_user_to_midi(0).is_err());
        assert!(scene_user_to_midi(4).is_err());
    }

    #[test]
    fn channel_and_scene_counts_match_doc() {
        assert_eq!(SLOT_COUNT, 21);
        assert!(validate_channel(1).is_ok());
        assert!(validate_channel(7).is_ok());
        assert!(validate_channel(8).is_err());
    }

    #[test]
    fn params_table_covers_all_128_indexes_uniquely() {
        assert_eq!(all_params().len(), INDEX_COUNT);

        let mut names = HashSet::new();
        for (position, param) in PARAMS.iter().enumerate() {
            assert_eq!(param.index, u8::try_from(position).unwrap_or(0));
            assert!(!param.name.is_empty());
            assert!(!param.label.is_empty());
            assert!(names.insert(param.name), "nom duplique: {}", param.name);
            assert_eq!(param_by_index(param.index).ok(), Some(param));
        }
        assert!(param_by_index(128).is_err());
    }

    #[test]
    fn params_table_matches_doc_anchors() {
        assert_eq!(param(INDEX_MASTER).name, "MASTER");
        assert_eq!(param(INDEX_PRO_SCENE).name, "PRO_SCENE");
        assert_eq!(param(INDEX_PRO_SCENE).ui_range, UiRange::Fixed { min: 0, max: 2 });
        assert_eq!(param(INDEX_TUNER_STATE).raw_range, RawRange::Discrete(&[0x00, 0x7F]));
        assert_eq!(param(82).ui_range, UiRange::Fixed { min: 0, max: 3 });
        assert_eq!(param(88).ui_range, UiRange::Fixed { min: 0, max: 2 });
        assert_eq!(param(110).category, ParamCategory::GlobalNr);
        assert_eq!(param(113).category, ParamCategory::SpkEq);
        assert_eq!(param(0).ui_range, UiRange::Reserved);
        for index in [104, 105, 126, 127] {
            assert_eq!(param(index).ui_range, UiRange::Undefined);
        }
    }

    #[test]
    fn param_name_returns_table_identifier() {
        assert_eq!(param_name(73), "MASTER");
        assert_eq!(param_name(23), "AMP_KNOB_1");
        assert_eq!(param_name(76), "PRO_SCENE");
        assert_eq!(param_name(104), "UNDEFINED_104");
    }

    #[test]
    fn knob_ranges_cover_documented_counts_per_block() {
        let counts: [(&str, u8, u8); 9] = [
            ("CMP_KNOB_", 13, 4),
            ("EFX_KNOB_", 17, 6),
            ("AMP_KNOB_", 23, 8),
            ("EQ_KNOB_", 31, 12),
            ("NR_KNOB_", 43, 4),
            ("MOD_KNOB_", 47, 6),
            ("DLY_KNOB_", 53, 8),
            ("RVB_KNOB_", 61, 4),
            ("CAB_KNOB_", 65, 6),
        ];

        let mut total = 0;
        for (prefix, first, count) in counts {
            for offset in 0..count {
                let meta = param(first + offset);
                assert_eq!(meta.category, ParamCategory::Knob);
                assert!(meta.name.starts_with(prefix));
                assert_eq!(meta.ui_range, UiRange::Fixed { min: 0, max: 100 });
                total += 1;
            }
        }
        assert_eq!(total, 58);
        assert_eq!(params_by_category(ParamCategory::Knob).count(), 58);
    }

    #[test]
    fn parameter_cc_value_converts_flags_to_raw_zero_or_127() {
        // Flags (famille interrupteurs) : UI 0 -> brut 0, UI 1 -> brut 127
        for index in [77, 85, 109, 110, 90, 91] {
            assert_eq!(parameter_cc_value(index, 0).ok(), Some(0));
            assert_eq!(parameter_cc_value(index, 1).ok(), Some(127));
            // Valeurs UI hors plage refusées
            assert!(parameter_cc_value(index, 2).is_err());
        }
    }

    #[test]
    fn parameter_cc_value_converts_new_percent_params() {
        // Percent (niveaux, EQ, sensibilité, decay) : UI 0 -> brut 0, UI 100 -> brut 127
        for index in [79, 80, 84, 86, 87, 89, 106, 107, 108, 111, 112] {
            assert_eq!(parameter_cc_value(index, 0).ok(), Some(0));
            assert_eq!(parameter_cc_value(index, 100).ok(), Some(127));
            // Valeurs UI hors plage refusées
            assert!(parameter_cc_value(index, 101).is_err());
        }
    }

    #[test]
    fn parameter_cc_value_converts_tuner_state_discrete() {
        // Tuner state : plage brute discrète [0x00, 0x7F], UI 0-1
        assert_eq!(parameter_cc_value(11, 0).ok(), Some(0x00));
        assert_eq!(parameter_cc_value(11, 1).ok(), Some(0x7F));
        assert!(parameter_cc_value(11, 2).is_err());
    }

    #[test]
    fn new_index_constants_match_expected_values() {
        assert_eq!(INDEX_DRUM_ENABLE, 77);
        assert_eq!(INDEX_DRUM_LEVEL, 79);
        assert_eq!(INDEX_DRUM_BASS, 106);
        assert_eq!(INDEX_DRUM_MIDDLE, 107);
        assert_eq!(INDEX_DRUM_TREBLE, 108);
        assert_eq!(INDEX_LOOP_LEVEL, 80);
        assert_eq!(INDEX_LOOP_AUTORNR, 109);
        assert_eq!(INDEX_AUXEQ_GROUP, 82);
        assert_eq!(INDEX_MIC_VOLUME, 84);
        assert_eq!(INDEX_MIC_MUTE, 85);
        assert_eq!(INDEX_RECORDING_LV, 86);
        assert_eq!(INDEX_PLAYBACK_LV, 87);
        assert_eq!(INDEX_AUDIO_MODE, 88);
        assert_eq!(INDEX_DRY_WET, 89);
        assert_eq!(INDEX_AUX_MUTE, 90);
        assert_eq!(INDEX_AUX_PHASE, 91);
        assert_eq!(INDEX_SPK_EQ_GROUP, 113);
    }

    #[test]
    fn new_param_categories_are_correct() {
        assert_eq!(param(INDEX_DRUM_ENABLE).category, ParamCategory::Drum);
        assert_eq!(param(INDEX_DRUM_LEVEL).category, ParamCategory::Drum);
        assert_eq!(param(INDEX_DRUM_BASS).category, ParamCategory::Drum);
        assert_eq!(param(INDEX_LOOP_LEVEL).category, ParamCategory::Looper);
        assert_eq!(param(INDEX_LOOP_AUTORNR).category, ParamCategory::Looper);
        assert_eq!(param(INDEX_MIC_VOLUME).category, ParamCategory::UsbAudio);
        assert_eq!(param(INDEX_AUX_MUTE).category, ParamCategory::UsbAudio);
        assert_eq!(param(INDEX_NR_ENABLE).category, ParamCategory::GlobalNr);
        assert_eq!(param(INDEX_NR_SENS).category, ParamCategory::GlobalNr);
        assert_eq!(param(INDEX_NR_DECAY).category, ParamCategory::GlobalNr);
        assert_eq!(param(INDEX_SPK_EQ_GROUP).category, ParamCategory::SpkEq);
        assert_eq!(param(92).category, ParamCategory::AuxEq);
        assert_eq!(param(103).category, ParamCategory::AuxEq);
        assert_eq!(param(114).category, ParamCategory::SpkEq);
        assert_eq!(param(125).category, ParamCategory::SpkEq);
    }

    #[test]
    fn new_flags_reject_out_of_range_ui_values() {
        for index in [77, 85, 109, 110, 90, 91] {
            assert!(parameter_cc_value(index, 2).is_err());
            assert!(parameter_cc_value(index, 127).is_err());
        }
    }

    #[test]
    fn new_percent_params_reject_out_of_range_ui_values() {
        for index in [79, 80, 84, 86, 87, 89, 106, 107, 108, 111, 112, 92, 103, 114, 125] {
            assert!(parameter_cc_value(index, 101).is_err());
        }
    }

    #[test]
    fn dynamic_params_are_marked_and_rejected_by_conversions() {
        for index in [78, 81, 83] {
            let meta = param(index);
            assert_eq!(meta.ui_range, UiRange::Dynamic);
            assert!(validate_ui_value(meta, 0).is_err());
            assert!(ui_to_raw(meta, 0).is_err());
            assert!(raw_to_ui(meta, 0).is_err());
        }
    }

    #[test]
    fn lookup_by_name_ignores_case_and_separators() {
        assert_eq!(param_by_name("master").map(|p| p.index), Some(73));
        assert_eq!(param_by_name("RECORDING LV").map(|p| p.index), Some(86));
        assert_eq!(param_by_name("recording_lv").map(|p| p.index), Some(86));
        assert_eq!(param_by_name("Tuner State").map(|p| p.index), Some(11));
        assert_eq!(param_by_name("SPK-EQ12").map(|p| p.index), Some(125));
        assert!(param_by_name("inexistant").is_none());
    }

    #[test]
    fn ui_raw_conversion_respects_metadata() {
        let master = param(INDEX_MASTER);
        assert_eq!(ui_to_raw(master, 0).ok(), Some(0));
        assert_eq!(ui_to_raw(master, 50).ok(), Some(64));
        assert_eq!(ui_to_raw(master, 100).ok(), Some(127));
        assert_eq!(raw_to_ui(master, 64).ok(), Some(50));
        assert!(ui_to_raw(master, 101).is_err());
        assert!(raw_to_ui(master, 128).is_err());
        assert_eq!(ui_to_raw(master, 50).ok(), ui_percent_to_midi(50).ok());
        assert_eq!(raw_to_ui(master, 64).ok(), midi_to_ui_percent(64).ok());

        let tuner_state = param(INDEX_TUNER_STATE);
        assert_eq!(ui_to_raw(tuner_state, 0).ok(), Some(0x00));
        assert_eq!(ui_to_raw(tuner_state, 1).ok(), Some(0x7F));
        assert_eq!(raw_to_ui(tuner_state, 0x7F).ok(), Some(1));
        assert!(raw_to_ui(tuner_state, 0x40).is_err());

        let block = param(INDEX_BLOCK_AMP);
        assert!(validate_ui_value(block, 0).is_err());
        assert!(validate_ui_value(block, 1).is_ok());
        assert!(ui_to_raw(block, 1).is_err());

        let reserved = param(0);
        assert!(ui_to_raw(reserved, 0).is_err());
        assert!(raw_to_ui(reserved, 0).is_err());
    }

    #[test]
    fn percent_conversions_map_bounds() {
        assert_eq!(ui_percent_to_midi(0).ok(), Some(0));
        assert_eq!(ui_percent_to_midi(100).ok(), Some(127));
        assert_eq!(ui_percent_to_midi(50).ok(), Some(64));
        assert!(ui_percent_to_midi(101).is_err());
        assert_eq!(midi_to_ui_percent(0).ok(), Some(0));
        assert_eq!(midi_to_ui_percent(127).ok(), Some(100));
        assert!(midi_to_ui_percent(128).is_err());
    }

    #[test]
    fn parameter_cc_value_converts_ui_to_raw_for_confirmed_indexes() {
        assert_eq!(parameter_cc_value(INDEX_MASTER, 50).ok(), Some(64));
        assert_eq!(parameter_cc_value(23, 0).ok(), Some(0));
        assert_eq!(parameter_cc_value(23, 100).ok(), Some(127));
        assert_eq!(parameter_cc_value(INDEX_TUNER_STATE, 1).ok(), Some(0x7F));
        assert_eq!(parameter_cc_value(INDEX_NR_ENABLE, 1).ok(), Some(127));
    }

    #[test]
    fn parameter_cc_value_refuses_non_sendable_indexes() {
        assert!(parameter_cc_value(INDEX_PRO_SCENE, 1).is_err());
        assert!(parameter_cc_value(INDEX_BLOCK_AMP, 1).is_err());
        assert!(parameter_cc_value(78, 1).is_err());
        assert!(parameter_cc_value(104, 1).is_err());
        assert!(parameter_cc_value(0, 0).is_err());
        assert!(parameter_cc_value(23, 101).is_err());
        assert!(parameter_cc_value(128, 0).is_err());
    }

    #[test]
    fn dynamic_params_match_dynamic_entries_of_table() {
        let dynamic_indexes: Vec<u8> = all_params()
            .iter()
            .filter(|param| param.ui_range == UiRange::Dynamic)
            .map(|param| param.index)
            .collect();
        assert_eq!(dynamic_indexes, [78, 81, 83]);

        for kind in [
            DynamicParam::DrumType,
            DynamicParam::LoopState,
            DynamicParam::PresetRange,
        ] {
            assert_eq!(param(kind.index()).ui_range, UiRange::Dynamic);
            assert_eq!(DynamicParam::from_index(kind.index()), Some(kind));
        }
        assert!(DynamicParam::from_index(INDEX_MASTER).is_none());
    }

    #[test]
    fn dynamic_value_keeps_raw_7bit_value_only() {
        let Ok(value) = DynamicValue::new(DynamicParam::LoopState, 0x7F) else {
            panic!("valeur brute 0x7F doit etre valide");
        };
        assert_eq!(value.param(), DynamicParam::LoopState);
        assert_eq!(value.raw(), 0x7F);
    }

    #[test]
    fn dynamic_value_rejects_non_7bit_raw_values() {
        assert!(DynamicValue::new(DynamicParam::DrumType, 0).is_ok());
        assert!(DynamicValue::new(DynamicParam::DrumType, 127).is_ok());
        assert!(DynamicValue::new(DynamicParam::DrumType, 128).is_err());
    }

    #[test]
    fn dynamic_value_serializes_as_raw_representation() {
        let Ok(value) = DynamicValue::new(DynamicParam::PresetRange, 5) else {
            panic!("valeur brute 5 doit etre valide");
        };
        let Ok(json) = serde_json::to_string(&value) else {
            panic!("serialisation JSON attendue");
        };
        assert_eq!(json, r#"{"param":"preset_range","raw":5}"#);
    }
}
