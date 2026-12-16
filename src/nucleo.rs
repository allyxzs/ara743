//! Núcleo do cartório: classifica licenças, monta o grafo de
//! dependências e aponta conflitos de copyleft antes do registro.
//!
//! Regras (heurística de engenharia, NÃO parecer jurídico):
//! - Famílias: permissiva (MIT/Apache/BSD/ISC/Zlib/CC0), copyleft fraco
//!   (MPL/LGPL/EPL), copyleft forte (GPL/AGPL), desconhecida.
//! - Expressões SPDX simples: `A OR B` vale pela opção mais permissiva;
//!   `A AND B` vale pela mais restritiva.
//! - Copyleft forte em produção conflita com projeto permissivo ou
//!   proprietário distribuído; em uso só de desenvolvimento, vira aviso.
//! - AGPL em produção sempre gera conflito (cláusula de rede).
//! - Licença vazia/desconhecida em produção é conflito: sem licença
//!   declarada, o padrão é "todos os direitos reservados".
//! - GPL-2.0-only + Apache-2.0 no mesmo grafo de produção: aviso da
//!   incompatibilidade clássica entre as duas.

use std::collections::{BTreeMap, BTreeSet};

use crate::json::{analisar_json, texto_json, Valor};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Familia {
    Permissiva,
    CopyleftFraco,
    CopyleftForte,
    Desconhecida,
}

impl Familia {
    pub fn rotulo(self) -> &'static str {
        match self {
            Familia::Permissiva => "permissiva",
            Familia::CopyleftFraco => "copyleft fraco",
            Familia::CopyleftForte => "copyleft forte",
            Familia::Desconhecida => "desconhecida",
        }
    }
    fn peso(self) -> u8 {
        match self {
            Familia::Permissiva => 0,
            Familia::CopyleftFraco => 1,
            Familia::CopyleftForte => 2,
            Familia::Desconhecida => 3,
        }
    }
}

/// Classifica um identificador SPDX isolado.
pub fn classificar_licenca(id: &str) -> Familia {
    let l = id.trim().to_ascii_lowercase();
    if l.is_empty() {
        return Familia::Desconhecida;
    }
    const PERMISSIVAS: &[&str] = &[
        "mit", "apache-2.0", "bsd-2-clause", "bsd-3-clause", "isc", "zlib",
        "cc0-1.0", "unlicense", "0bsd", "python-2.0", "bsl-1.0",
    ];
    if PERMISSIVAS.contains(&l.as_str()) {
        return Familia::Permissiva;
    }
    if l.starts_with("lgpl") || l.starts_with("mpl") || l.starts_with("epl")
        || l.starts_with("eupl") || l.starts_with("cddl")
    {
        return Familia::CopyleftFraco;
    }
    if l.starts_with("gpl") || l.starts_with("agpl") || l.starts_with("sspl") {
        return Familia::CopyleftForte;
    }
    Familia::Desconhecida
}

/// Família efetiva de uma expressão SPDX simples, com parênteses:
/// `OR` vale pela opção mais permissiva, `AND` pela mais restritiva
/// (AND liga mais forte que OR).
pub fn familia_expressao(expr: &str) -> Familia {
    if expr.trim().is_empty() {
        return Familia::Desconhecida;
    }
    let tokens: Vec<String> = expr
        .replace('(', " ( ")
        .replace(')', " ) ")
        .split_whitespace()
        .map(|t| t.to_string())
        .collect();
    let mut pos = 0usize;
    parse_or(&tokens, &mut pos)
}

fn parse_or(tokens: &[String], pos: &mut usize) -> Familia {
    let mut melhor = parse_and(tokens, pos);
    while tokens.get(*pos).map(|t| t.as_str()) == Some("OR") {
        *pos += 1;
        let ramo = parse_and(tokens, pos);
        if ramo.peso() < melhor.peso() {
            melhor = ramo;
        }
    }
    melhor
}

fn parse_and(tokens: &[String], pos: &mut usize) -> Familia {
    let mut pior = parse_atomo(tokens, pos);
    while tokens.get(*pos).map(|t| t.as_str()) == Some("AND") {
        *pos += 1;
        let termo = parse_atomo(tokens, pos);
        if termo.peso() > pior.peso() {
            pior = termo;
        }
    }
    pior
}

fn parse_atomo(tokens: &[String], pos: &mut usize) -> Familia {
    match tokens.get(*pos).map(|t| t.as_str()) {
        Some("(") => {
            *pos += 1;
            let dentro = parse_or(tokens, pos);
            if tokens.get(*pos).map(|t| t.as_str()) == Some(")") {
                *pos += 1;
            }
            dentro
        }
        Some(licenca) => {
            *pos += 1;
            classificar_licenca(licenca)
        }
        None => Familia::Desconhecida,
    }
}

#[derive(Debug, Clone)]
pub struct Dependencia {
    pub nome: String,
    pub versao: String,
    pub licenca: String,
    pub uso: String,
    pub depende_de: Vec<String>,
}

impl Dependencia {
    pub fn familia(&self) -> Familia {
        familia_expressao(&self.licenca)
    }
    pub fn em_producao(&self) -> bool {
        !matches!(
            self.uso.trim().to_ascii_lowercase().as_str(),
            "desenvolvimento" | "dev" | "teste" | "test" | "build"
        )
    }
}

#[derive(Debug, Clone)]
pub struct Manifesto {
    pub projeto: String,
    pub licenca_projeto: String,
    pub distribuicao: String,
    pub dependencias: Vec<Dependencia>,
}

pub fn ler_manifesto(texto: &str) -> Result<Manifesto, String> {
    let v = analisar_json(texto)?;
    let campo_txt = |obj: &Valor, nome: &str| -> String {
        obj.campo(nome).and_then(|c| c.texto()).unwrap_or("").to_string()
    };
    let deps_valor = v
        .campo("dependencias")
        .and_then(|d| d.lista())
        .ok_or("manifesto sem lista \"dependencias\"")?;
    let mut dependencias = Vec::new();
    for d in deps_valor {
        let nome = campo_txt(d, "nome");
        if nome.is_empty() {
            return Err("dependência sem \"nome\"".into());
        }
        let depende_de = d
            .campo("depende_de")
            .and_then(|l| l.lista())
            .map(|l| {
                l.iter()
                    .filter_map(|i| i.texto().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let uso = {
            let u = campo_txt(d, "uso");
            if u.is_empty() { "producao".to_string() } else { u }
        };
        dependencias.push(Dependencia {
            nome,
            versao: campo_txt(d, "versao"),
            licenca: campo_txt(d, "licenca"),
            uso,
            depende_de,
        });
    }
    Ok(Manifesto {
        projeto: {
            let p = campo_txt(&v, "projeto");
            if p.is_empty() { "projeto-sem-nome".into() } else { p }
        },
        licenca_projeto: campo_txt(&v, "licenca_projeto"),
        distribuicao: {
            let d = campo_txt(&v, "distribuicao");
            if d.is_empty() { "binario".into() } else { d }
        },
        dependencias,
    })
}

#[derive(Debug, Clone)]
pub struct Achado {
    pub severidade: &'static str, // "conflito" | "aviso"
    pub dependencia: String,
    pub regra: &'static str,
    pub mensagem: String,
    pub sugestao: String,
}

#[derive(Debug, Clone)]
pub struct Relatorio {
    pub projeto: String,
    pub licenca_projeto: String,
    pub distribuicao: String,
    pub total: usize,
    pub permissivas: usize,
    pub copyleft_fraco: usize,
    pub copyleft_forte: usize,
    pub desconhecidas: usize,
    pub conflitos: Vec<Achado>,
    pub avisos: Vec<Achado>,
    pub ciclos: Vec<String>,
    pub orfas: Vec<String>,
    pub profundidade_max: usize,
    pub transitivas: BTreeMap<String, usize>,
    pub nota: i32,
    pub veredito: &'static str,
}

fn projeto_exige_copyleft(licenca: &str) -> bool {
    familia_expressao(licenca) == Familia::CopyleftForte
}

pub fn analisar(m: &Manifesto) -> Relatorio {
    let mut r = Relatorio {
        projeto: m.projeto.clone(),
        licenca_projeto: m.licenca_projeto.clone(),
        distribuicao: m.distribuicao.clone(),
        total: m.dependencias.len(),
        permissivas: 0,
        copyleft_fraco: 0,
        copyleft_forte: 0,
        desconhecidas: 0,
        conflitos: Vec::new(),
        avisos: Vec::new(),
        ciclos: Vec::new(),
        orfas: Vec::new(),
        profundidade_max: 0,
        transitivas: BTreeMap::new(),
        nota: 100,
        veredito: "registrado",
    };
    let nomes: BTreeSet<&str> = m.dependencias.iter().map(|d| d.nome.as_str()).collect();
    let projeto_copyleft = projeto_exige_copyleft(&m.licenca_projeto);
    let mut tem_apache_prod = false;
    let mut tem_gpl2_prod: Vec<String> = Vec::new();

    for d in &m.dependencias {
        match d.familia() {
            Familia::Permissiva => r.permissivas += 1,
            Familia::CopyleftFraco => r.copyleft_fraco += 1,
            Familia::CopyleftForte => r.copyleft_forte += 1,
            Familia::Desconhecida => r.desconhecidas += 1,
        }
        let lic = d.licenca.to_ascii_lowercase();
        if d.em_producao() && lic.contains("apache-2.0") {
            tem_apache_prod = true;
        }
        if d.em_producao() && lic.contains("gpl-2.0-only") {
            tem_gpl2_prod.push(d.nome.clone());
        }
        for alvo in &d.depende_de {
            if !nomes.contains(alvo.as_str()) {
                r.orfas.push(format!("{} → {}", d.nome, alvo));
            }
        }

        let agpl = lic.contains("agpl");
        match d.familia() {
            Familia::Desconhecida => {
                let achado = Achado {
                    severidade: if d.em_producao() { "conflito" } else { "aviso" },
                    dependencia: d.nome.clone(),
                    regra: "licenca-desconhecida",
                    mensagem: format!(
                        "{} {} sem licença reconhecida ({:?}): sem licença declarada, vale \"todos os direitos reservados\"",
                        d.nome, d.versao, d.licenca
                    ),
                    sugestao: "confirme a licença no repositório oficial ou troque a dependência".into(),
                };
                if d.em_producao() { r.conflitos.push(achado) } else { r.avisos.push(achado) }
            }
            Familia::CopyleftForte => {
                if !d.em_producao() {
                    r.avisos.push(Achado {
                        severidade: "aviso",
                        dependencia: d.nome.clone(),
                        regra: "copyleft-so-desenvolvimento",
                        mensagem: format!(
                            "{} ({}) é copyleft forte, mas o uso é só de desenvolvimento: não entra no artefato distribuído",
                            d.nome, d.licenca
                        ),
                        sugestao: "mantenha fora do pacote final e documente no livro de tombo".into(),
                    });
                } else if agpl && !lic.contains("or ") {
                    r.conflitos.push(Achado {
                        severidade: "conflito",
                        dependencia: d.nome.clone(),
                        regra: "agpl-clausula-de-rede",
                        mensagem: format!(
                            "{} ({}) tem cláusula de rede: oferecer o serviço pela rede já dispara a obrigação de abrir o código",
                            d.nome, d.licenca
                        ),
                        sugestao: "isole atrás de processo separado, troque a dependência ou assuma AGPL no projeto".into(),
                    });
                } else if !projeto_copyleft {
                    r.conflitos.push(Achado {
                        severidade: "conflito",
                        dependencia: d.nome.clone(),
                        regra: "copyleft-forte-em-projeto-permissivo",
                        mensagem: format!(
                            "{} ({}) é copyleft forte em produção e o projeto é {} (distribuição: {}): distribuir o conjunto tende a exigir a mesma licença no todo",
                            d.nome, d.licenca, m.licenca_projeto, m.distribuicao
                        ),
                        sugestao: "troque por alternativa permissiva, isole o componente ou relicencie o projeto".into(),
                    });
                }
            }
            Familia::CopyleftFraco if d.em_producao() => {
                r.avisos.push(Achado {
                    severidade: "aviso",
                    dependencia: d.nome.clone(),
                    regra: "copyleft-fraco-obrigacoes",
                    mensagem: format!(
                        "{} ({}) é copyleft fraco: pode conviver com {}, mas os arquivos dela e suas modificações mantêm a licença original",
                        d.nome, d.licenca, m.licenca_projeto
                    ),
                    sugestao: "preserve avisos, ofereça o fonte dela e registre no NOTICE".into(),
                });
            }
            _ => {}
        }
    }

    if tem_apache_prod {
        for nome in &tem_gpl2_prod {
            r.avisos.push(Achado {
                severidade: "aviso",
                dependencia: nome.clone(),
                regra: "gpl2-x-apache2",
                mensagem: format!(
                    "{nome} é GPL-2.0-only e há Apache-2.0 em produção: a combinação clássica é considerada incompatível (a Apache traz cláusula de patentes que a GPLv2 não aceita)"
                ),
                sugestao: "prefira GPL-3.0/or-later ou remova um dos lados da combinação".into(),
            });
        }
    }

    // Grafo: transitivas, profundidade e ciclos (DFS com pilha de visita).
    let indice: BTreeMap<&str, &Dependencia> =
        m.dependencias.iter().map(|d| (d.nome.as_str(), d)).collect();
    for d in &m.dependencias {
        let mut vistos: BTreeSet<String> = BTreeSet::new();
        let mut pilha: Vec<String> = d.depende_de.clone();
        while let Some(n) = pilha.pop() {
            if vistos.insert(n.clone()) {
                if let Some(dep) = indice.get(n.as_str()) {
                    pilha.extend(dep.depende_de.iter().cloned());
                }
            }
        }
        vistos.remove(&d.nome);
        r.transitivas.insert(d.nome.clone(), vistos.len());
        r.profundidade_max = r.profundidade_max.max(profundidade(&d.nome, &indice, &mut Vec::new()));
    }
    let mut estado: BTreeMap<String, u8> = BTreeMap::new(); // 1=visitando 2=pronto
    for d in &m.dependencias {
        detectar_ciclo(&d.nome, &indice, &mut estado, &mut Vec::new(), &mut r.ciclos);
    }
    r.ciclos.sort();
    r.ciclos.dedup();
    r.orfas.sort();
    r.orfas.dedup();

    let mut nota = 100i32;
    for c in &r.conflitos {
        nota -= if c.regra == "licenca-desconhecida" { 12 } else { 18 };
    }
    nota -= 5 * r.avisos.len() as i32;
    nota -= 8 * r.ciclos.len() as i32;
    nota -= 3 * r.orfas.len() as i32;
    r.nota = nota.clamp(0, 100);
    r.veredito = if !r.conflitos.is_empty() {
        "não registrar — resolver conflitos"
    } else if !r.avisos.is_empty() || !r.ciclos.is_empty() {
        "registrado com ressalvas"
    } else {
        "registrado"
    };
    r
}

fn profundidade(
    nome: &str,
    indice: &BTreeMap<&str, &Dependencia>,
    caminho: &mut Vec<String>,
) -> usize {
    if caminho.iter().any(|n| n == nome) {
        return 0;
    }
    let Some(dep) = indice.get(nome) else { return 0 };
    caminho.push(nome.to_string());
    let maior = dep
        .depende_de
        .iter()
        .map(|f| profundidade(f, indice, caminho))
        .max()
        .unwrap_or(0);
    caminho.pop();
    if dep.depende_de.is_empty() { 0 } else { maior + 1 }
}

fn detectar_ciclo(
    nome: &str,
    indice: &BTreeMap<&str, &Dependencia>,
    estado: &mut BTreeMap<String, u8>,
    caminho: &mut Vec<String>,
    ciclos: &mut Vec<String>,
) {
    match estado.get(nome).copied().unwrap_or(0) {
        2 => return,
        1 => {
            if let Some(pos) = caminho.iter().position(|n| n == nome) {
                let mut trecho: Vec<String> = caminho[pos..].to_vec();
                trecho.push(nome.to_string());
                ciclos.push(trecho.join(" → "));
            }
            return;
        }
        _ => {}
    }
    let Some(dep) = indice.get(nome) else { return };
    estado.insert(nome.to_string(), 1);
    caminho.push(nome.to_string());
    for filho in dep.depende_de.clone() {
        detectar_ciclo(&filho, indice, estado, caminho, ciclos);
    }
    caminho.pop();
    estado.insert(nome.to_string(), 2);
}

pub fn relatorio_texto(r: &Relatorio, m: &Manifesto) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "Livro de tombo de {} (licença do projeto: {}, distribuição: {})\n",
        r.projeto, r.licenca_projeto, r.distribuicao
    ));
    s.push_str(&format!(
        "{} dependência(s): {} permissiva(s), {} copyleft fraco, {} copyleft forte, {} desconhecida(s) · profundidade máx. {}\n",
        r.total, r.permissivas, r.copyleft_fraco, r.copyleft_forte, r.desconhecidas,
        r.profundidade_max
    ));
    s.push_str(&format!("Nota {}/100 — {}\n", r.nota, r.veredito));
    for d in &m.dependencias {
        let trans = r.transitivas.get(&d.nome).copied().unwrap_or(0);
        s.push_str(&format!(
            "  [{}] {} {} — {} ({}, uso {}, {} transitiva(s))\n",
            d.familia().rotulo(),
            d.nome,
            d.versao,
            if d.licenca.is_empty() { "sem licença" } else { &d.licenca },
            d.familia().rotulo(),
            d.uso,
            trans
        ));
    }
    for c in &r.conflitos {
        s.push_str(&format!("  ✗ CONFLITO [{}] {}\n      → {}\n", c.regra, c.mensagem, c.sugestao));
    }
    for a in &r.avisos {
        s.push_str(&format!("  ! aviso [{}] {}\n      → {}\n", a.regra, a.mensagem, a.sugestao));
    }
    for c in &r.ciclos {
        s.push_str(&format!("  ! ciclo de dependências: {c}\n"));
    }
    for o in &r.orfas {
        s.push_str(&format!("  ! referência órfã (não está no manifesto): {o}\n"));
    }
    s.push_str("Heurística de engenharia para triagem — não é parecer jurídico.\n");
    s
}

fn achados_json(achados: &[Achado]) -> String {
    achados
        .iter()
        .map(|a| {
            format!(
                "{{\"severidade\":{},\"dependencia\":{},\"regra\":{},\"mensagem\":{},\"sugestao\":{}}}",
                texto_json(a.severidade),
                texto_json(&a.dependencia),
                texto_json(a.regra),
                texto_json(&a.mensagem),
                texto_json(&a.sugestao)
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn relatorio_json(r: &Relatorio, m: &Manifesto) -> String {
    let deps: Vec<String> = m
        .dependencias
        .iter()
        .map(|d| {
            format!(
                "{{\"nome\":{},\"versao\":{},\"licenca\":{},\"familia\":{},\"uso\":{},\"transitivas\":{}}}",
                texto_json(&d.nome),
                texto_json(&d.versao),
                texto_json(&d.licenca),
                texto_json(d.familia().rotulo()),
                texto_json(&d.uso),
                r.transitivas.get(&d.nome).copied().unwrap_or(0)
            )
        })
        .collect();
    let lista = |v: &[String]| {
        v.iter().map(|x| texto_json(x)).collect::<Vec<_>>().join(",")
    };
    format!(
        "{{\"projeto\":{},\"licenca_projeto\":{},\"distribuicao\":{},\"total\":{},\"permissivas\":{},\"copyleft_fraco\":{},\"copyleft_forte\":{},\"desconhecidas\":{},\"profundidade_max\":{},\"nota\":{},\"veredito\":{},\"dependencias\":[{}],\"conflitos\":[{}],\"avisos\":[{}],\"ciclos\":[{}],\"orfas\":[{}]}}",
        texto_json(&r.projeto),
        texto_json(&r.licenca_projeto),
        texto_json(&r.distribuicao),
        r.total,
        r.permissivas,
        r.copyleft_fraco,
        r.copyleft_forte,
        r.desconhecidas,
        r.profundidade_max,
        r.nota,
        texto_json(r.veredito),
        deps.join(","),
        achados_json(&r.conflitos),
        achados_json(&r.avisos),
        lista(&r.ciclos),
        lista(&r.orfas)
    )
}
