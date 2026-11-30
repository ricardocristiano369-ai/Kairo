# Kairo

Assistente virtual em Rust. O nome vem de kairós, o "momento certo" em grego.

Assistente que automatiza tarefas (criar vídeos, slides, resumir PDFs, ler e-mails), aprende com o usuário e se integra com outros apps.
Plataformas: Windows, Android e iPhone, via Tauri 2.

## Começar no Codespaces
1. Botão **Code → Codespaces → Create codespace on main**.
2. Aguarde o setup (instala Rust, Tauri CLI, Node, Java, alvos Android e ffmpeg).
3. Rode os testes: `cargo test --workspace`

## Estrutura
- `crates/core`: agente, ferramentas e memória
- `docs/plano.md`: arquitetura e fases
- `docs/aprendizado/`: por que cada parte do código funciona
- `worker/`: API na Cloudflare que conversa com a Groq
- `.devcontainer/`: configuração do Codespace

## Próximo passo (fase 1)
Criar o app Tauri dentro do workspace: `cargo create-tauri-app app` e ligar ao `kairo-core`.

> iPhone só compila em macOS: o build sai pelo GitHub Actions com runner macOS.
