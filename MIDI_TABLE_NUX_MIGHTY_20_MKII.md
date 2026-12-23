# Table MIDI - NUX Mighty 20 MKII

Sources officielles (NUX USA) :
- Page produit : https://nux.us
- Page support : https://nux.us
- Manuel PDF (EN) : https://cherubtechnology.com
- Manuel PDF (FR) : https://cherubtechnology.com

> Note : le manuel EN est en local à la racine du projet : `NUX_Mighty20MKII_UserManual_English.pdf` (9 pages, lu entièrement). **Il ne contient pas de table MIDI CC** : il n'y a pas de section « MIDI Implementation Chart ». La page support ne contient pas non plus de table (CC). Les spécifications ci-dessous proviennent de l'analyse de *NUX Mighty Editor (v2.4.3.12)* et de captures USB-MIDI réelles sur le matériel (`NUX NGA-20`).

Informations MIDI présentes dans le manuel :
- Page 04 (Settings) : ports MIDI Input / Output nommés `NUX NGA-20`.
- Page 12 : le MIDI Bluetooth passe par le module NBT-1 (USB-C) et l'app Mighty Amp ; audio Bluetooth et MIDI Bluetooth sont deux connexions distinctes.
- Page 10 : le bouton **MASTER** « contrôle le volume global de l'appareil » ; le bouton **LEVEL** contrôle le master du modèle d'ampli (à ne pas confondre).

## Messages MIDI observés sur le protocole

- **Program Change (PC)** : changement de preset et de Pro Scene (`0-20` / `0x00-0x14`).
- **Control Change (CC)** : changement de Pro Scene (`CC #76` / `0x4C`) et modification de paramètre (`control` 0-127, `valeur` 0-127).
- **SysEx** : trames propriétaires Cherub/NUX (`F0 43 58 70 ... F7`) — dump d'état uniquement (section 2) ; **non utilisé** pour l'écriture des paramètres.
- **Canal MIDI** : configurable (1-16), canal 1 par défaut.

## Ce qu'implémente réellement RustyNUX (statut au 2026-12-23, tâche 5.4)

- **Presets / scènes** : `change_channel_scene` → Program Change `0-20` + `CC #76` (séquence observée sur matériel).
- **Paramètres** : `set_parameter(index, ui_value)` et commandes typées → `CC index = valeur brute` (confirmé sur matériel pour les familles testées, section 4) ; index bloqués, réservés, `DYNAMIC` (78, 81, 83) et non documentés **refusés**.
- **Ports / canal** : sélection explicite du port de sortie (`set_selected_output_port`) ou auto-détection NUX ; canal MIDI 1-16 configurable.
- **Lecture** : aucun retour d'état du matériel par MIDI d'entrée (pas de SysEx d'écriture, pas de polling CC). L'état affiché dans l'UI est l'état logiciel connu (`AmpState`), pas un état lu sur l'ampli.
- **SysEx** : documenté mais non implémenté (aucune écriture de paramètre n'en a besoin, cf. section 4).

La référence complète des commandes est dans `README.md` (racine du projet).

---

# Documentation MIDI & SysEx — NUX Mighty 20 MKII (`NUX NGA-20`)

> **Note technique** : Données confirmées par capture USB-MIDI en direct sur `NUX NGA-20` et extraction de la section `.rdata` de *NUX Mighty Editor (v2.4.3.12)*. La plage MIDI brute est codée sur 7 bits (`0x00` à `0x7F`, soit `0` à `127`).

---

## 1. Program Change & Pro Scenes (21 emplacements : 7 Channels × 3 Scenes)

Le NUX Mighty 20 MKII dispose de **7 Channels (Presets 1 à 7)** contenant chacun **3 Pro Scenes (Scenes 1 à 3)**, soit **21 emplacements adressables directement** via **Program Change (`0x00` à `0x14`)**.

### Formule d'adressage
$$\text{Numéro PC} = (\text{Channel} \times 3) + \text{Scene}$$
*(avec `Channel` de `0` à `6` et `Scene` de `0` à `2`)*

* **Bouton physique `CHANNEL` de l'ampli** : incrémente le Program Change par pas de 3 (`C0 00` -> `C0 03` -> `C0 06` -> `C0 09` -> `C0 0C` -> `C0 0F` -> `C0 12`).
* **Changement de Pro Scene** : envoie le Program Change correspondant suivi du **Control Change `CC #76` (`0x4C`)** avec la valeur de la scène (`0x00` = Scene 1, `0x01` = Scene 2, `0x02` = Scene 3).

### Table complète des 21 combinaisons (Canal MIDI 1)

| Channel | Pro Scene 1 (`CC 4C 00`) | Pro Scene 2 (`CC 4C 01`) | Pro Scene 3 (`CC 4C 02`) |
| :--- | :--- | :--- | :--- |
| **Channel 1** | `C0 00` (PC 0) | `C0 01` (PC 1) | `C0 02` (PC 2) |
| **Channel 2** | `C0 03` (PC 3) | `C0 04` (PC 4) | `C0 05` (PC 5) |
| **Channel 3** | `C0 06` (PC 6) | `C0 07` (PC 7) | `C0 08` (PC 8) |
| **Channel 4** | `C0 09` (PC 9) | `C0 0A` (PC 10) | `C0 0B` (PC 11) |
| **Channel 5** | `C0 0C` (PC 12) | `C0 0D` (PC 13) | `C0 0E` (PC 14) |
| **Channel 6** | `C0 0F` (PC 15) | `C0 10` (PC 16) | `C0 11` (PC 17) |
| **Channel 7** | `C0 12` (PC 18) | `C0 13` (PC 19) | `C0 14` (PC 20) |

### Séquence réelle observée lors d'un changement de scène (Channel 1)
* **Sélection Scene 2** : `C0 01` puis `B0 4C 01`
* **Sélection Scene 3** : `C0 02` puis `B0 4C 02`
* **Sélection Scene 1** : `C0 00` puis `B0 4C 00`

---

## 2. Protocole SysEx NUX Mighty 20 MKII (`F0 43 58 70`)

L'ampli communique l'état complet de ses presets/scènes via des trames SysEx propriétaires de **137 octets** :

```text
F0 43 58 70 0B <Preset_ID> <Scene_ID> <Data (128 octets)> <Checksum> F7
```

| Octets | Valeur | Description |
| :--- | :--- | :--- |
| `0..2` | `F0 43 58` | En-tête SysEx Cherub / NUX |
| `3` | `70` | **Device ID confirmé** du NUX Mighty 20 MKII |
| `4` | `0B` | Commande : Dump d'état Preset / Pro Scene (`PRESET_DATA`) |
| `5` | `00` – `06` | Index du Channel / Preset (`0x00` = Channel 1 ... `0x06` = Channel 7) |
| `6` | `00` – `02` | Index de la Pro Scene (`0x00` = Scene 1, `0x01` = Scene 2, `0x02` = Scene 3) |
| `7..16` | `0x01..` / `0x41..` | Modèles et états des blocs (bit `0x40` = Bypass / Désactivé) |
| `17..106` | `0x00` – `0x7F` | Valeurs des potentiomètres et ordre de la chaîne des 8 blocs (`GATE`, `COMP`, `EFX`, `AMP`, `EQ`, `MOD`, `DLY`, `RVB`) |
| `107..122` | ASCII | Nom du patch sur 16 octets (ex. `4E 55 4C 4C` = `"NULL"`) |
| `135` | `0x00` – `0x7F` | Checksum (XOR sur les données utiles) |
| `136` | `F7` | Fin de message SysEx |

---

## 3. Table des Paramètres Internes (Index 0 à 127)

L'ordre ci-dessous correspond à la table séquentielle extraite du binaire officiel (index `0` à `127` / `0x00` à `0x7F`).

### Blocs d'effets (Activation / Sélection de modèle)

> Note : Sur le Mighty 20 MKII, les 8 blocs visibles dans l'éditeur sont `GATE`, `COMP`, `EFX`, `AMP`, `EQ`, `MOD`, `DLY`, `RVB` (pas de bloc `CAB` séparé).

| Index (Déc) | Index (Hex) | Paramètre | Plage UI | Valeur MIDI Brute | Description |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `0` | `0x00` | `NULL` | `0` | `0x00` | Réservé / Vide |
| `1` | `0x01` | `CMP` | `1-...` | `0x00 - 0x7F` | Bloc Compresseur (État / Modèle) |
| `2` | `0x02` | `EFX` | `1-...` | `0x00 - 0x7F` | Bloc Effet / Drive (État / Modèle) |
| `3` | `0x03` | `AMP` | `1-...` | `0x00 - 0x7F` | Bloc Amplificateur (État / Modèle) |
| `4` | `0x04` | `EQ` | `1-...` | `0x00 - 0x7F` | Bloc Égaliseur (État / Modèle) |
| `5` | `0x05` | `NR` | `1-...` | `0x00 - 0x7F` | Bloc Noise Gate (`GATE`) (État / Modèle) |
| `6` | `0x06` | `MOD` | `1-...` | `0x00 - 0x7F` | Bloc Modulation (État / Modèle) |
| `7` | `0x07` | `DLY` | `1-...` | `0x00 - 0x7F` | Bloc Delay (État / Modèle) |
| `8` | `0x08` | `RVB` | `1-...` | `0x00 - 0x7F` | Bloc Reverb (État / Modèle) |
| `9` | `0x09` | `CAB` | `1-...` | `0x00 - 0x7F` | Bloc Cabinet / IR (non présent sur Mighty 20 MKII) |
| `10` | `0x0A` | `NULL` | `NULL` | `0x00` | Réservé / Vide |

### Accordeur (Tuner)

| Index (Déc) | Index (Hex) | Paramètre | Plage UI | Valeur MIDI Brute | Description |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `11` | `0x0B` | `Tuner State` | `0-1` | `0x00` / `0x7F` | Activation / Désactivation de l'accordeur |
| `12` | `0x0C` | `Tuner Note` | `1-12` | `0x01 - 0x0C` | Note détectée (C à B) |
| `71` | `0x47` | `Tuner Number` | `1-6` | `0x01 - 0x06` | Numéro de corde |
| `72` | `0x48` | `Tuner Cent` | `0-100` | `0x00 - 0x7F` | Décalage en cents (`50` = accordé) |

### Potentiomètres par Bloc (`0-100` -> `0x00 - 0x7F`)

| Index (Déc) | Index (Hex) | Paramètre | Plage UI | Description |
| :--- | :--- | :--- | :--- | :--- |
| `13` – `16` | `0x0D` – `0x10` | `CMP Knob 1` à `4` | `0-100` | Réglages du Compresseur |
| `17` – `22` | `0x11` – `0x16` | `EFX Knob 1` à `6` | `0-100` | Réglages de la pédale EFX |
| `23` – `30` | `0x17` – `0x1E` | `AMP Knob 1` à `8` | `0-100` | Réglages de l'ampli (1: Gain, 2: Level, 3: Bass, 4: Middle, 5: Treble, 6: Bright) |
| `31` – `42` | `0x1F` – `0x2A` | `EQ Knob 1` à `12` | `0-100` | Bandes de l'égaliseur |
| `43` – `46` | `0x2B` – `0x2E` | `NR Knob 1` à `4` | `0-100` | Réglages du Noise Gate (Sens, Decay, etc.) |
| `47` – `52` | `0x2F` – `0x34` | `MOD Knob 1` à `6` | `0-100` | Réglages de la Modulation |
| `53` – `60` | `0x35` – `0x3C` | `DLY Knob 1` à `8` | `0-100` | Réglages du Delay |
| `61` – `64` | `0x3D` – `0x40` | `RVB Knob 1` à `4` | `0-100` | Réglages de la Reverb |
| `65` – `70` | `0x41` – `0x46` | `CAB Knob 1` à `6` | `0-100` | Réglages du Baffle / IR |

### Master, Pro Scene, Boîte à rythmes (Drum) & Looper

| Index (Déc) | Index (Hex) | Paramètre | Plage UI | Description |
| :--- | :--- | :--- | :--- | :--- |
| `73` | `0x49` | `MASTER` | `0-100` | Volume Master général |
| `74` – `75` | `0x4A` – `0x4B` | `NULL` | `NULL` | Réservé / Vide |
| `76` | `0x4C` | `PRO_SCENE` | `0-2` | **Confirmé** : Sélection Pro Scene (`0x00`=Scene 1, `0x01`=Scene 2, `0x02`=Scene 3) |
| `77` | `0x4D` | `DRUMENABLE` | `0-1` | Activation de la boîte à rythmes |
| `78` | `0x4E` | `DRUMTYPE` | `DYNAMIC` | Sélection du style / motif rythmique |
| `79` | `0x4F` | `DRUMLEVEL` | `0-100` | Volume de la boîte à rythmes |
| `80` | `0x50` | `LOOPLEVEL` | `0-100` | Volume du Looper |
| `81` | `0x51` | `LOOPSTATE` | `DYNAMIC` | État du Looper (Rec, Play, Dub, Stop, Undo, Clear) |
| `106` | `0x6A` | `DRUM BASS` | `0-100` | EQ Graves de la boîte à rythmes |
| `107` | `0x6B` | `DRUM MIDDLE` | `0-100` | EQ Médiums de la boîte à rythmes |
| `108` | `0x6C` | `DRUM TREBLE` | `0-100` | EQ Aigus de la boîte à rythmes |
| `109` | `0x6D` | `LOOPARNR` | `0-1` | Auto-Record du Looper |

### Audio USB, Micro, Aux & Speaker EQ

| Index (Déc) | Index (Hex) | Paramètre | Plage UI | Description |
| :--- | :--- | :--- | :--- | :--- |
| `82` | `0x52` | `AUXEQ GROUP` | `0-3` | Sélection du groupe EQ Auxiliaire (Group 1 à 4) |
| `83` | `0x53` | `PRESETRANGE` | `DYNAMIC` | Plage des presets actifs |
| `84` | `0x54` | `MICVOLUME` | `0-100` | Volume du microphone |
| `85` | `0x55` | `MICMUTE` | `0-1` | Mute du microphone |
| `86` | `0x56` | `RECORDING LV` | `0-100` | Niveau d'enregistrement USB |

---

## 4. Validation matérielle du protocole paramètre (tâche 2.7)

Date : 2026-12-22. Test effectué sur le NUX Mighty 20 MKII (\NUX NGA-20\) via RustyNUX.

**Conclusion : \CC numéro = index interne\, valeur brute 0-127.** Confirmé pour les familles testées. SysEx non nécessaire pour ces paramètres.

| Famille | Index (CC) | Résultat |
| :--- | :--- | :--- |
| Master | 73 | OK |
| Potentiomètres par bloc | 13, 23, 31, 53, 61 | OK, seul le potentiomètre visé bouge |
| Interrupteurs | 11, 77, 110 | OK |
| Valeurs globales | 79, 80, 111, 112 | OK |
| Pro Scene (via PC + CC) | 76 | OK |

- **Échelle** : linéaire entre 0-127 (brut) et 0-100 (UI).
- **Persistance** : une valeur CC est réinitialisée au changement de scène. Elle n'est pas enregistrée dans le preset.
- **Effets de bord** : aucun observé (master, channel et scène inchangés).
- **Non testé individuellement** : les autres index documentés (ex. knobs ou bandes EQ non listés ci-dessus). La règle est appliquée par famille.

Conséquence backend : \set_parameter(index, ui_value)\ envoie \CC index = ui_to_raw(valeur)\. Les blocs (1-9), index réservés, \DYNAMIC\ (78, 81, 83), index non documentés et Pro Scene (76, réservé à \change_channel_scene\) sont refusés.

---

## 5. Représentation des paramètres DYNAMIC (tâche 2.8)

Date : 2026-12-22. Paramètres concernés : `DRUMTYPE` (78), `LOOPSTATE` (81), `PRESETRANGE` (83). La table indique une plage `DYNAMIC` sans borne ni mapping valeur brute → valeur UI.

**Représentation retenue** (`src-tauri/src/nux_params.rs`) :
- `DynamicParam` (`drum_type`, `loop_state`, `preset_range`) : associe chaque paramètre à son index interne (78, 81, 83).
- `DynamicValue { param, raw }` : ne transporte que la valeur MIDI brute 7 bits (0-127). Sérialisation JSON côté frontend : `{"param":"preset_range","raw":5}`.
- Aucune conversion UI et aucun libellé d'état (Rec, Play, Stop, etc.) n'est associé à une valeur brute : le mapping n'est pas confirmé.

**Statut :**
- La plage `0-127` vient de la contrainte 7 bits du protocole, pas d'une plage documentée pour ces paramètres.
- Non exposés à l'interface (tâche 4.4 : uniquement après validation du mapping).
- Refusés par `set_parameter` (`ui_to_raw` et `validate_ui_value` renvoient une erreur).
- À valider sur matériel : valeurs brutes de `DRUMTYPE` (styles), de `LOOPSTATE` (Rec / Play / Dub / Stop / Undo / Clear) et format de `PRESETRANGE` (un octet ou deux bornes ?).