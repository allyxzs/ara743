//! Servidor web local (só 127.0.0.1) e a página-objeto: o balcão do
//! cartório — livro de tombo de capa dura aberto, margem vermelha,
//! carimbos de borracha e selo dourado. Sem CDN, HTML/CSS/JS inline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{relatorio_demo, MANIFESTO_DEMO};
use crate::json::campo_string;
use crate::nucleo::{analisar, ler_manifesto, relatorio_json};

pub const PORTA_PADRAO: u16 = 7430;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 743 · Análise de Licenças — cartório em http://127.0.0.1:{porta}/ (Ctrl+C para fechar)");
    for fluxo in listener.incoming() {
        if let Ok(mut s) = fluxo {
            let _ = atender(&mut s);
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 1_048_576 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let primeira = texto.lines().next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = match texto.find("\r\n\r\n") {
        Some(pos) => &texto[pos + 4..],
        None => "",
    };
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let cabecalho = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cabecalho.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

/// Roteador puro (testável sem socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!("{{\"ok\":true,\"agente\":\"ara743\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => {
            let (m, r) = relatorio_demo();
            (200, JSON, relatorio_json(&r, &m))
        }
        ("POST", "/api/analisar") => {
            let manifesto = if corpo.trim_start().starts_with('{')
                && campo_string(corpo, "manifesto").is_some()
            {
                campo_string(corpo, "manifesto").unwrap()
            } else {
                corpo.to_string()
            };
            match ler_manifesto(&manifesto) {
                Ok(m) => {
                    let r = analisar(&m);
                    (200, JSON, relatorio_json(&r, &m))
                }
                Err(e) => (
                    400,
                    JSON,
                    format!(
                        "{{\"erro\":{}}}",
                        crate::json::texto_json(&format!("manifesto inválido: {e}"))
                    ),
                ),
            }
        }
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/analisar") => (
            405,
            JSON,
            "{\"erro\":\"método não permitido nesta rota\"}".to_string(),
        ),
        _ => (404, JSON, "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

pub fn pagina() -> String {
    let bonito = {
        // manifesto demo formatado à mão para caber no livro
        MANIFESTO_DEMO.replace("}, {", "},\n    {")
    };
    PAGINA.replace("__MANIFESTO_DEMO__", &escapar(&bonito))
}

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 743 · Análise de Licenças — cartório de registro</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family: Georgia, 'Times New Roman', serif; color:#3b2a1a;
    background:
      repeating-linear-gradient(90deg, #5d4126 0 90px, #543a21 90px 180px),
      #5d4126; padding: 28px 16px 60px; }
  .balcao { max-width: 1080px; margin: 0 auto; }
  .placa { text-align:center; color:#f3e5c3; margin-bottom:18px; }
  .placa h1 { margin:0; font-size:34px; letter-spacing:2px; text-transform:uppercase;
    text-shadow: 0 2px 0 #2e1f10; }
  .placa p { margin:6px 0 0; font-style:italic; color:#e2cfa3; }
  .livro { display:grid; grid-template-columns: 1fr 1fr; gap:0;
    background:#7a2e22; padding:14px; border-radius:8px 14px 14px 8px;
    box-shadow: 0 18px 40px rgba(0,0,0,.55), inset 0 0 0 3px #5e2117; }
  .pagina { background:
      linear-gradient(90deg, transparent 54px, rgba(165,42,33,.55) 54px, rgba(165,42,33,.55) 56px, transparent 56px),
      repeating-linear-gradient(180deg, transparent 0 27px, rgba(120,95,60,.28) 27px 28px),
      #f7efdb;
    padding: 26px 28px 26px 72px; min-height: 560px; position:relative; }
  .pagina.esq { border-radius:4px 0 0 4px; box-shadow: inset -18px 0 24px -18px rgba(60,40,15,.6); }
  .pagina.dir { border-radius:0 4px 4px 0; box-shadow: inset 18px 0 24px -18px rgba(60,40,15,.6); }
  .pagina h2 { margin:0 0 4px; font-size:19px; text-transform:uppercase; letter-spacing:1px;
    border-bottom:2px double #8a6d3b; padding-bottom:6px; }
  .folha { position:absolute; top:8px; right:16px; font-size:12px; color:#8a6d3b; font-style:italic; }
  textarea { width:100%; height:340px; margin-top:12px; background:transparent; border:1px dashed #a98d5f;
    font-family:'Courier New', monospace; font-size:12.5px; line-height:1.5; color:#3b2a1a; padding:10px; resize:vertical; }
  .acoes { display:flex; gap:12px; align-items:center; margin-top:14px; flex-wrap:wrap; }
  button.carimbo-btn { font-family:Georgia,serif; font-weight:bold; letter-spacing:1px; cursor:pointer;
    background:#a52a21; color:#f7efdb; border:3px double #f7efdb; outline:2px solid #a52a21;
    padding:10px 22px; font-size:16px; text-transform:uppercase; transform:rotate(-1.5deg); }
  button.carimbo-btn:active { transform:rotate(-1.5deg) translateY(2px); }
  button.secundario { background:none; border:1px solid #8a6d3b; color:#5d4126; padding:8px 14px;
    font-family:Georgia,serif; cursor:pointer; }
  .selo { width:74px; height:74px; border-radius:50%; margin-left:auto; display:grid; place-items:center;
    background: radial-gradient(circle at 35% 30%, #e8c96a, #b8860b 65%, #8a6508);
    color:#4d3803; font-weight:bold; font-size:13px; text-align:center; line-height:1.1;
    box-shadow: 0 3px 8px rgba(0,0,0,.35), inset 0 0 0 3px rgba(255,240,190,.6); transform:rotate(8deg); }
  #veredito { display:none; margin:16px 0 6px; padding:8px 14px; text-align:center; font-weight:bold;
    letter-spacing:2px; text-transform:uppercase; border:3px double currentColor; transform:rotate(-2deg); }
  #veredito.ruim { color:#a52a21; } #veredito.bom { color:#2e6b34; } #veredito.medio { color:#9a6a00; }
  .resumo { font-size:15px; line-height:1.55; }
  .linha-dep { display:flex; justify-content:space-between; gap:10px; padding:3px 0; font-size:14.5px;
    border-bottom:1px dotted rgba(120,95,60,.5); }
  .familia { font-variant:small-caps; font-weight:bold; white-space:nowrap; }
  .permissiva{color:#2e6b34}.fraco{color:#9a6a00}.forte{color:#a52a21}.desconhecida{color:#5a4632}
  .achado { margin:12px 0; padding:10px 12px; font-size:14px; line-height:1.5; background:rgba(255,252,240,.65);
    border-left:5px solid #a52a21; }
  .achado.aviso { border-left-color:#b8860b; }
  .achado b { text-transform:uppercase; letter-spacing:.5px; }
  .rodape { text-align:center; color:#e2cfa3; font-style:italic; margin-top:20px; font-size:14px; }
  @media (max-width: 820px){ .livro{grid-template-columns:1fr} .pagina{padding-left:64px} }
</style>
</head>
<body>
<div class="balcao">
  <div class="placa">
    <h1>Cartório de Registro</h1>
    <p>ARA 743 · Análise de Licenças — cada dependência lavrada, carimbada e conferida no livro de tombo</p>
  </div>
  <div class="livro">
    <section class="pagina esq">
      <span class="folha">folha 743-A</span>
      <h2>Termo de apresentação</h2>
      <p class="resumo">Cole o manifesto de dependências (JSON) e bata o carimbo. O escrivão classifica cada licença, segue o grafo e aponta conflitos de copyleft — tudo nesta máquina, sem rede.</p>
      <textarea id="manifesto" spellcheck="false">__MANIFESTO_DEMO__</textarea>
      <div class="acoes">
        <button class="carimbo-btn" id="lavrar">Lavrar e carimbar</button>
        <button class="secundario" id="demo">Ver a lavratura de exemplo</button>
        <div class="selo">ARA<br>743</div>
      </div>
    </section>
    <section class="pagina dir">
      <span class="folha">folha 743-B</span>
      <h2>Livro de tombo</h2>
      <div id="veredito"></div>
      <div id="resultado"><p class="resumo">Aguardando apresentação… O livro está aberto na folha das dependências de <i>vitrine-exemplo</i>: bata o carimbo para lavrar.</p></div>
    </section>
  </div>
  <p class="rodape">Heurística de triagem para engenharia — não substitui parecer jurídico. Servidor local em 127.0.0.1:7430, sem telemetria.</p>
</div>
<script>
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"]/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function classeFamilia(f){ return f==='permissiva'?'permissiva':f==='copyleft fraco'?'fraco':f==='copyleft forte'?'forte':'desconhecida'; }
function mostrar(r){
  const v = $('veredito'); v.style.display='block';
  v.textContent = r.veredito + ' · nota ' + r.nota + '/100';
  v.className = r.conflitos.length ? 'ruim' : (r.avisos.length ? 'medio' : 'bom');
  let h = '<p class="resumo"><b>' + esc(r.projeto) + '</b> (' + esc(r.licenca_projeto) + ', distribuição ' + esc(r.distribuicao) + '): '
    + r.total + ' dependências — ' + r.permissivas + ' permissivas, ' + r.copyleft_fraco + ' copyleft fraco, '
    + r.copyleft_forte + ' copyleft forte, ' + r.desconhecidas + ' desconhecidas. Profundidade máx. do grafo: ' + r.profundidade_max + '.</p>';
  for (const d of r.dependencias){
    h += '<div class="linha-dep"><span>' + esc(d.nome) + ' ' + esc(d.versao) + ' — ' + esc(d.licenca || 'sem licença')
      + ' <small>(' + esc(d.uso) + ', ' + d.transitivas + ' transitivas)</small></span>'
      + '<span class="familia ' + classeFamilia(d.familia) + '">' + esc(d.familia) + '</span></div>';
  }
  for (const c of r.conflitos) h += '<div class="achado"><b>Conflito · ' + esc(c.regra) + '</b><br>' + esc(c.mensagem) + '<br><i>→ ' + esc(c.sugestao) + '</i></div>';
  for (const a of r.avisos) h += '<div class="achado aviso"><b>Aviso · ' + esc(a.regra) + '</b><br>' + esc(a.mensagem) + '<br><i>→ ' + esc(a.sugestao) + '</i></div>';
  for (const c of r.ciclos) h += '<div class="achado aviso"><b>Ciclo</b><br>' + esc(c) + '</div>';
  for (const o of r.orfas) h += '<div class="achado aviso"><b>Referência órfã</b><br>' + esc(o) + '</div>';
  $('resultado').innerHTML = h;
}
async function lavrar(){
  const resp = await fetch('/api/analisar', {method:'POST', headers:{'Content-Type':'application/json'},
    body: JSON.stringify({manifesto: $('manifesto').value})});
  const dados = await resp.json();
  if (!resp.ok){ $('resultado').innerHTML = '<div class="achado"><b>Não lavrado</b><br>' + esc(dados.erro || 'manifesto inválido') + '</div>'; $('veredito').style.display='none'; return; }
  mostrar(dados);
}
$('lavrar').addEventListener('click', lavrar);
$('demo').addEventListener('click', async () => mostrar(await (await fetch('/api/demo')).json()));
lavrar();
</script>
</body>
</html>
"##;
