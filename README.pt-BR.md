<p align="center"><img src="assets/demo.gif" alt="ARA 1447 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1447 logo" width="120"></p>

# ARA 1447 — Solar System Scale Model

**Um Sistema Solar em escala real para caminhar: escolha o tamanho do Sol e receba o tamanho e a distância de cada planeta.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1447/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1447 monta modelos do Sistema Solar em escala verdadeira para salas de aula e pátios. Escolha o diâmetro do Sol no modelo (ou uma escala) e ele calcula o diâmetro de cada planeta, a distância até o Sol em metros, a caminhada entre vizinhos e se o modelo inteiro cabe no seu campo ou corredor.

- Régua de caminhada com marcadores nas distâncias relativas reais
- Tamanhos em mm/cm, distâncias em m/km, caminhadas entre vizinhos
- Verificação de cabimento no comprimento disponível
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico do próprio código

## Interface

![ARA 1447](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem crates externas. Rust, só biblioteca padrão (cargo).

```bash
./bin/ara1447 demo
./bin/ara1447 model exemplo/classroom.json
./bin/ara1447 grafico assets/grafico.svg
./bin/ara1447 serve   # http://127.0.0.1:14470
make check
```

## Demo determinística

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

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados de referência fixos (2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1447","porta":14470}` — verificação de saúde |
| GET | `/api/demo` | dados da demo determinística |
| POST | `/api/model` | comando principal (JSON entra, JSON sai) |

## Testes

```bash
make check
```

Os testes cobrem o núcleo, a CLI/API e a regra trilíngue (dicionários EN/PT/ES com as mesmas chaves, seletor de idioma, três READMEs linkados).

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:14470`, sem rede externa, sem CDN e sem telemetria. Só biblioteca padrão, zero dependências.

## Limites honestos

As distâncias usam raios orbitais médios (semieixos maiores) e os diâmetros são valores médios; as posições reais mudam todo dia e as órbitas são elípticas. O modelo é material didático, não uma efeméride.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
