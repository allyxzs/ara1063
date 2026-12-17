<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1063" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1063" width="120"></p>

# ARA 1063 — Guardião de Mobilidade Urbana

**Risco por corredor e modo — velocidade, conflitos, iluminação e exposição de pedestres — com ações de prevenção, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1063/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1063 protege a mobilidade urbana pela prevenção: para cada corredor (nome, modo, velocidade, conflitos por dia, iluminação, pedestres por hora) calcula um score de risco transparente de 0–100, classifica em baixo / moderado / alto / crítico, encontra o fator dominante, sugere ações de prevenção e ordena os corredores por prioridade.

O score é a soma ponderada de quatro fatores de 0–100:

| Fator | Peso | Score do fator |
|---|---|---|
| Velocidade | 35% | `min(speed_kmh, 80) / 80 × 100` |
| Conflitos | 30% | `min(conflicts_per_day, 20) / 20 × 100` |
| Escuridão | 20% | `100 − lighting_pct` |
| Exposição | 15% | `min(pedestrians_per_hour, 2000) / 2000 × 100` |

Faixas: baixo < 35, moderado 35–54, alto 55–74, crítico ≥ 75. As ações de prevenção seguem o fator dominante (pela contribuição ponderada): velocidade → `reduce_speed`, `signal_timing`, `traffic_calming`; conflitos → `protected_crossing`, `signal_timing`, `separate_modes`; escuridão → `improve_lighting`, `reflective_signage`, `night_audit`; exposição → `protected_crossing`, `widen_sidewalk`, `pedestrian_refuge`. O resumo traz o score médio, quantos corredores estão críticos (e altos-ou-críticos) e o pior corredor.

- Matriz de risco corredor × fator com células de calor (velocidade, conflitos, escuridão, exposição)
- Plano de prevenção por corredor guiado pelo fator dominante
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1063](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1063 demo
./bin/ara1063 demo --lang pt        # en | pt | es
./bin/ara1063 assess exemplo/corredores.json
./bin/ara1063 grafico assets/grafico.svg
./bin/ara1063 serve   # http://127.0.0.1:10630
./bin/ara1063 --version
make check
```

## Demo determinística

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

## Exemplo de entrada

Veja [`exemplo/corredores.json`](exemplo/corredores.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Cada corredor tem `name`, `mode`, `speed_kmh` (0–120), `conflicts_per_day` (0–100), `lighting_pct` (0–100) e `pedestrians_per_hour` (0–10000).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1063","porta":10630}` |
| GET | `/api/demo` | avaliação da demo determinística |
| POST | `/api/assess` | avalia `{"corridors":[...]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

Os testes cobrem o núcleo de score (fatores, pesos, faixas, ações por fator dominante, validação), o parsing JSON, o gráfico determinístico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Roda só em `127.0.0.1:10630`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local de prevenção a partir de dados que você fornece, com pesos transparentes. **Não** substitui órgãos oficiais de trânsito, auditorias de segurança viária nem a defesa civil, e não é previsão de acidentes. Em emergência, siga as orientações oficiais.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
