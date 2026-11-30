# 07 · App público, abertura e neon

## 1. Sem token: qualquer pessoa usa
Antes, só quem tinha o `KAIRO_TOKEN` falava com o cérebro. Agora o Worker é público. O perigo de um app público com IA paga é alguém mandar milhares de mensagens e gastar seus créditos da Groq. Por isso entraram **freios**:

- **Rate Limiting da Cloudflare** (`[[ratelimits]]` no wrangler.toml):
  - `LIMITE_PESSOA`: 12 mensagens por minuto por pessoa (identificada pelo IP).
  - `LIMITE_TOTAL`: 300 mensagens por minuto somando todo mundo.
  - Passou do limite? O Worker responde **429** e o app mostra "Muitas mensagens seguidas, espere um minutinho".
- **Corte de tamanho:** cada mensagem vai no máximo com 6.000 caracteres, e só as últimas 20.
- **Limite de resposta:** `max_completion_tokens` (2.048 no rápido, 4.096 no forte).
- **Filtro:** o app não consegue mandar mensagens de "system" pra mudar a personalidade do Kairo.

Os limites são aproximados (cada cidade da Cloudflare conta separado), mas seguram abuso comum. Pra garantia total, configure também um **limite de gasto** no console da Groq.

## 2. A abertura
Quando o app abre:
1. O orbe nasce do zero com um clarão (`x-born`, escala 0 → 1 com mola).
2. O anel é "desenhado" (`x-draw`). O truque: `pathLength="100"` diz que o caminho mede 100, aí `stroke-dasharray: 100` + `stroke-dashoffset` de 100 até 0 faz a linha aparecer aos poucos.
3. Um flash de neon branco e rosa no anel (`x-flash`) e uma onda sai do orbe.
4. As letras de "Kairo" entram uma por uma, saindo do desfoque. Cada letra é um `<span>` com `--i` (0, 1, 2...) e o atraso é `calc(1.25s + var(--i) * 70ms)`.
5. Uma barrinha de carregamento rosa enche.
6. A abertura some com zoom e desfoque, e o app entra por trás: a barra de título aparece e os botões da lateral deslizam em sequência.

No app instalado, `backgroundColor: "#0f0f10"` evita o flash branco antes da página carregar.

## 3. Neon no anel
Neon é luz em camadas. Usamos dois `drop-shadow` no anel: um pequeno e forte (o "tubo") e um grande e fraco (o brilho no ar). A animação `x-neon` faz o brilho respirar a cada 3,2 s. Pensando, ele pisca rápido; ouvindo, fica aceso no máximo.

## 4. Transições entre telas
Cada tela agora sai com desfoque e entra na direção certa: indo pra uma aba de baixo, a tela nova sobe; indo pra cima, desce. O JS marca `is-up` ou `is-down` comparando o número da aba anterior com o da nova.

## 5. Microinterações
- Clique em botões solta uma onda rosa a partir do ponto clicado (`x-ripple`).
- Ícones da lateral dão um "pulinho" no hover.
- Cards, botão de enviar e chips ganham brilho rosa no hover.
- Quem prefere menos movimento (configuração do Windows) recebe tudo quase sem animação: `prefers-reduced-motion`.
