//! Testes de integração do ARA 743: núcleo, demo/grafico determinísticos
//! e roteador web (health/demo/POST/página) sem abrir socket.

use ara743::exemplo::{manifesto_demo, relatorio_demo};
use ara743::grafico::grafico_svg;
use ara743::json::analisar_json;
use ara743::nucleo::{
    analisar, classificar_licenca, familia_expressao, ler_manifesto, Familia,
};
use ara743::web::rotear;

#[test]
fn classifica_familias_conhecidas() {
    assert_eq!(classificar_licenca("MIT"), Familia::Permissiva);
    assert_eq!(classificar_licenca("Apache-2.0"), Familia::Permissiva);
    assert_eq!(classificar_licenca("BSD-3-Clause"), Familia::Permissiva);
    assert_eq!(classificar_licenca("MPL-2.0"), Familia::CopyleftFraco);
    assert_eq!(classificar_licenca("LGPL-3.0-only"), Familia::CopyleftFraco);
    assert_eq!(classificar_licenca("GPL-3.0-only"), Familia::CopyleftForte);
    assert_eq!(classificar_licenca("AGPL-3.0-only"), Familia::CopyleftForte);
    assert_eq!(classificar_licenca(""), Familia::Desconhecida);
    assert_eq!(classificar_licenca("Licenca-Caseira-1.0"), Familia::Desconhecida);
}

#[test]
fn expressao_or_vale_pela_mais_permissiva_e_and_pela_mais_restritiva() {
    assert_eq!(familia_expressao("MIT OR GPL-3.0-only"), Familia::Permissiva);
    assert_eq!(familia_expressao("MIT AND GPL-3.0-only"), Familia::CopyleftForte);
    assert_eq!(familia_expressao("(MIT OR Apache-2.0) AND MPL-2.0"), Familia::CopyleftFraco);
}

#[test]
fn demo_tem_contagens_e_conflitos_esperados() {
    let (_m, r) = relatorio_demo();
    assert_eq!(r.total, 10);
    assert_eq!(r.permissivas, 5);
    assert_eq!(r.copyleft_fraco, 1);
    assert_eq!(r.copyleft_forte, 3);
    assert_eq!(r.desconhecidas, 1);
    assert_eq!(r.conflitos.len(), 3);
    assert_eq!(r.avisos.len(), 2);
    assert_eq!(r.nota, 42);
    assert_eq!(r.veredito, "não registrar — resolver conflitos");
    assert!(r.ciclos.is_empty() && r.orfas.is_empty());
    assert_eq!(r.profundidade_max, 2);
    assert_eq!(r.transitivas.get("http-cliente"), Some(&3));
}

#[test]
fn copyleft_so_em_desenvolvimento_vira_aviso() {
    let m = ler_manifesto(
        r#"{"projeto":"x","licenca_projeto":"MIT","dependencias":[
            {"nome":"ferramenta","versao":"1","licenca":"GPL-3.0-only","uso":"desenvolvimento"}]}"#,
    )
    .unwrap();
    let r = analisar(&m);
    assert!(r.conflitos.is_empty());
    assert_eq!(r.avisos.len(), 1);
    assert_eq!(r.avisos[0].regra, "copyleft-so-desenvolvimento");
}

#[test]
fn projeto_gpl_aceita_dependencia_gpl() {
    let m = ler_manifesto(
        r#"{"projeto":"x","licenca_projeto":"GPL-3.0-only","dependencias":[
            {"nome":"lib","versao":"1","licenca":"GPL-3.0-only","uso":"producao"}]}"#,
    )
    .unwrap();
    assert!(analisar(&m).conflitos.is_empty());
}

#[test]
fn detecta_ciclo_e_referencia_orfa() {
    let m = ler_manifesto(
        r#"{"projeto":"x","licenca_projeto":"MIT","dependencias":[
            {"nome":"a","versao":"1","licenca":"MIT","depende_de":["b","fantasma"]},
            {"nome":"b","versao":"1","licenca":"MIT","depende_de":["a"]}]}"#,
    )
    .unwrap();
    let r = analisar(&m);
    assert_eq!(r.ciclos.len(), 1);
    assert!(r.ciclos[0].contains("a") && r.ciclos[0].contains("b"));
    assert_eq!(r.orfas, vec!["a → fantasma".to_string()]);
}

#[test]
fn aviso_gpl2_contra_apache_em_producao() {
    let m = ler_manifesto(
        r#"{"projeto":"x","licenca_projeto":"MIT","dependencias":[
            {"nome":"velha","versao":"1","licenca":"GPL-2.0-only","uso":"desenvolvimento"},
            {"nome":"nova","versao":"1","licenca":"Apache-2.0","uso":"producao"}]}"#,
    )
    .unwrap();
    // GPL-2 só em desenvolvimento: sem o aviso de combinação.
    assert!(analisar(&m).avisos.iter().all(|a| a.regra != "gpl2-x-apache2"));
    let m2 = ler_manifesto(
        r#"{"projeto":"x","licenca_projeto":"GPL-3.0-only","dependencias":[
            {"nome":"velha","versao":"1","licenca":"GPL-2.0-only","uso":"producao"},
            {"nome":"nova","versao":"1","licenca":"Apache-2.0","uso":"producao"}]}"#,
    )
    .unwrap();
    assert!(analisar(&m2).avisos.iter().any(|a| a.regra == "gpl2-x-apache2"));
}

#[test]
fn manifesto_invalido_e_rejeitado() {
    assert!(ler_manifesto("não é json").is_err());
    assert!(ler_manifesto("{}").is_err());
    assert!(ler_manifesto(r#"{"dependencias":[{"versao":"1"}]}"#).is_err());
    assert!(analisar_json(r#"{"a":[1,true,null,"x"]}"#).is_ok());
}

#[test]
fn grafico_e_deterministico_e_mostra_carimbo() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.contains("NÃO REGISTRAR"));
    assert!(a.contains("vitrine-exemplo"));
}

#[test]
fn demo_e_deterministica() {
    let (_m1, r1) = relatorio_demo();
    let (_m2, r2) = relatorio_demo();
    assert_eq!(r1.nota, r2.nota);
    assert_eq!(manifesto_demo().dependencias.len(), 10);
}

#[test]
fn roteador_health_demo_post_e_pagina() {
    let (status, _tipo, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara743\",\"porta\":7430}");

    let (status, _tipo, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"nota\":42"));
    assert!(corpo.contains("agpl-clausula-de-rede"));

    let (status, _tipo, corpo) = rotear(
        "POST",
        "/api/analisar",
        r#"{"manifesto":"{\"projeto\":\"y\",\"licenca_projeto\":\"MIT\",\"dependencias\":[{\"nome\":\"lib\",\"versao\":\"1\",\"licenca\":\"MIT\"}]}"}"#,
    );
    assert_eq!(status, 200);
    assert!(corpo.contains("\"veredito\":\"registrado\""));

    let (status, _tipo, _corpo) = rotear("POST", "/api/analisar", "{quebrado");
    assert_eq!(status, 400);

    let (status, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("Cartório de Registro"));
    assert!(corpo.contains("Livro de tombo"));

    assert_eq!(rotear("GET", "/nada", "").0, 404);
    assert_eq!(rotear("DELETE", "/api/demo", "").0, 405);
}
