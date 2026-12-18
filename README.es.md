<p align="center"><img src="assets/demo.gif" alt="ARA 1563 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1563 logo" width="120"></p>

# ARA 1563 — Cuaderno de Marcas

**Un tablero de sellos para nombres de marca: notas de búsqueda, lista de registro y alertas de renovación.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1563/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1563 guarda tu cuaderno de marcas: nombres candidatos, clases, productos/servicios, notas de búsqueda, conflictos encontrados y una lista de preparación para el registro (búsqueda exacta, búsqueda de similares, clases definidas, titular definido, espécimen listo, conflictos resueltos). Puntúa la preparación por marca, penaliza conflictos sin resolver, marca renovaciones cercanas y lista los próximos pasos. No busca nada en línea: organiza las notas que traes.

- Tarjetas-sello inclinadas por marca candidata, preparación como sello
- Penalización por conflictos y alertas de ventana de renovación
- Lista de registro con próximos pasos explícitos
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo sin conexión determinista, gráfico SVG del propio código

## Interfaz

![ARA 1563](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1563 demo
./bin/ara1563 assess exemplo/marcas.json
./bin/ara1563 grafico assets/grafico.svg
./bin/ara1563 serve   # http://127.0.0.1:15630
make check
```

## Demo determinista

```text
ARA 1563 — Trademark Notebook (demo, 2026-12-18)
- NOVA LUME                          ready        100%
- VELA NORTE                         ready        100%
- ORBE CAFÉ                          blocked      40%
- MARÉ ALTA                          blocked      0%
4 marks · 2 ready · mean readiness 60% · 3 open conflicts
k_marks: 4
k_ready: 2
k_avg: 60
k_conflicts: 3
```

## Entrada de ejemplo

[`exemplo/marcas.json`](exemplo/marcas.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1563","porta":15630}` — verificación de salud |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/assess` | análisis principal (cuerpo JSON como el ejemplo) |

## Pruebas

```bash
make check
```

Las pruebas cubren el núcleo, errores, gráfico determinista, la página trilingüe (mismo conjunto de claves i18n en EN/PT/ES, selector, preferencia guardada, inglés predeterminado) y los tres README enlazándose.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:15630`, sin red externa, sin CDN, sin telemetría, sin cuenta. Tus datos quedan en tus archivos y en este proceso.

## Límites honestos

Límites jurídicos honestos: cuaderno local de tus propias notas de búsqueda. NO es asesoría jurídica, NO hace búsqueda oficial de marcas, no presenta nada y no sustituye a un abogado/agente de marcas ni al registro oficial (por ejemplo INPI en Brasil, USPTO, EUIPO). La disponibilidad y registrabilidad dependen del examen oficial y de derechos anteriores; verifica en la base oficial y con un profesional calificado antes de invertir en un nombre.

## Licencia

MIT — ver [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
