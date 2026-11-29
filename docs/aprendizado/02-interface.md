# 02 · A interface do Kairo (ui/index.html)

## Por que HTML se o app é em Rust?
O Tauri usa o "navegador" que já vem no sistema (WebView2 no Windows, WebView no Android e WKWebView no iPhone) para desenhar a tela. A lógica pesada fica em Rust; a aparência é HTML, CSS e JavaScript. Por isso o mesmo arquivo serve nas três plataformas.

## Como as animações funcionam
- **CSS transitions:** quando uma propriedade muda (por exemplo `opacity` ou `transform`), o navegador anima a mudança sozinho. Animar `transform` e `opacity` é rápido porque a placa de vídeo faz o trabalho, sem redesenhar a página.
- **@keyframes:** descrevem animações em loop, como o orbe pulsando e as manchas de aurora se movendo.
- **cubic-bezier:** a curva de tempo que dá o efeito "mola" (passa um pouco do ponto e volta).
- **prefers-reduced-motion:** se a pessoa pediu menos movimento no sistema, as animações desligam. Acessibilidade de graça.

## Como as telas trocam
Todas as telas já existem no HTML. Trocar de aba só muda uma classe CSS (`active`): a tela nova aparece com fade/slide e as outras ficam escondidas. Sem recarregar nada, por isso parece app.

## O chat "fingido"
O JavaScript procura palavras-chave (pdf, e-mail, slide, vídeo) e devolve um cartão pronto. Na fase 1, essa função vira uma chamada para o Rust (`invoke("executar", { pedido })`), que chama o `Agente` do kairo-core de verdade.

## Fila de mensagens
Os pedidos entram numa fila e são respondidos um por vez. É a mesma ideia de `async` no Rust: esperar sem travar.
