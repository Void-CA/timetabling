# timetabling

Explorador web de la estructura temporal de una jornada.

- Backend: Rust + Axum.
- Core: `temporal`, `assignment`, `evaluation`.
- Frontend: React + Vite + TypeScript.

## Desarrollo

Backend:

```bash
cargo run
```

Queda en `http://127.0.0.1:3000`.

Frontend:

```bash
cd web
pnpm install
pnpm dev
```

Queda en `http://127.0.0.1:5173` y hace proxy de `/api` al backend.

## Producción

```bash
cd web
pnpm build
cd ..
cargo run --release
```

Axum sirve `web/dist` y la API en `/api/v1`.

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
    "pauses": [
      { "kind": "break", "minutes": 20 },
      { "kind": "eatingBreak", "minutes": 80 },
      { "kind": "break", "minutes": 20 }
    ]
  }'
```
