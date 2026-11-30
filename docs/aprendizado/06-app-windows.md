# 06 · O app de Windows (src-tauri/)

## O que é o Tauri
O Tauri pega uma interface feita em HTML (nossa pasta `ui/`) e coloca dentro de uma janela de verdade do Windows. Por trás, quem desenha a tela é o WebView2, o mesmo motor do Edge, que já vem no Windows 10 e 11. Por isso o instalador fica pequeno (poucos MB), bem menor que um app Electron.

## Os arquivos
- `src-tauri/Cargo.toml`: diz que o app é um programa Rust que usa o Tauri 2.
- `src-tauri/src/main.rs`: o ponto de partida. Abre a janela e carrega a `ui/`. A linha `windows_subsystem = "windows"` esconde aquela janela preta de terminal.
- `src-tauri/build.rs`: prepara o ícone e as configurações antes de compilar.
- `src-tauri/tauri.conf.json`: nome, versão, tamanho da janela, ícones e tipo de instalador.
- `src-tauri/capabilities/default.json`: a lista do que a interface PODE pedir pra janela (minimizar, maximizar, fechar, arrastar). O Tauri bloqueia tudo que não estiver aqui. É segurança por padrão.
- `src-tauri/app-icon.png`: o ícone do Kairo (o orbe com anel). O comando `tauri icon` gera todos os tamanhos a partir dele.

## Janela sem moldura
Em `tauri.conf.json`, `"decorations": false` tira a barra de título padrão do Windows, porque o Kairo desenha a dele (estilo Windows 11). Pra ela funcionar:
- `withGlobalTauri: true` deixa a interface acessar `window.__TAURI__`.
- Os botões chamam `minimize()`, `toggleMaximize()` e `close()` da janela real.
- `data-tauri-drag-region` na barra deixa você arrastar a janela por ela.

No navegador (sem Tauri), `__TAURI__` não existe e os botões continuam com a animação de demonstração.

## Por que compilar no GitHub
O Codespace é Linux, e o instalador de Windows se compila melhor em Windows. O arquivo `.github/workflows/windows.yml` pede ao GitHub um computador Windows, instala Rust, Node e o Tauri, gera os ícones, roda `tauri build` e guarda o resultado como "artifact" chamado **Kairo-Windows**.

Ele roda sozinho sempre que algo muda em `ui/` ou `src-tauri/`, ou quando você clica em "Run workflow" na aba Actions.

## Os dois instaladores
- `.exe` (NSIS): o mais comum, clicar e instalar.
- `.msi`: formato de empresas, faz a mesma coisa.

## Aviso do Windows
Como o app ainda não tem assinatura digital (custa caro), o Windows SmartScreen mostra "O Windows protegeu o computador". Clique em "Mais informações" e depois "Executar assim mesmo". É normal para apps novos.
