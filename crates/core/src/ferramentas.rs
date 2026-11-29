use async_trait::async_trait;

#[derive(Debug, thiserror::Error)]
pub enum Erro {
    #[error("nenhuma ferramenta sabe lidar com: {0}")]
    SemFerramenta(String),
    #[error("falha na ferramenta: {0}")]
    Falha(String),
}

pub type Resultado = Result<String, Erro>;

/// Toda habilidade do assistente (PDF, e-mail, slides, vídeo...) implementa isto.
#[async_trait]
pub trait Ferramenta: Send + Sync {
    fn nome(&self) -> &'static str;
    fn aceita(&self, pedido: &str) -> bool;
    async fn executar(&self, pedido: &str) -> Resultado;
}

/// Ferramenta de exemplo.
pub struct Eco;

#[async_trait]
impl Ferramenta for Eco {
    fn nome(&self) -> &'static str { "eco" }
    fn aceita(&self, pedido: &str) -> bool { pedido.starts_with("eco:") }
    async fn executar(&self, pedido: &str) -> Resultado {
        Ok(pedido.trim_start_matches("eco:").trim().to_string())
    }
}

// Próximas: ResumirPdf, LerEmails, CriarSlides, CriarVideo
