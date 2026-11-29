# Assistente virtual (Rust) — plano v0
Plataformas: Windows, Android, iPhone. Dev no GitHub Codespaces.
Stack: Tauri 2 (núcleo Rust + UI web: Leptos ou Svelte), Tokio, SQLite + sqlite-vec (memória), reqwest p/ LLMs (OpenAI/Anthropic/Gemini) e opção local (llama.cpp/candle).
Módulos: core-agente, memoria, integracoes (Gmail/Outlook IMAP+OAuth, Google Drive/Calendar, Telegram/WhatsApp Business, Notion), ferramentas (pdf: pdfium-render/lopdf; slides: gerar .pptx via OOXML; vídeo: ffmpeg + TTS piper + legendas whisper.cpp).
Builds: Android no Codespace; Windows e iOS via GitHub Actions (iOS exige runner macOS + conta Apple Developer).
Fases: 1) esqueleto Tauri + chat com LLM; 2) resumir PDF + ler e-mail; 3) memória/aprendizado; 4) slides; 5) vídeos; 6) builds mobile + loja.
