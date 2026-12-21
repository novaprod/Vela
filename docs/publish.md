# Pubblicare una versione di Vela

1. Aggiorna la versione in package.json, package-lock.json, src-tauri/Cargo.toml, src-tauri/Cargo.lock e src-tauri/tauri.conf.json.
2. Porta la versione verificata su main e invia il tag corrispondente (per esempio v1.9.1).
3. Il workflow Release prepara una bozza con Vela-Setup.exe e latest.json. Prova l’installer dalla bozza.
4. Pubblica la bozza come ultima release («Latest») quando vuoi distribuire la versione ai tester. Vela verifica la firma e cerca una versione più recente all’avvio.

[Link permanente per i tester](https://github.com/ProddNova/Vela/releases/latest/download/Vela-Setup.exe)
