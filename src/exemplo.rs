//! Manifesto de demonstração embutido (dados fictícios, data fixa).

use crate::nucleo::{analisar, ler_manifesto, Manifesto, Relatorio};

pub const MANIFESTO_DEMO: &str = include_str!("../exemplo/dependencias.json");
pub const DATA_REFERENCIA: &str = "2026-12-16";

pub fn manifesto_demo() -> Manifesto {
    ler_manifesto(MANIFESTO_DEMO).expect("manifesto de exemplo válido")
}

pub fn relatorio_demo() -> (Manifesto, Relatorio) {
    let m = manifesto_demo();
    let r = analisar(&m);
    (m, r)
}
