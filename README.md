# RustyNUX — NUX Mighty 20 MKII Control

Tauri application (Rust + HTML/JS frontend) for controlling the **NUX Mighty 20 MKII** amplifier via USB MIDI (device port `NUX NGA-20`): presets/channels × Pro Scenes, internal parameter control (by index), drum machine, looper, USB/AUX audio, auxiliary EQ, global noise gate, and speaker EQ. Protocol fully validated on hardware (`CC number = internal index`), robust MIDI connection with caching, stable error tags, complete logging for hardware validation.

### ⚙️ Stack
- **Backend**: Rust (Tauri 2.x, `midir` for MIDI communication)
- **Frontend**: HTML/JS/CSS (dark theme, responsive, sections for Presets/Master/9 blocks/Advanced Controls/Diagnostics)
- **Protocol Source of Truth**: [`MIDI_TABLE_NUX_MIGHTY_20_MKII.md`](MIDI_TABLE_NUX_MIGHTY_20_MKII.md)

### 🚀 Quick Start

```bash
cd src-tauri
cargo check --all-targets          # Verify compilation
cargo clippy --all-targets -- -D warnings
cargo test                         # Run unit tests
cargo tauri dev                   # Launch application
```

Diagnostic binary (standalone):

```bash
cd src-tauri
cargo run --bin list_midi_ports   # Lists MIDI ports and detects NUX presence
```

---

## 🔌 Features

- **Presets & Pro Scenes**: 7 channels × 3 scenes = 21 addressable slots via Program Change (PC 0–20) + CC #76 for Pro Scene selection
- **128 Internal Parameters**: Complete indexed parameter table extracted from NUX Mighty Editor v2.4.3.12 and validated on hardware
- **MIDI Protocol**: `CC number = internal index` confirmed for tested families: master (CC 73), per-block knobs (13, 23, 31, 53, 61), toggles (11, 77, 110), global values (79, 80, 111, 112). Linear scaling 0–127 (raw) ↔ 0–100 (UI)
- **Advanced Controls**: Drum machine (enable, level, 3-band EQ), Looper (level, auto-record), USB/Mic/Aux audio (volume, mute, mode, dry/wet, phase), Global Noise Gate (enable, sensitivity, decay), 12-band Auxiliary EQ + group, 12-band Speaker EQ + group
- **MIDI Management**: Auto-detection of `NUX NGA-20` port, manual selection, output connection caching, configurable MIDI channel (1–16)
- **Diagnostics & Resilience**: Real-time connection status (`NuxConnectionStatus`), periodic rescan (5s), stable error tags (`NUX_NO_PORT`, `NUX_MIDI_INIT`, `NUX_SEND_FAILED`) for actionable UI alerts
- **Complete Logging** (debug + release): Full MIDI message tracing (port, channel, type, logical parameter, hex bytes), port open/close, connection scans. Windows log file: `%LOCALAPPDATA%\com.tauri.dev\logs\rustynux.log`
- **Zero panicies**: Proper error handling with `anyhow`, no `.unwrap()` or `.expect()` in production code

---

## 📋 Tauri API Reference

Commands invoked via `window.__TAURI__.core.invoke('<name>', { ... })` (JavaScript camelCase arguments).

### Preset & Scene Controls

| Command | Arguments | Returns | MIDI Message |
|---------|-----------|---------|--------------|
| `change_channel_scene` | `channel` (1–7), `scene` (1–3) | `AmpState` | Program Change `(channel-1)*3 + (scene-1)` + `CC 76 = scene-1` |
| `set_master_volume` | `value` (raw 0–127) | `AmpState` | `CC 73 = value` |
| `get_amp_state` | — | `AmpState` | — (local state) |

### Parameter Controls

| Command | Arguments | Returns | MIDI Message |
|---------|-----------|---------|--------------|
| `set_parameter` | `index` (0–127), `uiValue` | raw value sent (0–127) | `CC index = value` (validates index, UI range) |
| `change_control_parameter` | `control` (0–127), `value` (0–127) | — | `CC control = value` (raw override, debug only) |

### MIDI & Connection

| Command | Arguments | Returns |
|---------|-----------|---------|
| `get_available_ports` | — | `{ inputs: [...], outputs: [...] }` |
| `get_selected_output_port` | — | `string \| null` |
| `set_selected_output_port` | `portName` or `null` | selected port or `null` |
| `get_midi_channel` | — | channel (1–16) |
| `set_midi_channel` | `channel` (1–16) | new channel |
| `get_nux_connection_status` | — | `NuxConnectionStatus` |
| `get_parameter_protocol_status` | — | protocol validation status |

### Advanced Controls (Task 4.4)

| Command | Arguments | Parameters |
|---------|-----------|------------|
| `set_drum_enabled` | `enabled` (0/1) | Index 77 |
| `set_drum_level` | `level` (0–100) | Index 79 |
| `set_drum_eq` | `bass`, `middle`, `treble` (0–100) | Indices 106–108 |
| `set_looper_level` | `level` (0–100) | Index 80 |
| `set_looper_auto_record` | `autoRecord` (0/1) | Index 109 |
| `set_mic_volume` | `volume` (0–100) | Index 84 |
| `set_mic_mute` | `mute` (0/1) | Index 85 |
| `set_recording_level` | `level` (0–100) | Index 86 |
| `set_playback_level` | `level` (0–100) | Index 87 |
| `set_audio_mode` | `mode` (0–2) | Index 88 |
| `set_dry_wet` | `dryWet` (0–100) | Index 89 |
| `set_aux_mute` | `mute` (0/1) | Index 90 |
| `set_aux_phase` | `phase` (0/1) | Index 91 |
| `set_aux_eq_group` | `group` (0–3) | Index 82 |
| `set_aux_eq_band` | `index` (92–103), `value` (0–100) | Indices 92–103 |
| `set_global_nr_enabled` | `enabled` (0/1) | Index 110 |
| `set_global_nr_sens` | `sens` (0–100) | Index 111 |
| `set_global_nr_decay` | `decay` (0–100) | Index 112 |
| `set_spk_eq_group` | `group` (0–3) | Index 113 |
| `set_spk_eq_band` | `index` (114–125), `value` (0–100) | Indices 114–125 |

---

## 📖 Protocol: What's Actually Supported

**Confirmed on hardware** (tests 2026-12-22/23, see `MIDI_TABLE_NUX_MIGHTY_20_MKII.md` section 4):
- Presets: PC `0–20` (7 channels × 3 scenes) + `CC #76` for Pro Scene
- `CC number = internal index` for tested families: master (73), knobs per block (13, 23, 31, 53, 61), toggles (11, 77, 110), globals (79, 80, 111, 112)
- Linear scaling 0–127 (raw) ↔ 0–100 (UI) — no side effects observed
- SysEx **not required** for parameter writes; observed SysEx (`F0 43 58 70`) is for state dump only

### 📌 Key Limitations

- CC values are **not persistent**: reset on preset change (not saved in presets)
- Other documented indices not individually tested — family-based rules apply; check `get_parameter_protocol_status()` for details
- `DYNAMIC` parameters (78, 81, 83) **not exposed** to UI: their raw representation only (`DynamicParam`/`DynamicValue`)
- No hardware state reading: `get_amp_state()` returns locally-known state (values sent by the app)
- Small-range selectors (82, 88, 113) and detected tuner values (12, 71, 72) not fully exposed in UI

---

## 🐞 Error Handling

- **Rust side**: `anyhow` errors with **stable prefixed tags** — `NUX_NO_PORT` (amp missing/disconnected), `NUX_MIDI_INIT` (MIDI client unavailable), `NUX_SEND_FAILED` (send failure, USB unplugged)
- **UI side**: Red alert banner (advice text + "Retry" button), port status ✓/✗, 5-second connection rescan via `get_nux_connection_status()`; any tagged error triggers immediate alert
- Range errors (index, channel, value) returned cleanly as `String`

---

## 📁 Files

```
├── README.md                          # This file
├── MIDI_TABLE_NUX_MIGHTY_20_MKII.md   # MIDI parameter table (source of truth)
├── NUX_Mighty20MKII_UserManual_English.pdf
└── src-tauri/
    ├── Cargo.toml, Cargo.lock
    └── src/
        ├── main.rs
        ├── lib.rs
        ├── commands.rs
        ├── midi.rs
        ├── nux_params.rs
        ├── amp_state.rs
        ├── protocol.rs
        └── bin/list_midi_ports.rs
```

---

## 📃 License

MIT — See LICENSE file.

---

## 🔗 Links

- [NUX Official Site](https://nux.us)
- [NUX Mighty 20 MKII User Manual (English PDF)](NUX_Mighty20MKII_UserManual_English.pdf)