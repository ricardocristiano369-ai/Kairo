// Kairo API: o "cérebro na nuvem". Roda num Cloudflare Worker e conversa com a Groq.
// A chave da Groq fica guardada como segredo na Cloudflare, nunca dentro do app.

export interface Env {
  GROQ_API_KEY: string;
  LIMITE_PESSOA: RateLimit; // 12 mensagens por minuto por pessoa
  LIMITE_TOTAL: RateLimit; // freio geral do app inteiro
  MODELO_RAPIDO: string;
  MODELO_FORTE: string;
}

type Mensagem = { role: "system" | "user" | "assistant"; content: string };

const SISTEMA: Mensagem = {
  role: "system",
  content:
    "Você é o Kairo, um assistente pessoal. Responda em português do Brasil, " +
    "de forma clara e direta. Ajude a resumir PDFs, ler e-mails, criar slides e roteiros de vídeo.",
};

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "authorization, content-type",
  "Access-Control-Allow-Methods": "POST, OPTIONS",
};

export default {
  async fetch(req: Request, env: Env): Promise<Response> {
    if (req.method === "OPTIONS") return new Response(null, { headers: CORS });

    const url = new URL(req.url);
    if (url.pathname === "/saude") return json({ ok: true });
    if (url.pathname !== "/chat" || req.method !== "POST") return json({ erro: "rota não encontrada" }, 404);

    // App público: qualquer pessoa usa, mas com freio pra ninguém gastar demais.
    const pessoa = req.headers.get("cf-connecting-ip") || "anonimo";
    const [porPessoa, geral] = await Promise.all([
      env.LIMITE_PESSOA.limit({ key: pessoa }),
      env.LIMITE_TOTAL.limit({ key: "kairo" }),
    ]);
    if (!porPessoa.success || !geral.success) {
      return json({ erro: "muitas mensagens, espere um minuto" }, 429);
    }

    const corpo = (await req.json().catch(() => null)) as
      | { mensagens?: Mensagem[]; forte?: boolean }
      | null;
    if (!corpo?.mensagens?.length) return json({ erro: "envie { mensagens: [...] }" }, 400);

    // Só aceita mensagens normais e corta textos gigantes (proteção de custo).
    const mensagens = corpo.mensagens
      .filter((m) => (m.role === "user" || m.role === "assistant") && typeof m.content === "string")
      .slice(-20)
      .map((m) => ({ role: m.role, content: m.content.slice(0, 6000) }));
    if (!mensagens.length) return json({ erro: "mensagens inválidas" }, 400);

    const resposta = await fetch("https://api.groq.com/openai/v1/chat/completions", {
      method: "POST",
      headers: {
        authorization: `Bearer ${env.GROQ_API_KEY}`,
        "content-type": "application/json",
      },
      body: JSON.stringify({
        model: corpo.forte ? env.MODELO_FORTE : env.MODELO_RAPIDO,
        messages: [SISTEMA, ...mensagens],
        max_completion_tokens: corpo.forte ? 4096 : 2048,
        stream: true,
        // gpt-oss pensa antes de responder. Escondemos esse "rascunho" e pedimos
        // pouco esforço no modo rápido: resposta mais curta, rápida e barata.
        include_reasoning: false,
        reasoning_effort: corpo.forte ? "medium" : "low",
      }),
    });

    if (!resposta.ok || !resposta.body) {
      return json({ erro: "falha na Groq", status: resposta.status }, 502);
    }

    // Repassa o streaming (palavra por palavra) direto pro app.
    return new Response(resposta.body, {
      headers: { ...CORS, "content-type": "text/event-stream", "cache-control": "no-cache" },
    });
  },
};

function json(dados: unknown, status = 200): Response {
  return new Response(JSON.stringify(dados), {
    status,
    headers: { ...CORS, "content-type": "application/json" },
  });
}
