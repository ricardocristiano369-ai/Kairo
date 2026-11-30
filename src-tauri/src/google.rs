//! Login com o Google (Gmail + Agenda) direto no computador do usuário.
//!
//! Fluxo "OAuth para apps instalados" com PKCE:
//! 1. Abrimos o navegador na página de login do Google.
//! 2. O Google devolve um "code" para um mini servidor em 127.0.0.1 que o próprio app abre.
//! 3. Trocamos o code por tokens. O token de acesso dura 1 hora; o "refresh token" renova ele.
//! Os tokens ficam só neste computador (pasta de dados do app). Nada passa pelo Worker.

use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::RngCore;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

// Vêm dos segredos do GitHub na hora de compilar (nunca ficam no código).
const CLIENT_ID: Option<&str> = option_env!("GOOGLE_CLIENT_ID");
const CLIENT_SECRET: Option<&str> = option_env!("GOOGLE_CLIENT_SECRET");

const ESCOPOS: &str = "https://www.googleapis.com/auth/gmail.readonly https://www.googleapis.com/auth/calendar.readonly";

#[derive(Serialize, Deserialize)]
struct Guardado {
    access_token: String,
    refresh_token: String,
    expira: u64,
    email: String,
}

#[derive(Deserialize)]
struct RespToken {
    access_token: String,
    expires_in: u64,
    refresh_token: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Perfil {
    email_address: String,
}

fn agora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn credenciais() -> Result<(&'static str, &'static str), String> {
    match (CLIENT_ID, CLIENT_SECRET) {
        (Some(id), Some(seg)) if !id.is_empty() && !seg.is_empty() => Ok((id, seg)),
        _ => Err("Login com Google ainda não configurado nesta versão do app.".into()),
    }
}

fn arquivo(app: &AppHandle) -> Result<PathBuf, String> {
    let pasta = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    Ok(pasta.join("google.json"))
}

fn ler(arq: &Path) -> Option<Guardado> {
    serde_json::from_str(&fs::read_to_string(arq).ok()?).ok()
}

fn salvar(arq: &Path, g: &Guardado) -> Result<(), String> {
    fs::write(arq, serde_json::to_string(g).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn aleatorio() -> String {
    let mut b = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut b);
    URL_SAFE_NO_PAD.encode(b)
}

fn conectar(arq: &Path, abrir: impl Fn(&str) -> Result<(), String>) -> Result<String, String> {
    let (id, segredo) = credenciais()?;

    // PKCE: um segredo de uso único que prova que quem pediu o login é quem recebe o code.
    let verificador = aleatorio();
    let desafio = URL_SAFE_NO_PAD.encode(Sha256::digest(verificador.as_bytes()));
    let estado = aleatorio();

    let servidor = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let porta = servidor.local_addr().map_err(|e| e.to_string())?.port();
    let retorno = format!("http://127.0.0.1:{porta}");

    let url = Url::parse_with_params(
        "https://accounts.google.com/o/oauth2/v2/auth",
        &[
            ("client_id", id),
            ("redirect_uri", retorno.as_str()),
            ("response_type", "code"),
            ("scope", ESCOPOS),
            ("code_challenge", desafio.as_str()),
            ("code_challenge_method", "S256"),
            ("state", estado.as_str()),
            ("access_type", "offline"),
            ("prompt", "consent"),
        ],
    )
    .map_err(|e| e.to_string())?;
    abrir(url.as_str())?;

    // Espera o Google voltar (até 3 minutos).
    servidor.set_nonblocking(true).map_err(|e| e.to_string())?;
    let limite = Instant::now() + Duration::from_secs(180);
    let code = loop {
        if Instant::now() > limite {
            return Err("O login demorou demais. Tente de novo.".into());
        }
        let (mut conexao, _) = match servidor.accept() {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(200));
                continue;
            }
            Err(e) => return Err(e.to_string()),
        };
        conexao.set_nonblocking(false).ok();
        let mut buf = [0u8; 4096];
        let n = conexao.read(&mut buf).unwrap_or(0);
        let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
        let caminho = pedido.split_whitespace().nth(1).unwrap_or("/").to_string();
        let lida = Url::parse(&format!("http://127.0.0.1{caminho}")).map_err(|e| e.to_string())?;
        let mut code = None;
        let mut erro = None;
        let mut estado_ok = false;
        for (k, v) in lida.query_pairs() {
            match k.as_ref() {
                "code" => code = Some(v.to_string()),
                "error" => erro = Some(v.to_string()),
                "state" => estado_ok = v == estado.as_str(),
                _ => {}
            }
        }
        if code.is_none() && erro.is_none() {
            let _ = conexao.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            continue; // ex.: o navegador pedindo /favicon.ico
        }
        let html = if code.is_some() && estado_ok {
            "Kairo conectado ao Google. Pode fechar esta aba."
        } else {
            "Login cancelado. Pode fechar esta aba."
        };
        let corpo = format!(
            "<!doctype html><meta charset=utf-8><body style=\"background:#0f0f10;color:#fff;font:16px Segoe UI,sans-serif;display:grid;place-items:center;height:100vh;margin:0\"><p><span style=\"color:#f26bb5\">✦</span> {html}</p>"
        );
        let _ = conexao.write_all(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                corpo.len()
            )
            .as_bytes(),
        );
        if let Some(e) = erro {
            return Err(format!("O Google recusou o login ({e})."));
        }
        if !estado_ok {
            return Err("Resposta de login inválida.".into());
        }
        break code.unwrap_or_default();
    };

    // Troca o code pelos tokens.
    let cliente = reqwest::blocking::Client::new();
    let resp: RespToken = cliente
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", code.as_str()),
            ("client_id", id),
            ("client_secret", segredo),
            ("redirect_uri", retorno.as_str()),
            ("grant_type", "authorization_code"),
            ("code_verifier", verificador.as_str()),
        ])
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("Falha ao pegar o token: {e}"))?
        .json()
        .map_err(|e| e.to_string())?;

    let perfil: Perfil = cliente
        .get("https://gmail.googleapis.com/gmail/v1/users/me/profile")
        .bearer_auth(&resp.access_token)
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;

    salvar(
        arq,
        &Guardado {
            access_token: resp.access_token,
            refresh_token: resp.refresh_token.ok_or("O Google não devolveu o refresh token.")?,
            expira: agora() + resp.expires_in,
            email: perfil.email_address.clone(),
        },
    )?;
    Ok(perfil.email_address)
}

fn token_valido(arq: &Path) -> Result<String, String> {
    let mut g = ler(arq).ok_or("Google não conectado.")?;
    if g.expira > agora() + 60 {
        return Ok(g.access_token);
    }
    // Venceu: usa o refresh token pra pegar um novo, sem pedir login de novo.
    let (id, segredo) = credenciais()?;
    let resp: RespToken = reqwest::blocking::Client::new()
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", id),
            ("client_secret", segredo),
            ("refresh_token", g.refresh_token.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("Não consegui renovar o acesso ao Google: {e}"))?
        .json()
        .map_err(|e| e.to_string())?;
    g.access_token = resp.access_token;
    g.expira = agora() + resp.expires_in;
    salvar(arq, &g)?;
    Ok(g.access_token)
}

#[tauri::command]
pub async fn google_conectar(app: AppHandle) -> Result<String, String> {
    let arq = arquivo(&app)?;
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        conectar(&arq, |url| {
            app2.opener()
                .open_url(url, None::<&str>)
                .map_err(|e| e.to_string())
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn google_token(app: AppHandle) -> Result<String, String> {
    let arq = arquivo(&app)?;
    tauri::async_runtime::spawn_blocking(move || token_valido(&arq))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn google_status(app: AppHandle) -> Option<String> {
    ler(&arquivo(&app).ok()?).map(|g| g.email)
}

#[tauri::command]
pub fn google_sair(app: AppHandle) -> Result<(), String> {
    let arq = arquivo(&app)?;
    if arq.exists() {
        fs::remove_file(arq).map_err(|e| e.to_string())?;
    }
    Ok(())
}
