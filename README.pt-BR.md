# ARA 1927 — Mocktail and Juice Builder

[English](README.md) · **[Português](README.pt-BR.md)** · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1927 logo" width="96">

> Toda a cerimônia da prensa, nada de álcool — equilibrado pelos números.

## O que faz

O Mocktail and Juice Builder conhece uma despensa de sucos, xaropes, refrigerantes e ervas (açúcar, acidez, aroma e kcal por 100 ml) e pontua seu blend: volume total, açúcar estimado, equilíbrio doce–ácido, participação do gás e elevação aromática, com um ajuste concreto quando pende para doce, ácido ou sem graça.

- Catálogo de despensa com 12 ingredientes: açúcar / acidez / aroma / kcal por 100 ml
- Pontuação do blend por equilíbrio doce–ácido, gás e aroma
- Sugestões concretas de ajuste (cítrico, xarope, água com gás, erva)
- Painel, CLI e API JSON local trilíngues EN/PT/ES; zero crates

Demo offline determinística (dados fictícios fixos):

```bash
./bin/ara1927 demo
```

```json
{
  "verdict": "balanced",
  "tip": "serve over plenty of ice with a citrus wheel",
  "score": 88,
  "volumeMl": 335,
  "sugarG": 31.1,
  "sugarPer100ml": 9.3,
  "acidIndex": 4.4,
  "aromaIndex": 5.3,
  "kcal": 134,
  "fizzShare": 29.9,
  "kpis": [
    "88 / 100",
    "31.1 g",
    "335 ml"
  ],
  ...
}
```

Print do painel local:

![print](assets/print.png)

Gráfico gerado pela própria ferramenta (comando `grafico`, reproduzível byte a byte):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1927 --version
./bin/ara1927 demo
./bin/ara1927 build exemplo/blend.json
./bin/ara1927 grafico assets/grafico.svg
./bin/ara1927 serve   # http://127.0.0.1:19270
```

Depois abra o painel, ou chame a API:

```bash
curl http://127.0.0.1:19270/api/health
curl http://127.0.0.1:19270/api/demo
curl -X POST http://127.0.0.1:19270/api/build -H 'content-type: application/json' -d @exemplo/blend.json
```

## API (só local)

- `GET /api/health` → `{"ok":true,"agente":"ara1927","porta":19270}`
- `GET /api/demo` → deterministic demo result
- `POST /api/build` → analysis of the JSON you send (see `exemplo/blend.json`)

## Testes

```bash
make check
```

## Privacidade

Tudo roda na sua máquina, ligado só em `127.0.0.1`. Sem contas, sem telemetria, sem chamadas de rede externa, zero dependências (só biblioteca padrão).

## Limites honestos

Limites honestos: açúcar/acidez/kcal são estimativas grosseiras de catálogo por ingrediente, não rótulos nutricionais — maturação da fruta e marcas variam. Este construtor é sem álcool por desenho; se você adicionar álcool por fora, é por sua conta e valem as regras usuais de responsabilidade. Atenção a alergias (ex.: abacaxi, hortelã) de quem for beber.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
