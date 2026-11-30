# 05 · A interface conversa com a nuvem

## O que mudou
Antes, o chat do Kairo era teatro: ele procurava palavras como "pdf" ou "slide" e mostrava uma resposta pronta. Agora, se você salvar o token em Configurações, cada mensagem vai de verdade para o Worker (`kairo-api.kairogroq.workers.dev`), que pergunta à Groq e devolve a resposta.

Sem token, o app continua no **modo demonstração** (as respostas simuladas de antes).

## O caminho de uma mensagem
1. Você digita e aperta Enter.
2. `send()` guarda a mensagem no histórico da conversa (`conv.hist`).
3. `ia(conv)` faz um `fetch` para `/chat`, mandando o histórico e o cabeçalho `Authorization: Bearer <token>`.
4. O Worker confere o token, chama a Groq e repassa a resposta em pedaços.
5. A interface lê os pedaços e vai escrevendo na tela.
6. Quando termina, a resposta entra no histórico. Assim a IA "lembra" do que foi dito antes na mesma conversa.

## Lendo o streaming
A resposta chega como várias linhas assim:

```
data: {"choices":[{"delta":{"content":"Olá"}}]}
data: {"choices":[{"delta":{"content":", eu"}}]}
data: [DONE]
```

O código usa `r.body.getReader()` para ler os pedaços assim que chegam. Um detalhe importante: um pedaço da rede pode cortar uma linha no meio. Por isso guardamos o final incompleto em `resto` e só processamos linhas inteiras (`split("\n")` e `linhas.pop()`).

## Onde o token fica
Em `localStorage`, que é uma gavetinha do próprio aparelho. Ele não vai pro GitHub nem pro código. Se você apagar o campo e salvar vazio, o token sai e o app volta pro modo demonstração.

## Mudança no Worker
O modelo gpt-oss "pensa em voz alta" antes de responder (aquele monte de `reasoning` em inglês no teste). Agora o Worker pede:
- `include_reasoning: false`: não manda o rascunho, só a resposta.
- `reasoning_effort: "low"` no modo rápido (e `"medium"` no forte): pensa menos, responde mais rápido e gasta menos.

## Erros que o usuário vê
- Token errado: "Token inválido. Confira em Configurações."
- Sem internet ou Worker fora: "Sem conexão com o cérebro."
- Outro problema: o número do erro, pra gente investigar.
