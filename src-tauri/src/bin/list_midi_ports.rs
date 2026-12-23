use anyhow::Result;

fn main() -> Result<()> {
    let ports = app_lib::midi::list_available_ports()?;

    println!("Ports MIDI d'entrée ({}):", ports.inputs.len());
    for (index, name) in ports.inputs.iter().enumerate() {
        println!("  [{index}] {name}");
    }

    println!("Ports MIDI de sortie ({}):", ports.outputs.len());
    for (index, name) in ports.outputs.iter().enumerate() {
        println!("  [{index}] {name}");
    }

    let nux_detected = ports
        .inputs
        .iter()
        .chain(ports.outputs.iter())
        .any(|name| name.to_lowercase().contains("nux"));
    println!("NUX détecté: {}", if nux_detected { "oui" } else { "non" });

    Ok(())
}
