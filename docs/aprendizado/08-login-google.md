# 08 · Login com Google (Gmail + Agenda)

## A ideia
O Kairo precisa da sua permissão pra ler e-mails e agenda. O jeito certo é o **OAuth**: você faz login no site do próprio Google, escolhe "Permitir", e o Google entrega ao app uma chave temporária. O Kairo nunca vê sua senha.

## O fluxo para apps instalados (src-tauri/src/google.rs)
1. O app cria um segredo aleatório de uso único (**PKCE**) e abre o navegador no login do Google.
2. Ao mesmo tempo, abre um mini servidor só no seu computador (`127.0.0.1`, porta aleatória).
3. Você autoriza; o Google redireciona o navegador para esse mini servidor com um `code`.
4. O app troca o `code` (mais o segredo do PKCE) por dois tokens:
   - **access token**: vale 1 hora e é o que abre o Gmail e a Agenda.
   - **refresh token**: serve pra pegar um access token novo sem pedir login de novo.
5. Os tokens ficam num arquivo na pasta de dados do app, só neste computador. Nada passa pelo Worker.

O `state` aleatório confere que a resposta veio do login que *nós* começamos (proteção contra ataque).

## Por que em Rust e não no JavaScript
O mini servidor e a troca de tokens precisam de rede "de verdade", que a página não tem. O JavaScript só chama `invoke("google_conectar")`, `invoke("google_token")` etc. É a ponte entre a interface e o Rust.

`spawn_blocking` roda a espera do login numa linha separada, pra janela não congelar.

## Os segredos do Google
O Client ID e o Client Secret de app de computador não são realmente secretos (o próprio Google diz isso), mas mesmo assim não ficam no código: vêm dos **Secrets do GitHub** na hora de compilar, via `option_env!("GOOGLE_CLIENT_ID")`. Sem eles, o app compila igual e só avisa que o login não está configurado.

## Como o chat usa os dados
Quando você fala de e-mail ou agenda e o Google está conectado:
1. A interface busca os 8 e-mails mais recentes da caixa de entrada (últimos 7 dias) ou os eventos dos próximos 7 dias, direto das APIs do Google.
2. Mostra um card com os dados reais.
3. Manda esses dados junto com o seu pedido pra IA, que resume e prioriza.

Tudo que vem de fora passa por `esc()` antes de ir pra tela, pra um assunto de e-mail malicioso não virar código na página.

## Modo de teste do Google
Enquanto o app está em "Teste" no Google Cloud:
- Só os e-mails cadastrados como testadores (até 100) conseguem entrar.
- O login vence a cada 7 dias e precisa ser refeito.
Pra liberar pra todo mundo, o Google exige verificação do app, e ler o Gmail é um escopo "restrito", que pede uma avaliação de segurança. Isso fica pra quando o Kairo for lançado.
