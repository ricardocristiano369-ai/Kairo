//! Núcleo do Kairo, o assistente virtual.
//!
//! O agente recebe um pedido, escolhe uma ferramenta e guarda o que aprendeu na memória.

pub mod memoria;
pub mod ferramentas;

use ferramentas::{Ferramenta, Resultado};
use memoria::Memoria;

pub struct Agente {
    ferramentas: Vec<Box<dyn Ferramenta>>,
    pub memoria: Memoria,
}

impl Agente {
    pub fn novo() -> Self {
        Self { ferramentas: Vec::new(), memoria: Memoria::default() }
    }

    pub fn registrar(&mut self, f: Box<dyn Ferramenta>) {
        self.ferramentas.push(f);
    }

    /// Escolhe a primeira ferramenta que aceita o pedido.
    /// (Na fase 1 isso passa a ser decidido pelo LLM.)
    pub async fn executar(&mut self, pedido: &str) -> Resultado {
        for f in &self.ferramentas {
            if f.aceita(pedido) {
                let r = f.executar(pedido).await;
                self.memoria.registrar(pedido, f.nome());
                return r;
            }
        }
        Err(ferramentas::Erro::SemFerramenta(pedido.to_string()))
    }
}

impl Default for Agente {
    fn default() -> Self { Self::novo() }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[tokio::test]
    async fn eco_funciona() {
        let mut a = Agente::novo();
        a.registrar(Box::new(ferramentas::Eco));
        let r = a.executar("eco: olá").await.unwrap();
        assert_eq!(r, "olá");
        assert_eq!(a.memoria.historico().len(), 1);
    }
}
