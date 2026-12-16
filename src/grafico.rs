//! Gráfico SVG determinístico: as prateleiras do livro de tombo —
//! barras por família de licença, com carimbo do veredito da demo.

use crate::exemplo::relatorio_demo;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let (_m, r) = relatorio_demo();
    let linhas: [(&str, usize, &str); 4] = [
        ("permissivas", r.permissivas, "#2e6b34"),
        ("copyleft fraco", r.copyleft_fraco, "#b8860b"),
        ("copyleft forte", r.copyleft_forte, "#a52a21"),
        ("desconhecidas", r.desconhecidas, "#5a4632"),
    ];
    let maior = linhas.iter().map(|l| l.1).max().unwrap_or(1).max(1) as f64;
    let mut barras = String::new();
    for (i, (rotulo, valor, cor)) in linhas.iter().enumerate() {
        let y = 118 + i * 56;
        let largura = (*valor as f64 / maior * 430.0).round() as i64;
        barras.push_str(&format!(
            "<text x=\"48\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"17\" fill=\"#3b2a1a\">{}</text>\
             <rect x=\"230\" y=\"{}\" width=\"{}\" height=\"30\" fill=\"{}\" stroke=\"#3b2a1a\" stroke-width=\"1.5\"/>\
             <text x=\"{}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"18\" font-weight=\"bold\" fill=\"#3b2a1a\">{}</text>",
            y + 21,
            esc(rotulo),
            y,
            largura.max(4),
            cor,
            242 + largura,
            y + 21,
            valor
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"400\" viewBox=\"0 0 820 400\">\n\
         <rect width=\"820\" height=\"400\" fill=\"#f7efdb\"/>\n\
         <rect x=\"14\" y=\"14\" width=\"792\" height=\"372\" fill=\"none\" stroke=\"#8a6d3b\" stroke-width=\"3\"/>\n\
         <rect x=\"24\" y=\"24\" width=\"772\" height=\"352\" fill=\"none\" stroke=\"#8a6d3b\" stroke-width=\"1\"/>\n\
         <text x=\"48\" y=\"66\" font-family=\"Georgia,serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#3b2a1a\">Livro de tombo — {}</text>\n\
         <text x=\"48\" y=\"94\" font-family=\"Georgia,serif\" font-size=\"16\" fill=\"#6b543a\">{} dependências por família de licença · nota {}/100</text>\n\
         {}\n\
         <g transform=\"rotate(-8 660 320)\"><rect x=\"540\" y=\"292\" width=\"240\" height=\"52\" fill=\"none\" stroke=\"#a52a21\" stroke-width=\"3\"/>\
         <text x=\"660\" y=\"326\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"19\" font-weight=\"bold\" fill=\"#a52a21\">{}</text></g>\n\
         </svg>\n",
        esc(&r.projeto),
        r.total,
        r.nota,
        barras,
        esc(if r.conflitos.is_empty() { "REGISTRADO" } else { "NÃO REGISTRAR" })
    )
}
