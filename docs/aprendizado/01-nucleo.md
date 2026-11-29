# 01 · O núcleo do Kairo (crates/core)

## A ideia
O Kairo recebe um pedido em texto, escolhe uma ferramenta que sabe resolvê-lo e anota o que aconteceu na memória.

## Workspace do Cargo (Cargo.toml na raiz)
Um *workspace* junta vários pacotes (crates) num só projeto. Hoje temos só `crates/core`; depois entra o app Tauri. Todos compartilham a mesma pasta `target/`, então compilam mais rápido.

## A trait `Ferramenta` (ferramentas.rs)
Uma *trait* é um contrato: "quem quiser ser uma ferramenta precisa ter `nome`, `aceita` e `executar`".
Isso funciona porque o agente não precisa saber o que é um PDF ou um e-mail: ele só conversa com o contrato. Para adicionar uma habilidade nova, você cria um tipo e implementa a trait. Nada mais muda.

- `Send + Sync`: garante que a ferramenta pode ser usada com segurança por várias threads. O compilador do Rust verifica isso pra você, por isso bugs de concorrência quase não existem em Rust.
- `#[async_trait]`: deixa `executar` ser `async`, ou seja, ela pode esperar (rede, disco) sem travar o app.

## `Box<dyn Ferramenta>` (lib.rs)
Cada ferramenta tem um tamanho diferente na memória. O `Box` guarda ela no *heap* e o `dyn` diz "qualquer tipo que cumpra o contrato". Assim cabem ferramentas diferentes no mesmo `Vec`.

## `Result` e o erro `Erro`
Em Rust não existe exceção escondida: toda função que pode falhar devolve `Result<Sucesso, Erro>`. Quem chama é obrigado a tratar os dois casos. O `thiserror` gera as mensagens de erro automaticamente a partir do `#[error("...")]`.

## Ownership em `executar(&mut self, pedido: &str)`
- `&mut self`: o agente é emprestado com permissão de escrita, porque ele vai mexer na memória.
- `&str`: o pedido é só emprestado para leitura; ninguém copia o texto à toa.
O compilador garante que ninguém mais está mexendo no agente enquanto ele escreve. Isso é o *borrow checker*.

## O teste
`#[tokio::test]` roda um teste assíncrono. Ele registra a ferramenta `Eco`, manda "eco: olá" e confere que voltou "olá" e que a memória guardou 1 evento. Rode com `cargo test --workspace`.
