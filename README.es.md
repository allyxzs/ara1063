<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1063" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1063" width="120"></p>

# ARA 1063 — Guardián de Movilidad Urbana

**Riesgo por corredor y modo — velocidad, conflictos, iluminación y exposición peatonal — con acciones de prevención, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1063/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1063 protege la movilidad urbana mediante la prevención: para cada corredor (nombre, modo, velocidad, conflictos por día, iluminación, peatones por hora) calcula un puntaje de riesgo transparente de 0–100, lo clasifica en bajo / moderado / alto / crítico, encuentra el factor dominante, sugiere acciones de prevención y ordena los corredores por prioridad.

El puntaje es la suma ponderada de cuatro factores de 0–100:

| Factor | Peso | Puntaje del factor |
|---|---|---|
| Velocidad | 35% | `min(speed_kmh, 80) / 80 × 100` |
| Conflictos | 30% | `min(conflicts_per_day, 20) / 20 × 100` |
| Oscuridad | 20% | `100 − lighting_pct` |
| Exposición | 15% | `min(pedestrians_per_hour, 2000) / 2000 × 100` |

Niveles: bajo < 35, moderado 35–54, alto 55–74, crítico ≥ 75. Las acciones de prevención siguen el factor dominante (por contribución ponderada): velocidad → `reduce_speed`, `signal_timing`, `traffic_calming`; conflictos → `protected_crossing`, `signal_timing`, `separate_modes`; oscuridad → `improve_lighting`, `reflective_signage`, `night_audit`; exposición → `protected_crossing`, `widen_sidewalk`, `pedestrian_refuge`. El resumen muestra el puntaje medio, cuántos corredores están críticos (y altos-o-críticos) y el peor corredor.

- Matriz de riesgo corredor × factor con celdas de calor (velocidad, conflictos, oscuridad, exposición)
- Plan de prevención por corredor guiado por el factor dominante
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1063](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1063 demo
./bin/ara1063 demo --lang es        # en | pt | es
./bin/ara1063 assess exemplo/corredores.json
./bin/ara1063 grafico assets/grafico.svg
./bin/ara1063 serve   # http://127.0.0.1:10630
./bin/ara1063 --version
make check
```

## Demo determinista

```text
ARA 1063 — Urban Mobility Guardian (demo, 2026-12-17)
- North Arterial         car        score  77.88 critical speed 78 km/h conflicts 16/day lighting 35% pedestrians 900/h -> reduce_speed, signal_timing, traffic_calming
- Central Avenue         bus        score  70.00 high     speed 62 km/h conflicts 14/day lighting 45% pedestrians 1450/h -> reduce_speed, signal_timing, traffic_calming
- Market Street          mixed      score  69.50 high     speed 48 km/h conflicts 18/day lighting 60% pedestrians 1800/h -> protected_crossing, signal_timing, separate_modes
- Riverside Bike Lane    cycling    score  47.38 moderate speed 32 km/h conflicts 9/day lighting 25% pedestrians 650/h -> improve_lighting, reflective_signage, night_audit
- Hospital Crossing      pedestrian score  46.13 moderate speed 38 km/h conflicts 11/day lighting 80% pedestrians 1200/h -> reduce_speed, signal_timing, traffic_calming
- Quiet School Zone      pedestrian score  20.35 low      speed 24 km/h conflicts 3/day lighting 92% pedestrians 500/h -> reduce_speed, signal_timing, traffic_calming
6 corridors · mean score 55.21 · 1 critical · 3 high/critical · worst North Arterial
```

## Ejemplo de entrada

Mira [`exemplo/corredores.json`](exemplo/corredores.json): datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Cada corredor tiene `name`, `mode`, `speed_kmh` (0–120), `conflicts_per_day` (0–100), `lighting_pct` (0–100) y `pedestrians_per_hour` (0–10000).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1063","porta":10630}` |
| GET | `/api/demo` | evaluación de la demo determinista |
| POST | `/api/assess` | evalúa `{"corridors":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

Las pruebas cubren el núcleo de puntaje (factores, pesos, niveles, acciones por factor dominante, validación), el análisis JSON, el gráfico determinista, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres READMEs.

## Privacidad

Funciona solo en `127.0.0.1:10630`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local de prevención a partir de datos que aportas, con pesos transparentes. **No** sustituye a los organismos oficiales de tránsito, las auditorías de seguridad vial ni a defensa civil, y no es una predicción de accidentes. En una emergencia, sigue las indicaciones oficiales.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
