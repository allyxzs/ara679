# ARA 679 · Auditor de Automações

![Demo do ARA 679: lançamentos sendo escritos no livro de auditoria até o selo de cera ÍNTEGRO carimbar a página](assets/demo.gif)

<p align="center"><img src="assets/logo.svg" width="150" alt="Logo do ARA 679: livro-razão aberto com óculos redondos e selo de cera vermelho"></p>

> **Quem fez o quê, quando e por qual regra — e ninguém reescreve o passado sem deixar rastro.**

O ARA 679 é o auditor das suas automações: cada ação de um robô, script ou
regra automática vira um lançamento numa trilha local, selado com um hash
SHA-256 encadeado ao lançamento anterior. Se alguém (ou algum programa)
alterar um registro antigo, a cadeia quebra exatamente naquele ponto — e o
auditor aponta o primeiro registro quebrado. Tudo roda na sua máquina, em
Rust só com a biblioteca padrão, sem crates externas e sem rede externa.

## O que ele faz

- **Trilha de auditoria local** em JSONL: cada registro guarda `quando`,
  `quem` (ator), `acao` (o quê), `alvo`, `regra` (por qual regra a
  automação agiu) e `resultado`.
- **Hash encadeado**: o selo de cada registro é
  `SHA-256(anterior|quando|quem|acao|alvo|regra|resultado)`, com o SHA-256
  implementado do zero neste repositório e testado contra os vetores
  públicos do FIPS 180-4. O primeiro registro aponta para o "gênesis"
  (64 zeros).
- **Verificação de adulteração**: recalcula a cadeia inteira e aponta o
  primeiro registro cujo `anterior` ou `hash` não confere — conteúdo
  editado, registro removido do meio ou elo trocado aparecem na hora.
- **Consultas quem/quê/quando/regra** com filtros combináveis
  (`--quem`, `--acao`, `--alvo`, `--regra`, `--resultado`, `--desde`,
  `--ate`).
- **Relatório resumido**: contagens por ator, ação, regra e resultado,
  período coberto e integridade da cadeia.
- **Segredos mascarados** antes de qualquer saída — e antes de selar:
  `token=••••`, `Bearer ••••`, senhas, e-mails e sequências longas de
  dígitos nunca aparecem na trilha.
- **Interface-objeto**: um livro de auditoria contábil aberto sobre mesa de
  madeira escura, com páginas pautadas creme, lançamentos em tinta, óculos
  redondos e caneta tinteiro sobre a página, selo de cera **ÍNTEGRO** — ou
  carimbo vermelho **ADULTERADO** quando a cadeia quebra.

## Exemplo conferido (demo)

A demo é determinística e offline: uma manhã fictícia de automações em
15/12/2026, com 8 lançamentos (`robo-backup`, `organizador`, `vigia`,
`publicador`). Saída real de `./bin/ara679 demo` (trecho):

```json
{"total": 8, "integro": true, "primeiro_quebrado": null,
 "selos_informados": 8,
 "hash_final": "a53512ee5e0bafd6564115906720b367befdb9b9787e5612a19e96bea685fe8f"}
```

A demo também faz o teste de adulteração: copia a trilha trocando o
resultado do registro 5 de `bloqueado` para `permitido`, mantendo os selos.
O auditor detecta:

```json
{"integro": false, "primeiro_quebrado": 5,
 "motivo": "registro 5: hash não confere com o conteúdo (conteúdo alterado depois de selado)"}
```

Com o arquivo de exemplo já selado em [`exemplo/trilha.jsonl`](exemplo/trilha.jsonl):

```console
$ ./bin/ara679 verificar exemplo/trilha.jsonl
trilha íntegra: 8 registro(s), 8 selo(s) conferido(s); hash final a53512ee5e0bafd6564115906720b367befdb9b9787e5612a19e96bea685fe8f

$ ./bin/ara679 consultar --quem robo-backup exemplo/trilha.jsonl
1. 2026-12-15T08:00 robo-backup copiar pasta documentos [regra backup-diario] -> ok #259d36afdf
2. 2026-12-15T08:05 robo-backup verificar copia 2026-12-15 [regra backup-diario] -> ok #115e5a2310
6. 2026-12-15T11:00 robo-backup apagar copia antiga 2026-11-15 [regra retencao-30-dias] -> ok #c787efed6d
3 registro(s) na consulta
```

## A interface

![Print do livro de auditoria: resumo do período à esquerda, lançamentos em tinta à direita, óculos, caneta tinteiro e selo de cera ÍNTEGRO](assets/print.png)

![Gráfico de registros por regra gerado pelo próprio ARA 679](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Nenhuma crate é baixada.

```bash
make demo        # demonstração offline (trilha íntegra + adulteração detectada)
make serve       # livro de auditoria em http://127.0.0.1:6790
make test        # testes
make check       # testes + gráfico byte a byte + verificar/consultar o exemplo
```

Ou direto pelo lançador:

```bash
./bin/ara679 demo
./bin/ara679 verificar exemplo/trilha.jsonl
./bin/ara679 consultar --regra organizar-downloads exemplo/trilha.jsonl
./bin/ara679 consultar --desde 2026-12-15T10:00 --ate 2026-12-15T11:30 exemplo/trilha.jsonl
./bin/ara679 relatorio exemplo/trilha.jsonl
./bin/ara679 selar minha-trilha.jsonl > trilha-selada.jsonl
./bin/ara679 grafico assets/grafico.svg
./bin/ara679 serve            # http://127.0.0.1:6790
./bin/ara679 --version
./bin/ara679 --help
```

`verificar` sai com código **1** quando detecta adulteração, então dá para
usar em scripts e CI. Para auditar as suas automações, gere um JSONL com um
registro por linha, sele com `selar`, guarde o arquivo selado e rode
`verificar` quando quiser conferir se o passado continua o mesmo.

Formato de cada registro:

```json
{"quando":"2026-12-15T08:00","quem":"robo-backup","acao":"copiar","alvo":"pasta documentos","regra":"backup-diario","resultado":"ok"}
```

Numa trilha já selada, cada linha ganha também `anterior` e `hash`.

## API local

Servidor só em `127.0.0.1:6790`, sem rede externa:

| Rota | O que devolve |
| --- | --- |
| `GET /` | o livro de auditoria (cole registros e lance no livro) |
| `GET /api/health` | `{"ok":true,"agente":"ara679","porta":6790}` |
| `GET /api/demo` | a demo completa em JSON (cadeia, verificação, relatório e o teste de adulteração) |
| `POST /api/auditar` | recebe registros em JSONL (com ou sem selos) e devolve cadeia selada + verificação + relatório |

Na página, colar registros e clicar em **Lançar no livro** preenche as
linhas do livro-razão, atualiza o resumo do período e troca o selo de cera
pelo carimbo **ADULTERADO** se a cadeia quebrar; os filtros por quem/regra
funcionam sobre os lançamentos exibidos.

## Testes

```bash
make test    # ou: cargo test
```

14 testes de integração cobrindo: vetores conhecidos do SHA-256 (incl. o de
1 milhão de `a`), encadeamento elo a elo, adulteração detectada no registro
certo (conteúdo, primeiro registro, campo `anterior` e remoção do meio),
consultas com filtros combináveis, relatório e período, mascaramento de
segredos, demo e gráfico determinísticos, CLI (`--version`, `--help`,
`verificar`/`consultar` no exemplo) e o servidor de verdade (health exato,
página, demo, `POST /api/auditar` e erro 400) subindo o binário numa porta
efêmera.

## Privacidade

- 100% local: o servidor escuta só em `127.0.0.1:6790`; demo, testes e CI
  são offline; nada é enviado para a nuvem.
- Sem dependências: só a stdlib do Rust — inclusive o SHA-256 e o parser
  JSON mínimo, escritos neste repositório.
- Segredos são mascarados (`••••`) antes de selar e de exibir, então a
  trilha guardada não vira um cofre de tokens esquecidos.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).

---

Família ARA 6xx — Automação & Integrações. Agente local e privado: seus
dados ficam na sua máquina.
