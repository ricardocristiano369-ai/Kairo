# kairo-api (Cloudflare Worker + Groq)

1. Crie uma chave em https://console.groq.com/keys
2. No Codespace: `cd worker && npm install && npx wrangler login`
3. `npx wrangler secret put GROQ_API_KEY` (cole a chave da Groq)
4. `npx wrangler secret put KAIRO_TOKEN` (invente uma senha longa)
5. `npm run deploy` → a Cloudflare mostra o endereço, tipo `https://kairo-api.SEU-USUARIO.workers.dev`

Teste: `curl https://kairo-api.SEU-USUARIO.workers.dev/saude`
