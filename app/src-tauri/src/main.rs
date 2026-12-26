#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--pare-feu") { std::process::exit(notices::pare_feu::regler()) }
    if std::env::args().nth(1).as_deref() == Some("--mcp") { return notices::mcp::servir() }
    notices::lancer()
}
