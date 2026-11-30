# Assistente virtual (Rust) — plano v0
Plataformas: Windows, Android, iPhone. Dev no GitHub Codespaces.
Stack: Tauri 2 (núcleo Rust + UI web: Leptos ou Svelte), Tokio, SQLite + sqlite-vec (memória), reqwest p/ LLMs (OpenAI/Anthropic/Gemini) e opção local (llama.cpp/candle).
Módulos: core-agente, memoria, integracoes (Gmail/Outlook IMAP+OAuth, Google Drive/Calendar, Telegram/WhatsApp Business, Notion), ferramentas (pdf: pdfium-render/lopdf; slides: gerar .pptx via OOXML; vídeo: ffmpeg + TTS piper + legendas whisper.cpp).
Builds: Android no Codespace; Windows e iOS via GitHub Actions (iOS exige runner macOS + conta Apple Developer).
Fases: 1) esqueleto Tauri + chat com LLM; 2) resumir PDF + ler e-mail; 3) memória/aprendizado; 4) slides; 5) vídeos; 6) builds mobile + loja.

## Melhorias propostas (2026-11-29, aguardando escolha do Ricardo)
Design: histórico de conversas na sidebar, paleta de comandos Ctrl+K, cartões de resultado com ações, estados vazios animados, orbe reagindo (pensando/ouvindo/falando), tema claro opcional, atalho global Alt+Espaço.
Integrações (ordem): Gmail+Google Agenda, Google Drive/OneDrive, Notion, Telegram, YouTube/TikTok.
Cloudflare: Worker como backend (guarda chaves de IA e faz OAuth das integrações), Workers AI (modelos baratos), R2 (PDFs, slides, vídeos), D1 + Vectorize (memória sincronizada entre aparelhos), Pages (hospedar a demo).
