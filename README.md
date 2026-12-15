# timetabling

Explorador web de la estructura temporal de una jornada y base de un modelo
institucional para planificación académica y análisis de capacidad.

- Backend: Rust + Axum.
- Core: `temporal`, `institution`, `assignment`, `evaluation`.
- Frontend: React + Vite + TypeScript.

El modelo de dominio está documentado en
[`docs/domain-spec.md`](docs/domain-spec.md). Es un modelo **paramétrico**:
se construye desde biblioteca (constructores y `Institution::builder`) o
mediante parámetros de API/UI, sin importación de archivos. Incluye entidades
institucionales (áreas, materias, cohortes, grupos, secciones, docentes y
espacios), calendario semanal con bloques reservados, excepciones por sección,
reglas duras de validación y una capa de evaluación con carga docente,
utilización, cobertura de demanda y cota orientativa de capacidad.

Los horarios en `docs/as-is/` son únicamente material de análisis de
referencia; no forman parte del runtime ni de la entrada del sistema.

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
cd web
pnpm build
cd ..
cargo run --release
```

Axum sirve `web/dist` y la API en `/api/v1` en `http://127.0.0.1:3000`.

## Comandos

El Makefile es intencionalmente mínimo:

```bash
make help       # lista los comandos
make install    # instala dependencias del frontend
make dev        # levanta backend y frontend
make backend    # solo Axum
make frontend   # solo Vite
make build      # build frontend + Rust release
```

Tests y limpieza se ejecutan directamente:

```bash
cargo test
cd web && pnpm check
```

```bash
cargo clean
rm -rf web/dist
```

## API

```http
GET  /api/v1/health
GET  /api/v1/presets
POST /api/v1/grid
```

`GET /api/v1/presets` devuelve los presets compartidos por la UI y el backend
(`ULSA 2026`, `ULSA 2027`).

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
