#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  if let Err(error) = tauri::Builder::default()
    .manage(std::sync::Mutex::new(crate::amp_state::AmpState::default()))
    .invoke_handler(tauri::generate_handler![
      crate::commands::get_amp_state,
      crate::commands::change_channel_scene,
      crate::commands::change_control_parameter,
      crate::commands::set_parameter,
      crate::commands::set_master_volume,
      crate::commands::get_available_ports,
      crate::commands::get_selected_output_port,
      crate::commands::set_selected_output_port,
      crate::commands::get_nux_connection_status,
      crate::commands::get_midi_channel,
      crate::commands::set_midi_channel,
      crate::commands::get_parameter_protocol_status,
      // Contrôles avancés (tâche 4.4)
      crate::commands::set_drum_enabled,
      crate::commands::set_drum_level,
      crate::commands::set_drum_eq,
      crate::commands::set_looper_level,
      crate::commands::set_looper_auto_record,
      crate::commands::set_mic_volume,
      crate::commands::set_mic_mute,
      crate::commands::set_recording_level,
      crate::commands::set_playback_level,
      crate::commands::set_audio_mode,
      crate::commands::set_dry_wet,
      crate::commands::set_aux_mute,
      crate::commands::set_aux_phase,
      crate::commands::set_aux_eq_group,
      crate::commands::set_aux_eq_band,
      crate::commands::set_global_nr_enabled,
      crate::commands::set_global_nr_sens,
      crate::commands::set_global_nr_decay,
      crate::commands::set_spk_eq_group,
      crate::commands::set_spk_eq_band
    ])
    .setup(|app| {
      // Tâche 5.3 : journalisation active dans tous les builds (debug ET release) pour la
      // validation matérielle. Le niveau global reste Info (limité du bruit Tauri interne),
      // les cibles « midi » et « midi_command » montent en Debug pour la trace détaillée
      // (ouverture/fermeture de port, scans de connexion, conversions UI → brute).
      // Fichier de log (Windows) : %LOCALAPPDATA%\com.tauri.dev\logs\rustynux.log
      app.handle().plugin(
        tauri_plugin_log::Builder::default()
          .level(log::LevelFilter::Info)
          .level_for("midi", log::LevelFilter::Debug)
          .level_for("midi_command", log::LevelFilter::Debug)
          .build(),
      )?;
      Ok(())
    })
    .run(tauri::generate_context!())
  {
    eprintln!("error while running tauri application: {error}");
  }
}

pub mod amp_state;
pub mod commands;
pub mod midi;
pub mod nux_params;
pub mod protocol;
