use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

use crate::nux_params;

/// Valeur maximale autorisee pour un parametre MIDI (7 bits).
const MIDI_VALUE_MAX: u8 = 0x7F;

/// Etat des blocs d'effets (activation/modele, index 1-9).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BlocksState {
    /// Compresseur (index 1).
    pub cmp: u8,
    /// Effet (index 2).
    pub efx: u8,
    /// Ampli (index 3).
    pub amp: u8,
    /// EQ (index 4).
    pub eq: u8,
    /// Noise Gate (index 5).
    pub nr: u8,
    /// Modulation (index 6).
    pub mod_: u8,
    /// Delay (index 7).
    pub dly: u8,
    /// Reverb (index 8).
    pub rvb: u8,
    /// Cab Sim (index 9).
    pub cab: u8,
}

impl BlocksState {
    /// Met a jour un bloc par son index interne (1-9).
    pub fn set_block(&mut self, index: u8, value: u8) -> Result<()> {
        if !(1..=9).contains(&index) {
            bail!("Index de bloc invalide: {index} (attendu 1-9)");
        }
        // Les blocs ont une borne inferieure 1, pas de borne superieure documentee
        if value < 1 {
            bail!("Valeur de bloc invalide: {value} (attendu >= 1)");
        }
        match index {
            1 => self.cmp = value,
            2 => self.efx = value,
            3 => self.amp = value,
            4 => self.eq = value,
            5 => self.nr = value,
            6 => self.mod_ = value,
            7 => self.dly = value,
            8 => self.rvb = value,
            9 => self.cab = value,
            _ => unreachable!(),
        }
        Ok(())
    }

    /// Retourne la valeur d'un bloc par son index interne (1-9).
    pub fn get_block(&self, index: u8) -> Option<u8> {
        match index {
            1 => Some(self.cmp),
            2 => Some(self.efx),
            3 => Some(self.amp),
            4 => Some(self.eq),
            5 => Some(self.nr),
            6 => Some(self.mod_),
            7 => Some(self.dly),
            8 => Some(self.rvb),
            9 => Some(self.cab),
            _ => None,
        }
    }
}

/// Etat des potentiometres (knobs) par bloc (index 13-70).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct KnobsState {
    // CMP (13-16)
    pub cmp_knob_1: u8,
    pub cmp_knob_2: u8,
    pub cmp_knob_3: u8,
    pub cmp_knob_4: u8,
    // EFX (17-22)
    pub efx_knob_1: u8,
    pub efx_knob_2: u8,
    pub efx_knob_3: u8,
    pub efx_knob_4: u8,
    pub efx_knob_5: u8,
    pub efx_knob_6: u8,
    // AMP (23-30)
    pub amp_knob_1: u8,
    pub amp_knob_2: u8,
    pub amp_knob_3: u8,
    pub amp_knob_4: u8,
    pub amp_knob_5: u8,
    pub amp_knob_6: u8,
    pub amp_knob_7: u8,
    pub amp_knob_8: u8,
    // EQ (31-42)
    pub eq_knob_1: u8,
    pub eq_knob_2: u8,
    pub eq_knob_3: u8,
    pub eq_knob_4: u8,
    pub eq_knob_5: u8,
    pub eq_knob_6: u8,
    pub eq_knob_7: u8,
    pub eq_knob_8: u8,
    pub eq_knob_9: u8,
    pub eq_knob_10: u8,
    pub eq_knob_11: u8,
    pub eq_knob_12: u8,
    // NR (43-46)
    pub nr_knob_1: u8,
    pub nr_knob_2: u8,
    pub nr_knob_3: u8,
    pub nr_knob_4: u8,
    // MOD (47-52)
    pub mod_knob_1: u8,
    pub mod_knob_2: u8,
    pub mod_knob_3: u8,
    pub mod_knob_4: u8,
    pub mod_knob_5: u8,
    pub mod_knob_6: u8,
    // DLY (53-60)
    pub dly_knob_1: u8,
    pub dly_knob_2: u8,
    pub dly_knob_3: u8,
    pub dly_knob_4: u8,
    pub dly_knob_5: u8,
    pub dly_knob_6: u8,
    pub dly_knob_7: u8,
    pub dly_knob_8: u8,
    // RVB (61-64)
    pub rvb_knob_1: u8,
    pub rvb_knob_2: u8,
    pub rvb_knob_3: u8,
    pub rvb_knob_4: u8,
    // CAB (65-70)
    pub cab_knob_1: u8,
    pub cab_knob_2: u8,
    pub cab_knob_3: u8,
    pub cab_knob_4: u8,
    pub cab_knob_5: u8,
    pub cab_knob_6: u8,
}

impl KnobsState {
    /// Met a jour un knob par son index interne (13-70).
    pub fn set_knob(&mut self, index: u8, value: u8) -> Result<()> {
        if !(13..=70).contains(&index) {
            bail!("Index de knob invalide: {index} (attendu 13-70)");
        }
        if value > 100 {
            bail!("Valeur UI invalide pour knob: {value} (attendu 0-100)");
        }
        // Utilise une correspondance directe index -> champ
        match index {
            13 => self.cmp_knob_1 = value,
            14 => self.cmp_knob_2 = value,
            15 => self.cmp_knob_3 = value,
            16 => self.cmp_knob_4 = value,
            17 => self.efx_knob_1 = value,
            18 => self.efx_knob_2 = value,
            19 => self.efx_knob_3 = value,
            20 => self.efx_knob_4 = value,
            21 => self.efx_knob_5 = value,
            22 => self.efx_knob_6 = value,
            23 => self.amp_knob_1 = value,
            24 => self.amp_knob_2 = value,
            25 => self.amp_knob_3 = value,
            26 => self.amp_knob_4 = value,
            27 => self.amp_knob_5 = value,
            28 => self.amp_knob_6 = value,
            29 => self.amp_knob_7 = value,
            30 => self.amp_knob_8 = value,
            31 => self.eq_knob_1 = value,
            32 => self.eq_knob_2 = value,
            33 => self.eq_knob_3 = value,
            34 => self.eq_knob_4 = value,
            35 => self.eq_knob_5 = value,
            36 => self.eq_knob_6 = value,
            37 => self.eq_knob_7 = value,
            38 => self.eq_knob_8 = value,
            39 => self.eq_knob_9 = value,
            40 => self.eq_knob_10 = value,
            41 => self.eq_knob_11 = value,
            42 => self.eq_knob_12 = value,
            43 => self.nr_knob_1 = value,
            44 => self.nr_knob_2 = value,
            45 => self.nr_knob_3 = value,
            46 => self.nr_knob_4 = value,
            47 => self.mod_knob_1 = value,
            48 => self.mod_knob_2 = value,
            49 => self.mod_knob_3 = value,
            50 => self.mod_knob_4 = value,
            51 => self.mod_knob_5 = value,
            52 => self.mod_knob_6 = value,
            53 => self.dly_knob_1 = value,
            54 => self.dly_knob_2 = value,
            55 => self.dly_knob_3 = value,
            56 => self.dly_knob_4 = value,
            57 => self.dly_knob_5 = value,
            58 => self.dly_knob_6 = value,
            59 => self.dly_knob_7 = value,
            60 => self.dly_knob_8 = value,
            61 => self.rvb_knob_1 = value,
            62 => self.rvb_knob_2 = value,
            63 => self.rvb_knob_3 = value,
            64 => self.rvb_knob_4 = value,
            65 => self.cab_knob_1 = value,
            66 => self.cab_knob_2 = value,
            67 => self.cab_knob_3 = value,
            68 => self.cab_knob_4 = value,
            69 => self.cab_knob_5 = value,
            70 => self.cab_knob_6 = value,
            _ => unreachable!(),
        }
        Ok(())
    }

    /// Retourne la valeur UI (0-100) d'un knob par son index interne (13-70).
    pub fn get_knob(&self, index: u8) -> Option<u8> {
        match index {
            13 => Some(self.cmp_knob_1),
            14 => Some(self.cmp_knob_2),
            15 => Some(self.cmp_knob_3),
            16 => Some(self.cmp_knob_4),
            17 => Some(self.efx_knob_1),
            18 => Some(self.efx_knob_2),
            19 => Some(self.efx_knob_3),
            20 => Some(self.efx_knob_4),
            21 => Some(self.efx_knob_5),
            22 => Some(self.efx_knob_6),
            23 => Some(self.amp_knob_1),
            24 => Some(self.amp_knob_2),
            25 => Some(self.amp_knob_3),
            26 => Some(self.amp_knob_4),
            27 => Some(self.amp_knob_5),
            28 => Some(self.amp_knob_6),
            29 => Some(self.amp_knob_7),
            30 => Some(self.amp_knob_8),
            31 => Some(self.eq_knob_1),
            32 => Some(self.eq_knob_2),
            33 => Some(self.eq_knob_3),
            34 => Some(self.eq_knob_4),
            35 => Some(self.eq_knob_5),
            36 => Some(self.eq_knob_6),
            37 => Some(self.eq_knob_7),
            38 => Some(self.eq_knob_8),
            39 => Some(self.eq_knob_9),
            40 => Some(self.eq_knob_10),
            41 => Some(self.eq_knob_11),
            42 => Some(self.eq_knob_12),
            43 => Some(self.nr_knob_1),
            44 => Some(self.nr_knob_2),
            45 => Some(self.nr_knob_3),
            46 => Some(self.nr_knob_4),
            47 => Some(self.mod_knob_1),
            48 => Some(self.mod_knob_2),
            49 => Some(self.mod_knob_3),
            50 => Some(self.mod_knob_4),
            51 => Some(self.mod_knob_5),
            52 => Some(self.mod_knob_6),
            53 => Some(self.dly_knob_1),
            54 => Some(self.dly_knob_2),
            55 => Some(self.dly_knob_3),
            56 => Some(self.dly_knob_4),
            57 => Some(self.dly_knob_5),
            58 => Some(self.dly_knob_6),
            59 => Some(self.dly_knob_7),
            60 => Some(self.dly_knob_8),
            61 => Some(self.rvb_knob_1),
            62 => Some(self.rvb_knob_2),
            63 => Some(self.rvb_knob_3),
            64 => Some(self.rvb_knob_4),
            65 => Some(self.cab_knob_1),
            66 => Some(self.cab_knob_2),
            67 => Some(self.cab_knob_3),
            68 => Some(self.cab_knob_4),
            69 => Some(self.cab_knob_5),
            70 => Some(self.cab_knob_6),
            _ => None,
        }
    }
}

/// Etat de l'accordeur (index 11, 12, 71, 72) - principalement en lecture.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TunerState {
    /// Etat on/off (index 11): 0=off, 1=on (valeur brute 0x00/0x7F).
    pub state: u8,
    /// Note detectee (index 12): 1-12.
    pub note: u8,
    /// Numero de corde (index 71): 1-6.
    pub string_number: u8,
    /// Cents (index 72): 0-100 (pourcentage).
    pub cent: u8,
}

/// Etat de la boite a rythmes (index 77, 79, 106, 107, 108).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DrumState {
    /// Activation (index 77): 0=off, 1=on.
    pub enabled: u8,
    /// Niveau (index 79): 0-100.
    pub level: u8,
    /// Basses EQ (index 106): 0-100.
    pub bass: u8,
    /// Mediums EQ (index 107): 0-100.
    pub middle: u8,
    /// Aigus EQ (index 108): 0-100.
    pub treble: u8,
}

/// Etat du looper (index 80, 109).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LooperState {
    /// Niveau (index 80): 0-100.
    pub level: u8,
    /// Auto-record (index 109): 0=off, 1=on.
    pub auto_record: u8,
}

/// Etat audio USB / Micro / Aux (index 82-91).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UsbAudioState {
    /// Groupe EQ Aux (index 82): 0-3.
    pub aux_eq_group: u8,
    /// Volume micro (index 84): 0-100.
    pub mic_volume: u8,
    /// Mute micro (index 85): 0=off, 1=on.
    pub mic_mute: u8,
    /// Niveau enregistrement (index 86): 0-100.
    pub recording_level: u8,
    /// Niveau lecture (index 87): 0-100.
    pub playback_level: u8,
    /// Mode audio (index 88): 0-2.
    pub audio_mode: u8,
    /// Dry/Wet (index 89): 0-100.
    pub dry_wet: u8,
    /// Mute Aux (index 90): 0=off, 1=on.
    pub aux_mute: u8,
    /// Phase Aux (index 91): 0=off, 1=on.
    pub aux_phase: u8,
}

/// Etat EQ Auxiliaire 12 bandes (index 92-103).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AuxEqState {
    pub eq1: u8,
    pub eq2: u8,
    pub eq3: u8,
    pub eq4: u8,
    pub eq5: u8,
    pub eq6: u8,
    pub eq7: u8,
    pub eq8: u8,
    pub eq9: u8,
    pub eq10: u8,
    pub eq11: u8,
    pub eq12: u8,
}

impl AuxEqState {
    /// Met a jour une bande EQ par son index interne (92-103).
    pub fn set_band(&mut self, index: u8, value: u8) -> Result<()> {
        if !(92..=103).contains(&index) {
            bail!("Index EQ Aux invalide: {index} (attendu 92-103)");
        }
        if value > 100 {
            bail!("Valeur UI invalide pour EQ Aux: {value} (attendu 0-100)");
        }
        match index {
            92 => self.eq1 = value,
            93 => self.eq2 = value,
            94 => self.eq3 = value,
            95 => self.eq4 = value,
            96 => self.eq5 = value,
            97 => self.eq6 = value,
            98 => self.eq7 = value,
            99 => self.eq8 = value,
            100 => self.eq9 = value,
            101 => self.eq10 = value,
            102 => self.eq11 = value,
            103 => self.eq12 = value,
            _ => unreachable!(),
        }
        Ok(())
    }

    /// Retourne la valeur UI (0-100) d'une bande EQ Aux par son index interne (92-103).
    pub fn get_band(&self, index: u8) -> Option<u8> {
        match index {
            92 => Some(self.eq1),
            93 => Some(self.eq2),
            94 => Some(self.eq3),
            95 => Some(self.eq4),
            96 => Some(self.eq5),
            97 => Some(self.eq6),
            98 => Some(self.eq7),
            99 => Some(self.eq8),
            100 => Some(self.eq9),
            101 => Some(self.eq10),
            102 => Some(self.eq11),
            103 => Some(self.eq12),
            _ => None,
        }
    }
}

/// Etat Noise Gate Global (index 110-112).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GlobalNrState {
    /// Activation (index 110): 0=off, 1=on.
    pub enabled: u8,
    /// Sensibilite (index 111): 0-100.
    pub sens: u8,
    /// Decay (index 112): 0-100.
    pub decay: u8,
}

/// Etat EQ Haut-parleur 12 bandes (index 113-125).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SpkEqState {
    /// Groupe (index 113): 0-3.
    pub group: u8,
    pub eq1: u8,
    pub eq2: u8,
    pub eq3: u8,
    pub eq4: u8,
    pub eq5: u8,
    pub eq6: u8,
    pub eq7: u8,
    pub eq8: u8,
    pub eq9: u8,
    pub eq10: u8,
    pub eq11: u8,
    pub eq12: u8,
}

impl SpkEqState {
    /// Met a jour un parametre EQ SPK par son index interne (113-125).
    pub fn set_spk(&mut self, index: u8, value: u8) -> Result<()> {
        if !(113..=125).contains(&index) {
            bail!("Index EQ SPK invalide: {index} (attendu 113-125)");
        }
        if index == 113 {
            if value > 3 {
                bail!("Valeur UI invalide pour groupe SPK EQ: {value} (attendu 0-3)");
            }
            self.group = value;
        } else {
            if value > 100 {
                bail!("Valeur UI invalide pour EQ SPK: {value} (attendu 0-100)");
            }
            match index {
                114 => self.eq1 = value,
                115 => self.eq2 = value,
                116 => self.eq3 = value,
                117 => self.eq4 = value,
                118 => self.eq5 = value,
                119 => self.eq6 = value,
                120 => self.eq7 = value,
                121 => self.eq8 = value,
                122 => self.eq9 = value,
                123 => self.eq10 = value,
                124 => self.eq11 = value,
                125 => self.eq12 = value,
                _ => unreachable!(),
            }
        }
        Ok(())
    }

    /// Retourne la valeur d'un parametre EQ SPK par son index interne (113-125).
    pub fn get_spk(&self, index: u8) -> Option<u8> {
        match index {
            113 => Some(self.group),
            114 => Some(self.eq1),
            115 => Some(self.eq2),
            116 => Some(self.eq3),
            117 => Some(self.eq4),
            118 => Some(self.eq5),
            119 => Some(self.eq6),
            120 => Some(self.eq7),
            121 => Some(self.eq8),
            122 => Some(self.eq9),
            123 => Some(self.eq10),
            124 => Some(self.eq11),
            125 => Some(self.eq12),
            _ => None,
        }
    }
}

/// Etat courant connu de l'ampli NUX Mighty 20 MKII.
///
/// Les champs reflechissent les parametres confirmes par la table MIDI
/// (`MIDI_TABLE_NUX_MIGHTY_20_MKII.md`) et le protocole valide sur materiel.
/// Les valeurs UI sont stockees (0-100 pour la plupart, bornes specifiques sinon).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AmpState {
    /// Channel courant (1-7), si connu.
    pub channel: Option<u8>,
    /// Pro Scene courante du channel (1-3), si connue.
    pub scene: Option<u8>,
    /// Volume master general (index interne 73 / 0x49), plage 0-127 (valeur MIDI brute).
    pub master: u8,
    /// Etat des blocs d'effets (index 1-9).
    pub blocks: BlocksState,
    /// Etat des potentiometres (index 13-70), valeurs UI 0-100.
    pub knobs: KnobsState,
    /// Etat de l'accordeur (index 11, 12, 71, 72).
    pub tuner: TunerState,
    /// Etat de la boite a rythmes (index 77, 79, 106-108).
    pub drum: DrumState,
    /// Etat du looper (index 80, 109).
    pub looper: LooperState,
    /// Etat audio USB / Micro / Aux (index 82-91).
    pub usb_audio: UsbAudioState,
    /// Etat EQ Auxiliaire 12 bandes (index 92-103), valeurs UI 0-100.
    pub aux_eq: AuxEqState,
    /// Etat Noise Gate Global (index 110-112).
    pub global_nr: GlobalNrState,
    /// Etat EQ Haut-parleur 12 bandes (index 113-125), valeurs UI 0-100 (groupe 0-3).
    pub spk_eq: SpkEqState,
}

impl AmpState {
    /// Cree un etat d'ampli avec les valeurs par defaut.
    pub fn new() -> Self {
        Self::default()
    }

    /// Met a jour le channel et la scene courants apres validation (channel 1-7, scene 1-3).
    pub fn set_channel_scene(&mut self, channel: u8, scene: u8) -> Result<()> {
        nux_params::channel_scene_to_program(channel, scene)?;
        self.channel = Some(channel);
        self.scene = Some(scene);
        Ok(())
    }

    /// Met a jour le volume master apres validation de la plage MIDI (0-127).
    pub fn set_master(&mut self, master: u8) -> Result<()> {
        validate_midi_value("master", master)?;
        self.master = master;
        Ok(())
    }

    /// Met a jour un bloc d'effet par son index interne (1-9).
    pub fn set_block(&mut self, index: u8, value: u8) -> Result<()> {
        self.blocks.set_block(index, value)
    }

    /// Met a jour un knob par son index interne (13-70), valeur UI 0-100.
    pub fn set_knob(&mut self, index: u8, value: u8) -> Result<()> {
        self.knobs.set_knob(index, value)
    }

    /// Met a jour un parametre de l'accordeur (principalement pour mise a jour depuis l'ampli).
    pub fn set_tuner_state(&mut self, state: u8) -> Result<()> {
        if state > 1 {
            bail!("Valeur etat accordeur invalide: {state} (attendu 0-1)");
        }
        self.tuner.state = state;
        Ok(())
    }

    pub fn set_tuner_note(&mut self, note: u8) -> Result<()> {
        if !(1..=12).contains(&note) {
            bail!("Note accordeur invalide: {note} (attendu 1-12)");
        }
        self.tuner.note = note;
        Ok(())
    }

    pub fn set_tuner_string(&mut self, string: u8) -> Result<()> {
        if !(1..=6).contains(&string) {
            bail!("Numero de corde invalide: {string} (attendu 1-6)");
        }
        self.tuner.string_number = string;
        Ok(())
    }

    pub fn set_tuner_cent(&mut self, cent: u8) -> Result<()> {
        if cent > 100 {
            bail!("Valeur cent invalide: {cent} (attendu 0-100)");
        }
        self.tuner.cent = cent;
        Ok(())
    }

    /// Met a jour un parametre de la boite a rythmes.
    pub fn set_drum_enabled(&mut self, enabled: u8) -> Result<()> {
        if enabled > 1 {
            bail!("Valeur drum enabled invalide: {enabled} (attendu 0-1)");
        }
        self.drum.enabled = enabled;
        Ok(())
    }

    pub fn set_drum_level(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            bail!("Valeur drum level invalide: {level} (attendu 0-100)");
        }
        self.drum.level = level;
        Ok(())
    }

    pub fn set_drum_bass(&mut self, bass: u8) -> Result<()> {
        if bass > 100 {
            bail!("Valeur drum bass invalide: {bass} (attendu 0-100)");
        }
        self.drum.bass = bass;
        Ok(())
    }

    pub fn set_drum_middle(&mut self, middle: u8) -> Result<()> {
        if middle > 100 {
            bail!("Valeur drum middle invalide: {middle} (attendu 0-100)");
        }
        self.drum.middle = middle;
        Ok(())
    }

    pub fn set_drum_treble(&mut self, treble: u8) -> Result<()> {
        if treble > 100 {
            bail!("Valeur drum treble invalide: {treble} (attendu 0-100)");
        }
        self.drum.treble = treble;
        Ok(())
    }

    /// Met a jour un parametre du looper.
    pub fn set_looper_level(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            bail!("Valeur looper level invalide: {level} (attendu 0-100)");
        }
        self.looper.level = level;
        Ok(())
    }

    pub fn set_looper_auto_record(&mut self, auto_record: u8) -> Result<()> {
        if auto_record > 1 {
            bail!("Valeur looper auto_record invalide: {auto_record} (attendu 0-1)");
        }
        self.looper.auto_record = auto_record;
        Ok(())
    }

    /// Met a jour un parametre audio USB.
    pub fn set_usb_audio_aux_eq_group(&mut self, group: u8) -> Result<()> {
        if group > 3 {
            bail!("Groupe EQ Aux invalide: {group} (attendu 0-3)");
        }
        self.usb_audio.aux_eq_group = group;
        Ok(())
    }

    pub fn set_usb_audio_mic_volume(&mut self, volume: u8) -> Result<()> {
        if volume > 100 {
            bail!("Volume micro invalide: {volume} (attendu 0-100)");
        }
        self.usb_audio.mic_volume = volume;
        Ok(())
    }

    pub fn set_usb_audio_mic_mute(&mut self, mute: u8) -> Result<()> {
        if mute > 1 {
            bail!("Valeur mic mute invalide: {mute} (attendu 0-1)");
        }
        self.usb_audio.mic_mute = mute;
        Ok(())
    }

    pub fn set_usb_audio_recording_level(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            bail!("Niveau enregistrement invalide: {level} (attendu 0-100)");
        }
        self.usb_audio.recording_level = level;
        Ok(())
    }

    pub fn set_usb_audio_playback_level(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            bail!("Niveau lecture invalide: {level} (attendu 0-100)");
        }
        self.usb_audio.playback_level = level;
        Ok(())
    }

    pub fn set_usb_audio_audio_mode(&mut self, mode: u8) -> Result<()> {
        if mode > 2 {
            bail!("Mode audio invalide: {mode} (attendu 0-2)");
        }
        self.usb_audio.audio_mode = mode;
        Ok(())
    }

    pub fn set_usb_audio_dry_wet(&mut self, dry_wet: u8) -> Result<()> {
        if dry_wet > 100 {
            bail!("Valeur dry/wet invalide: {dry_wet} (attendu 0-100)");
        }
        self.usb_audio.dry_wet = dry_wet;
        Ok(())
    }

    pub fn set_usb_audio_aux_mute(&mut self, mute: u8) -> Result<()> {
        if mute > 1 {
            bail!("Valeur aux mute invalide: {mute} (attendu 0-1)");
        }
        self.usb_audio.aux_mute = mute;
        Ok(())
    }

    pub fn set_usb_audio_aux_phase(&mut self, phase: u8) -> Result<()> {
        if phase > 1 {
            bail!("Valeur aux phase invalide: {phase} (attendu 0-1)");
        }
        self.usb_audio.aux_phase = phase;
        Ok(())
    }

    /// Met a jour une bande de l'EQ Auxiliaire (index 92-103), valeur UI 0-100.
    pub fn set_aux_eq_band(&mut self, index: u8, value: u8) -> Result<()> {
        self.aux_eq.set_band(index, value)
    }

    /// Met a jour un parametre du Noise Gate Global.
    pub fn set_global_nr_enabled(&mut self, enabled: u8) -> Result<()> {
        if enabled > 1 {
            bail!("Valeur NR enabled invalide: {enabled} (attendu 0-1)");
        }
        self.global_nr.enabled = enabled;
        Ok(())
    }

    pub fn set_global_nr_sens(&mut self, sens: u8) -> Result<()> {
        if sens > 100 {
            bail!("Valeur NR sens invalide: {sens} (attendu 0-100)");
        }
        self.global_nr.sens = sens;
        Ok(())
    }

    pub fn set_global_nr_decay(&mut self, decay: u8) -> Result<()> {
        if decay > 100 {
            bail!("Valeur NR decay invalide: {decay} (attendu 0-100)");
        }
        self.global_nr.decay = decay;
        Ok(())
    }

    /// Met a jour un parametre de l'EQ Haut-parleur (index 113-125).
    pub fn set_spk_eq(&mut self, index: u8, value: u8) -> Result<()> {
        self.spk_eq.set_spk(index, value)
    }
}

/// Verifie qu'une valeur de parametre MIDI est dans l'intervalle valide (0-127).
fn validate_midi_value(name: &str, value: u8) -> Result<()> {
    if value > MIDI_VALUE_MAX {
        bail!("Valeur MIDI invalide pour {name}: {value} (attendu 0-127)");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_has_expected_values() {
        let state = AmpState::default();
        assert_eq!(state.channel, None);
        assert_eq!(state.scene, None);
        assert_eq!(state.master, 0);
        assert_eq!(state.blocks, BlocksState::default());
        assert_eq!(state.knobs, KnobsState::default());
        assert_eq!(state.tuner, TunerState::default());
        assert_eq!(state.drum, DrumState::default());
        assert_eq!(state.looper, LooperState::default());
        assert_eq!(state.usb_audio, UsbAudioState::default());
        assert_eq!(state.aux_eq, AuxEqState::default());
        assert_eq!(state.global_nr, GlobalNrState::default());
        assert_eq!(state.spk_eq, SpkEqState::default());
    }

    #[test]
    fn setters_update_state_for_valid_values() {
        let mut state = AmpState::new();

        assert!(state.set_channel_scene(2, 3).is_ok());
        assert!(state.set_master(127).is_ok());
        assert!(state.set_block(3, 5).is_ok());
        assert!(state.set_knob(23, 50).is_ok());
        assert!(state.set_tuner_state(1).is_ok());
        assert!(state.set_tuner_note(6).is_ok());
        assert!(state.set_tuner_string(3).is_ok());
        assert!(state.set_tuner_cent(25).is_ok());
        assert!(state.set_drum_enabled(1).is_ok());
        assert!(state.set_drum_level(75).is_ok());
        assert!(state.set_drum_bass(60).is_ok());
        assert!(state.set_drum_middle(50).is_ok());
        assert!(state.set_drum_treble(40).is_ok());
        assert!(state.set_looper_level(80).is_ok());
        assert!(state.set_looper_auto_record(1).is_ok());
        assert!(state.set_usb_audio_aux_eq_group(2).is_ok());
        assert!(state.set_usb_audio_mic_volume(90).is_ok());
        assert!(state.set_usb_audio_mic_mute(0).is_ok());
        assert!(state.set_usb_audio_recording_level(70).is_ok());
        assert!(state.set_usb_audio_playback_level(80).is_ok());
        assert!(state.set_usb_audio_audio_mode(1).is_ok());
        assert!(state.set_usb_audio_dry_wet(50).is_ok());
        assert!(state.set_usb_audio_aux_mute(0).is_ok());
        assert!(state.set_usb_audio_aux_phase(1).is_ok());
        assert!(state.set_aux_eq_band(92, 60).is_ok());
        assert!(state.set_global_nr_enabled(1).is_ok());
        assert!(state.set_global_nr_sens(50).is_ok());
        assert!(state.set_global_nr_decay(40).is_ok());
        assert!(state.set_spk_eq(113, 1).is_ok());
        assert!(state.set_spk_eq(114, 70).is_ok());

        assert_eq!(state.channel, Some(2));
        assert_eq!(state.scene, Some(3));
        assert_eq!(state.master, 127);
        assert_eq!(state.blocks.amp, 5);
        assert_eq!(state.knobs.amp_knob_1, 50);
        assert_eq!(state.tuner.state, 1);
        assert_eq!(state.tuner.note, 6);
        assert_eq!(state.tuner.string_number, 3);
        assert_eq!(state.tuner.cent, 25);
        assert_eq!(state.drum.enabled, 1);
        assert_eq!(state.drum.level, 75);
        assert_eq!(state.drum.bass, 60);
        assert_eq!(state.drum.middle, 50);
        assert_eq!(state.drum.treble, 40);
        assert_eq!(state.looper.level, 80);
        assert_eq!(state.looper.auto_record, 1);
        assert_eq!(state.usb_audio.aux_eq_group, 2);
        assert_eq!(state.usb_audio.mic_volume, 90);
        assert_eq!(state.usb_audio.mic_mute, 0);
        assert_eq!(state.usb_audio.recording_level, 70);
        assert_eq!(state.usb_audio.playback_level, 80);
        assert_eq!(state.usb_audio.audio_mode, 1);
        assert_eq!(state.usb_audio.dry_wet, 50);
        assert_eq!(state.usb_audio.aux_mute, 0);
        assert_eq!(state.usb_audio.aux_phase, 1);
        assert_eq!(state.aux_eq.eq1, 60);
        assert_eq!(state.global_nr.enabled, 1);
        assert_eq!(state.global_nr.sens, 50);
        assert_eq!(state.global_nr.decay, 40);
        assert_eq!(state.spk_eq.group, 1);
        assert_eq!(state.spk_eq.eq1, 70);
    }

    #[test]
    fn setters_reject_out_of_range_values() {
        let mut state = AmpState::new();

        assert!(state.set_channel_scene(8, 1).is_err());
        assert!(state.set_channel_scene(1, 4).is_err());
        assert!(state.set_master(128).is_err());
        assert!(state.set_block(0, 1).is_err());
        assert!(state.set_block(10, 1).is_err());
        assert!(state.set_block(1, 0).is_err());
        assert!(state.set_knob(12, 50).is_err());
        assert!(state.set_knob(71, 50).is_err());
        assert!(state.set_knob(23, 101).is_err());
        assert!(state.set_tuner_state(2).is_err());
        assert!(state.set_tuner_note(0).is_err());
        assert!(state.set_tuner_note(13).is_err());
        assert!(state.set_tuner_string(0).is_err());
        assert!(state.set_tuner_string(7).is_err());
        assert!(state.set_tuner_cent(101).is_err());
        assert!(state.set_drum_enabled(2).is_err());
        assert!(state.set_drum_level(101).is_err());
        assert!(state.set_drum_bass(101).is_err());
        assert!(state.set_drum_middle(101).is_err());
        assert!(state.set_drum_treble(101).is_err());
        assert!(state.set_looper_level(101).is_err());
        assert!(state.set_looper_auto_record(2).is_err());
        assert!(state.set_usb_audio_aux_eq_group(4).is_err());
        assert!(state.set_usb_audio_mic_volume(101).is_err());
        assert!(state.set_usb_audio_mic_mute(2).is_err());
        assert!(state.set_usb_audio_recording_level(101).is_err());
        assert!(state.set_usb_audio_playback_level(101).is_err());
        assert!(state.set_usb_audio_audio_mode(3).is_err());
        assert!(state.set_usb_audio_dry_wet(101).is_err());
        assert!(state.set_usb_audio_aux_mute(2).is_err());
        assert!(state.set_usb_audio_aux_phase(2).is_err());
        assert!(state.set_aux_eq_band(91, 50).is_err());
        assert!(state.set_aux_eq_band(104, 50).is_err());
        assert!(state.set_aux_eq_band(92, 101).is_err());
        assert!(state.set_global_nr_enabled(2).is_err());
        assert!(state.set_global_nr_sens(101).is_err());
        assert!(state.set_global_nr_decay(101).is_err());
        assert!(state.set_spk_eq(112, 50).is_err());
        assert!(state.set_spk_eq(126, 50).is_err());
        assert!(state.set_spk_eq(113, 4).is_err());
        assert!(state.set_spk_eq(114, 101).is_err());

        assert_eq!(state, AmpState::default());
    }

    #[test]
    fn blocks_state_get_set() {
        let mut blocks = BlocksState::default();
        assert_eq!(blocks.get_block(1), Some(0));
        assert!(blocks.set_block(1, 3).is_ok());
        assert_eq!(blocks.get_block(1), Some(3));
        assert!(blocks.set_block(9, 7).is_ok());
        assert_eq!(blocks.get_block(9), Some(7));
        assert!(blocks.set_block(0, 1).is_err());
        assert!(blocks.set_block(10, 1).is_err());
    }

    #[test]
    fn knobs_state_get_set() {
        let mut knobs = KnobsState::default();
        assert_eq!(knobs.get_knob(13), Some(0));
        assert!(knobs.set_knob(13, 50).is_ok());
        assert_eq!(knobs.get_knob(13), Some(50));
        assert!(knobs.set_knob(70, 100).is_ok());
        assert_eq!(knobs.get_knob(70), Some(100));
        assert!(knobs.set_knob(12, 50).is_err());
        assert!(knobs.set_knob(71, 50).is_err());
        assert!(knobs.set_knob(23, 101).is_err());
    }

    #[test]
    fn aux_eq_state_get_set() {
        let mut aux_eq = AuxEqState::default();
        assert_eq!(aux_eq.get_band(92), Some(0));
        assert!(aux_eq.set_band(92, 50).is_ok());
        assert_eq!(aux_eq.get_band(92), Some(50));
        assert!(aux_eq.set_band(103, 100).is_ok());
        assert_eq!(aux_eq.get_band(103), Some(100));
        assert!(aux_eq.set_band(91, 50).is_err());
        assert!(aux_eq.set_band(104, 50).is_err());
        assert!(aux_eq.set_band(92, 101).is_err());
    }

    #[test]
    fn spk_eq_state_get_set() {
        let mut spk_eq = SpkEqState::default();
        assert_eq!(spk_eq.get_spk(113), Some(0));
        assert!(spk_eq.set_spk(113, 2).is_ok());
        assert_eq!(spk_eq.get_spk(113), Some(2));
        assert!(spk_eq.set_spk(114, 75).is_ok());
        assert_eq!(spk_eq.get_spk(114), Some(75));
        assert!(spk_eq.set_spk(125, 100).is_ok());
        assert_eq!(spk_eq.get_spk(125), Some(100));
        assert!(spk_eq.set_spk(112, 50).is_err());
        assert!(spk_eq.set_spk(126, 50).is_err());
        assert!(spk_eq.set_spk(113, 4).is_err());
        assert!(spk_eq.set_spk(114, 101).is_err());
    }
}
