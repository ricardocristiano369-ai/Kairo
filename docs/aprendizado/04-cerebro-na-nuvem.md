# 04 · O cérebro na nuvem (worker/)

## Por que um Worker no meio?
Se a chave da Groq ficasse dentro do .exe, qualquer pessoa poderia abrir o arquivo e roubá-la. O Worker roda na Cloudflare: o app fala com o Worker, e só o Worker conhece a chave. O app só tem o `KAIRO_TOKEN`, que você pode trocar quando quiser.

## O que é um Worker
Uma função que a Cloudflare executa perto do usuário (tem servidor em São Paulo), sem você manter servidor nenhum. Ela recebe um `Request` e devolve um `Response`.

## Segredos x variáveis
- `[vars]` no wrangler.toml: coisas públicas, como o nome do modelo.
- `wrangler secret put`: coisas secretas, criptografadas na Cloudflare, que nunca vão pro GitHub.

## Os dois modelos
- `openai/gpt-oss-20b`: rápido e barato, pro dia a dia.
- `openai/gpt-oss-120b`: mais inteligente, pra resumos longos e slides. O app escolhe mandando `forte: true`.

## Streaming
Com `stream: true`, a Groq manda a resposta em pedaços (Server-Sent Events). O Worker não espera o fim: repassa o `body` direto. Por isso o texto aparece palavra por palavra no Kairo.

## CORS
Os cabeçalhos `Access-Control-Allow-*` dizem ao navegador que a interface pode chamar esse endereço. Sem eles, o WebView bloqueia a chamada.

## Proteções
- Sem o token certo: 401.
- Só as últimas 20 mensagens vão pra IA, pra não gastar demais.
- Erro da Groq vira 502 com mensagem clara, em vez de travar o app.
