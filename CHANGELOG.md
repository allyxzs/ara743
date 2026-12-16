# Changelog

## 1.0.0 — 2026-12-16

- Lançamento inicial do ARA 743 · Análise de Licenças (família 7xx,
  Engenharia & Qualidade).
- Classificação de licenças em Rust (só stdlib, nenhuma crate externa):
  permissiva, copyleft fraco, copyleft forte e desconhecida, com
  expressões SPDX simples (`OR` vale pela mais permissiva, `AND` pela
  mais restritiva).
- Grafo de dependências: transitivas por pacote, profundidade máxima,
  ciclos e referências órfãs.
- Regras de triagem: copyleft forte em produção × projeto permissivo,
  cláusula de rede da AGPL, licença desconhecida, obrigações do
  copyleft fraco, copyleft só em desenvolvimento e incompatibilidade
  clássica GPL-2.0-only × Apache-2.0. Nota 0–100 e veredito de registro.
- CLI: `demo`, `analisar <dependencias.json> [--json]`, `grafico`,
  `serve`, `--version`, `--help`. `analisar` sai com código 1 havendo
  conflito.
- Interface web-objeto: balcão de cartório com livro de tombo de capa
  dura, margem vermelha e carimbos em http://127.0.0.1:7430/
  (HTML/CSS/JS inline, sem CDN).
- API JSON local: `GET /api/health`, `GET /api/demo`,
  `POST /api/analisar`.
- `assets/grafico.svg` gerado pelo próprio código, determinístico.
