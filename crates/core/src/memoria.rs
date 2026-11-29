use serde::{Deserialize, Serialize};

/// Memória do assistente. Na fase 3 passa a usar SQLite + sqlite-vec.
#[derive(Default, Serialize, Deserialize)]
pub struct Memoria {
    eventos: Vec<Evento>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Evento {
    pub pedido: String,
    pub ferramenta: String,
}

impl Memoria {
    pub fn registrar(&mut self, pedido: &str, ferramenta: &str) {
        self.eventos.push(Evento { pedido: pedido.into(), ferramenta: ferramenta.into() });
    }

    pub fn historico(&self) -> &[Evento] { &self.eventos }
}
