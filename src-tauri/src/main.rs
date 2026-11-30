// Esconde a janela preta do terminal quando o app roda no Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod google;

fn main() {
    // O Tauri abre uma janela com o WebView2 do Windows e carrega a pasta ui/.
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Funções em Rust que a interface pode chamar com invoke("nome")
        .invoke_handler(tauri::generate_handler![
            google::google_conectar,
            google::google_token,
            google::google_status,
            google::google_sair
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Kairo");
}
