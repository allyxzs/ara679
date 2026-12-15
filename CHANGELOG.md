# Changelog

## 1.0.0 — 2026-12-15

- Primeira versão do ARA 679 Auditor de Automações: trilha de auditoria
  local em JSONL (quando, quem, ação, alvo, regra, resultado) selada com
  hash SHA-256 encadeado implementado do zero só com a stdlib, consultas
  quem/quê/quando/regra combináveis, verificação de adulteração apontando
  o primeiro registro quebrado, relatório por ator/ação/regra e interface
  web em 127.0.0.1:6790 (livro de auditoria contábil com óculos, caneta
  tinteiro e selo de cera).
- Demo determinística e offline com trilha fictícia íntegra e cópia
  adulterada detectada no registro 5; segredos mascarados antes de selar.
