# timetabling

Explorador web de la estructura temporal de una jornada.

- Backend: Rust + Axum.
- Core: `temporal`, `assignment`, `evaluation`.
- Frontend: React + Vite + TypeScript.

## Desarrollo

Con Make:

```bash
make dev
```

Levanta Axum en `http://127.0.0.1:3000` y Vite en `http://127.0.0.1:5173`.

También se pueden levantar por separado:

```bash
make backend
make frontend
```

O manualmente:

```bash
cargo run
```

```bash
cd web
pnpm install
pnpm dev
```

## Producción

```bash
make serve
```

Equivale a compilar el frontend, compilar el backend en release y servirlo todo desde Axum en `http://127.0.0.1:3000`.

Axum sirve `web/dist` y la API en `/api/v1`.

## Comandos

```bash
make help       # lista los comandos
make test       # tests Rust + chequeo TypeScript
make fmt        # cargo fmt
make clean      # limpia builds
make distclean  # limpia builds y node_modules
```

## API

```http
GET  /api/v1/health
POST /api/v1/grid
```

Ejemplo:

```bash
curl -X POST http://127.0.0.1:3000/api/v1/grid \
  -H 'Content-Type: application/json' \
  -d '{
    "start": "08:00",
    "end": "16:40",
    "periodMinutes": 50,
    "groupSize": 2,
    "lunchPolicy": "always",
    "pauses": [
      { "kind": "break", "minutes": 20 },
      {
        "kind": "eatingBreak",
        "minutes": 80,
        "startWindow": { "earliest": "11:00", "latest": "13:00" }
      },
      { "kind": "break", "minutes": 20 }
    ]
  }'
```
