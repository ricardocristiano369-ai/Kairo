// Esconde a janela preta do terminal quando o app roda no Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // O Tauri abre uma janela com o WebView2 do Windows e carrega a pasta ui/.
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Kairo");
}
