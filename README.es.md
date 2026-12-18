<p align="center"><img src="assets/demo.gif" alt="ARA 1447 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1447 logo" width="120"></p>

# ARA 1447 — Solar System Scale Model

**Un Sistema Solar a escala real para caminar: elige el tamaño del Sol y obtén el tamaño y la distancia de cada planeta.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1447/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1447 construye modelos del Sistema Solar a escala verdadera para aulas y patios. Elige el diámetro del Sol en el modelo (o una escala) y calcula el diámetro de cada planeta, su distancia al Sol en metros, la caminata entre vecinos y si todo el modelo cabe en tu campo o pasillo.

- Regla de caminata con marcadores en distancias relativas reales
- Tamaños en mm/cm, distancias en m/km, caminatas entre vecinos
- Comprobación de cabida en la longitud disponible
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico del propio código

## Interfaz

![ARA 1447](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Sin crates externas. Rust, solo biblioteca estándar (cargo).

```bash
./bin/ara1447 demo
./bin/ara1447 model exemplo/classroom.json
./bin/ara1447 grafico assets/grafico.svg
./bin/ara1447 serve   # http://127.0.0.1:14470
make check
```

## Demo determinista

```text
ARA 1447 — Solar System Scale Model (demo, 2026-12-18)
Sun ball 100 cm · scale 1 : 1.393e9
- Mercury  diameter   0.35 cm  distance     41.6 m  walk     41.6 m
- Venus    diameter   0.87 cm  distance     77.7 m  walk     36.1 m
- Earth    diameter   0.91 cm  distance    107.4 m  walk     29.8 m
- Mars     diameter   0.49 cm  distance    163.7 m  walk     56.3 m
- Jupiter  diameter  10.04 cm  distance    558.9 m  walk    395.2 m
- Saturn   diameter   8.36 cm  distance   1024.4 m  walk    465.5 m
- Uranus   diameter   3.64 cm  distance   2061.3 m  walk   1036.9 m
- Neptune  diameter   3.54 cm  distance   3230.0 m  walk   1168.7 m
total walk to Neptune 3230.0 m · fits 4000 m field: true
```

## Ejemplo de entrada

Ver [`exemplo/`](exemplo/) — datos de referencia fijos (2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1447","porta":14470}` — comprobación de salud |
| GET | `/api/demo` | datos de la demo determinista |
| POST | `/api/model` | comando principal (JSON entra, JSON sale) |

## Pruebas

```bash
make check
```

Las pruebas cubren el núcleo, la CLI/API y la regla trilingüe (diccionarios EN/PT/ES con las mismas claves, selector de idioma, tres README enlazados).

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:14470`, sin red externa, sin CDN y sin telemetría. Solo biblioteca estándar, cero dependencias.

## Límites honestos

Las distancias usan radios orbitales medios (semiejes mayores) y los diámetros son valores medios; las posiciones reales cambian a diario y las órbitas son elípticas. El modelo es material didáctico, no una efeméride.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
