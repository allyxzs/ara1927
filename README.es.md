# ARA 1927 — Mocktail and Juice Builder

[English](README.md) · [Português](README.pt-BR.md) · **[Español](README.es.md)**

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1927 logo" width="96">

> Toda la ceremonia de la prensa, nada de alcohol — equilibrado por los números.

## Qué hace

Mocktail and Juice Builder conoce una despensa de jugos, jarabes, refrescos y hierbas (azúcar, acidez, aroma y kcal por 100 ml) y puntúa tu mezcla: volumen total, azúcar estimado, equilibrio dulce–ácido, participación del gas y elevación aromática, con un ajuste concreto cuando se inclina a dulce, ácido o plano.

- Catálogo de despensa con 12 ingredientes: azúcar / acidez / aroma / kcal por 100 ml
- Puntuación de la mezcla por equilibrio dulce–ácido, gas y aroma
- Sugerencias concretas de ajuste (cítrico, jarabe, agua con gas, hierba)
- Panel, CLI y API JSON local trilingües EN/PT/ES; cero crates

Demo offline determinista (datos ficticios fijos):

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

Captura del panel local:

![print](assets/print.png)

Gráfico generado por la propia herramienta (comando `grafico`, reproducible byte a byte):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1927 --version
./bin/ara1927 demo
./bin/ara1927 build exemplo/blend.json
./bin/ara1927 grafico assets/grafico.svg
./bin/ara1927 serve   # http://127.0.0.1:19270
```

Luego abre el panel, o llama a la API:

```bash
curl http://127.0.0.1:19270/api/health
curl http://127.0.0.1:19270/api/demo
curl -X POST http://127.0.0.1:19270/api/build -H 'content-type: application/json' -d @exemplo/blend.json
```

## API (solo local)

- `GET /api/health` → `{"ok":true,"agente":"ara1927","porta":19270}`
- `GET /api/demo` → deterministic demo result
- `POST /api/build` → analysis of the JSON you send (see `exemplo/blend.json`)

## Pruebas

```bash
make check
```

## Privacidad

Todo se ejecuta en tu máquina, enlazado solo a `127.0.0.1`. Sin cuentas, sin telemetría, sin llamadas de red externas, cero dependencias (solo biblioteca estándar).

## Límites honestos

Límites honestos: azúcar/acidez/kcal son estimaciones aproximadas de catálogo por ingrediente, no etiquetas nutricionales — la madurez de la fruta y las marcas varían. Este constructor es sin alcohol por diseño; si añades alcohol por fuera, es por tu cuenta y valen las reglas habituales de responsabilidad. Atención a alergias (p. ej. piña, menta) de quien lo beba.

## Licencia

MIT — ver [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
