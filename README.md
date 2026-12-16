# ARA 743 — Análise de Licenças

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo ARA 743">

**Licenças das dependências claras e compatíveis — cada pacote lavrado no livro de tombo do cartório, com carimbo de registro ou de recusa, sem nada sair da máquina.**

O ARA 743 lê um manifesto JSON das suas dependências, classifica cada licença (permissiva, copyleft fraco, copyleft forte ou desconhecida), monta o grafo de dependências e aponta conflitos antes que eles virem problema de distribuição: GPL em produção num projeto MIT, cláusula de rede da AGPL, pacote sem licença declarada, obrigações do copyleft fraco. É uma ferramenta local e determinística (regras explícitas, sem IA e sem nuvem): o mesmo manifesto sempre produz o mesmo relatório, com nota 0–100 e veredito de registro.

> ⚠️ **Ressalva honesta:** isto é uma heurística de triagem para engenharia, **não é parecer jurídico** e não substitui um advogado. Use para achar o que merece revisão humana.

![print do cartório de registro](assets/print.png)

## O que ele confere

| Regra | Severidade | O que procura |
|---|---|---|
| `copyleft-forte-em-projeto-permissivo` | conflito | GPL/SSPL em produção com projeto permissivo ou proprietário distribuído |
| `agpl-clausula-de-rede` | conflito | AGPL em produção: oferecer pela rede já dispara a obrigação |
| `licenca-desconhecida` | conflito (produção) | licença vazia ou não reconhecida = "todos os direitos reservados" |
| `copyleft-fraco-obrigacoes` | aviso | MPL/LGPL/EPL: convive, mas mantém licença, avisos e fonte do componente |
| `copyleft-so-desenvolvimento` | aviso | copyleft forte fora do artefato distribuído (só dev/teste) |
| `gpl2-x-apache2` | aviso | GPL-2.0-only + Apache-2.0 em produção (incompatibilidade clássica) |
| ciclos e órfãs | aviso | ciclo no grafo ou `depende_de` apontando para fora do manifesto |

Expressões SPDX simples são entendidas com parênteses: `MIT OR Apache-2.0` vale pela opção mais permissiva; `MIT AND GPL-3.0-only`, pela mais restritiva. O relatório também traz, por pacote, quantas dependências transitivas ele arrasta, e a profundidade máxima do grafo.

Nota: 100 − 18 por conflito de copyleft − 12 por licença desconhecida − 5 por aviso − 8 por ciclo − 3 por referência órfã.

## Exemplo real (demo)

`./bin/ara743 demo` lavra o manifesto fictício `exemplo/dependencias.json` (projeto MIT, 10 dependências):

```text
Livro de tombo de vitrine-exemplo (licença do projeto: MIT, distribuição: binario)
10 dependência(s): 5 permissiva(s), 1 copyleft fraco, 3 copyleft forte, 1 desconhecida(s) · profundidade máx. 2
Nota 42/100 — não registrar — resolver conflitos
  [permissiva] http-cliente 1.4.0 — MIT (permissiva, uso producao, 3 transitiva(s))
  [copyleft fraco] banco-embarcado 5.2.0 — MPL-2.0 (copyleft fraco, uso producao, 1 transitiva(s))
  [copyleft forte] relatorios-pdf 1.0.7 — GPL-3.0-only (copyleft forte, uso producao, 1 transitiva(s))
  [copyleft forte] servidor-rede 0.8.0 — AGPL-3.0-only (copyleft forte, uso producao, 0 transitiva(s))
  [desconhecida] plugin-misterioso 0.1.0 — sem licença (desconhecida, uso producao, 0 transitiva(s))
  ✗ CONFLITO [copyleft-forte-em-projeto-permissivo] relatorios-pdf (GPL-3.0-only) …
  ✗ CONFLITO [agpl-clausula-de-rede] servidor-rede (AGPL-3.0-only) …
  ✗ CONFLITO [licenca-desconhecida] plugin-misterioso 0.1.0 sem licença reconhecida …
  ! aviso [copyleft-fraco-obrigacoes] banco-embarcado (MPL-2.0) …
  ! aviso [copyleft-so-desenvolvimento] testes-e2e (GPL-2.0-only) …
```

![gráfico do livro de tombo](assets/grafico.svg)

## Como rodar (CLI)

Requer Rust (cargo) — só biblioteca padrão, nenhuma crate externa. O lançador compila na primeira chamada.

```bash
./bin/ara743 demo                              # lavratura determinística de exemplo
./bin/ara743 analisar exemplo/dependencias.json  # exit 1 se houver conflito
./bin/ara743 analisar meu-manifesto.json --json  # relatório em JSON (CI/scripts)
./bin/ara743 grafico assets/grafico.svg        # regenera o gráfico (determinístico)
./bin/ara743 serve                             # cartório web local
./bin/ara743 --version
```

Formato do manifesto:

```json
{"projeto": "meu-app", "licenca_projeto": "MIT", "distribuicao": "binario",
 "dependencias": [
   {"nome": "http-cliente", "versao": "1.4.0", "licenca": "MIT",
    "uso": "producao", "depende_de": ["tls-nativo"]}]}
```

`uso` aceita `producao` (padrão), `desenvolvimento`, `teste` ou `build`.

## Interface web

`./bin/ara743 serve` abre o **balcão do cartório** em <http://127.0.0.1:7430>: livro de tombo de capa dura aberto sobre a madeira, margem vermelha, selo dourado e o carimbo do veredito batido na página da direita. Cole outro manifesto no termo de apresentação para lavrar na hora.

API JSON (só localhost):

- `GET /api/health` → `{"ok":true,"agente":"ara743","porta":7430}`
- `GET /api/demo` → relatório da demo
- `POST /api/analisar` com `{"manifesto":"..."}` (ou o manifesto puro no corpo) → relatório completo

## Testes

```bash
make test    # cargo test (classificação, expressões, grafo, demo, gráfico, servidor)
make check   # testes + gráfico byte a byte + demo
```

## Privacidade

Tudo roda localmente: sem rede externa, sem CDN, sem telemetria, sem dependências além da stdlib do Rust. O servidor escuta só em `127.0.0.1:7430`. O manifesto das suas dependências nunca sai da sua máquina.

## Licença

MIT © 2026 allyxzs. Família ARA 7xx — Engenharia & Qualidade.
