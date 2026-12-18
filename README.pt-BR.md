<p align="center"><img src="assets/demo.gif" alt="ARA 1563 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1563 logo" width="120"></p>

# ARA 1563 — Caderno de Marcas

**Um quadro de carimbos para nomes de marca: notas de busca, checklist de registro e alertas de renovação.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1563/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1563 guarda seu caderno de marcas: nomes candidatos, classes, produtos/serviços, notas de busca, conflitos encontrados e um checklist de prontidão para registro (busca exata, busca por semelhantes, classes definidas, titular definido, espécime pronto, conflitos resolvidos). Ele pontua a prontidão por marca, penaliza conflitos não resolvidos, sinaliza renovações próximas e lista os próximos passos. Ele não busca nada online — organiza as notas que você traz.

- Cartões-carimbo inclinados por marca candidata, prontidão como carimbo
- Penalidade por conflitos e alertas de janela de renovação
- Checklist de registro com próximos passos explícitos
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código

## Interface

![ARA 1563](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1563 demo
./bin/ara1563 assess exemplo/marcas.json
./bin/ara1563 grafico assets/grafico.svg
./bin/ara1563 serve   # http://127.0.0.1:15630
make check
```

## Demo determinística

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

## Entrada de exemplo

[`exemplo/marcas.json`](exemplo/marcas.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1563","porta":15630}` — verificação de saúde |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/assess` | análise principal (corpo JSON como o exemplo) |

## Testes

```bash
make check
```

Os testes cobrem o núcleo, erros, gráfico determinístico, a página trilíngue (mesmo conjunto de chaves i18n em EN/PT/ES, seletor, preferência salva, inglês padrão) e os três READMEs se linkando.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:15630`, sem rede externa, sem CDN, sem telemetria, sem conta. Seus dados ficam nos seus arquivos e neste processo.

## Limites honestos

Limites jurídicos honestos: caderno local das suas próprias notas de busca. NÃO é consultoria jurídica, NÃO faz busca oficial de marcas, não protocola nada e não substitui advogado/agente de marcas nem o registro oficial (por exemplo INPI no Brasil, USPTO, EUIPO). Disponibilidade e registrabilidade dependem de exame oficial e direitos anteriores; verifique na base oficial e com profissional qualificado antes de investir num nome.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
