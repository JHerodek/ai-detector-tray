---
name: fix-issue
description: Corrige uma issue do GitHub do início ao PR. Use quando o usuário pedir para resolver, corrigir ou trabalhar numa issue pelo número.
argument-hint: "<número-da-issue>"
---

1. Leia a issue: `gh issue view $ARGUMENTS --comments`. Se faltar informação para reproduzir, pergunte ao usuário antes de codar.
2. Crie a branch `fix/issue-$ARGUMENTS-<descricao-curta>` a partir de `origin/main` atualizado.
3. Reproduza o problema com um teste que falha (rules em `.claude/rules/testing.md`).
4. Corrija com a menor mudança que faz o teste passar. Não refatore fora do escopo.
5. Rode o lint e os testes das partes afetadas; tudo precisa passar.
6. Commit em Conventional Commits (`fix(<escopo>): <descrição> (#$ARGUMENTS)`), push da branch e `gh pr create` com `Closes #$ARGUMENTS` no corpo, a causa, a correção e como verificar.
7. Nunca faça merge, force push ou push na `main`.
