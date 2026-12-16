//! CLI do ARA 743 · Análise de Licenças:
//! demo, analisar, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara743::exemplo::{relatorio_demo, DATA_REFERENCIA, MANIFESTO_DEMO};
use ara743::grafico::grafico_svg;
use ara743::nucleo::{analisar, ler_manifesto, relatorio_json, relatorio_texto};
use ara743::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 743 · Análise de Licenças — o cartório das suas dependências
Classifica licenças (permissiva/copyleft fraco/forte/desconhecida),
monta o grafo de dependências e aponta conflitos antes do registro.
100% local, só stdlib do Rust, nenhuma crate externa.

Uso:
  ara743 demo                          analisa o manifesto de demonstração
  ara743 analisar <dependencias.json>  analisa um manifesto local
  ara743 analisar <arquivo> --json     relatório em JSON
  ara743 grafico [caminho]             gera o SVG do livro de tombo
  ara743 serve [porta]                 cartório web em http://127.0.0.1:7430/
  ara743 --version                     versão
  ara743 --help                        esta ajuda

Formato do manifesto (JSON):
  {\"projeto\":\"meu-app\",\"licenca_projeto\":\"MIT\",\"distribuicao\":\"binario\",
   \"dependencias\":[{\"nome\":\"http-cliente\",\"versao\":\"1.4.0\",\"licenca\":\"MIT\",
                     \"uso\":\"producao\",\"depende_de\":[\"tls-nativo\"]}]}

`analisar` sai com código 1 havendo conflito (útil em CI local).
Heurística de triagem para engenharia — não é parecer jurídico.
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            let (m, r) = relatorio_demo();
            println!("ARA 743 · Análise de Licenças — lavratura de demonstração ({DATA_REFERENCIA})");
            print!("{}", relatorio_texto(&r, &m));
            let _ = MANIFESTO_DEMO;
            ExitCode::SUCCESS
        }
        "analisar" => analisar_cli(&args[1..]),
        "grafico" => {
            let caminho = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico do livro de tombo escrito em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args.get(1).and_then(|s| s.parse::<u16>().ok()).unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara743 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}

fn analisar_cli(args: &[String]) -> ExitCode {
    let Some(caminho) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("uso: ara743 analisar <dependencias.json> [--json]");
        return ExitCode::FAILURE;
    };
    let json = args.iter().any(|a| a == "--json");
    match std::fs::read_to_string(caminho) {
        Ok(texto) => match ler_manifesto(&texto) {
            Ok(m) => {
                let r = analisar(&m);
                if json {
                    println!("{}", relatorio_json(&r, &m));
                } else {
                    println!("ARA 743 · Análise de Licenças");
                    print!("{}", relatorio_texto(&r, &m));
                }
                if r.conflitos.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
            }
            Err(e) => {
                eprintln!("manifesto inválido em {caminho}: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("não consegui ler {caminho}: {e}");
            ExitCode::FAILURE
        }
    }
}
