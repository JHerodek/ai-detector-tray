---
name: release-check
description: Confere se o projeto está pronto para gerar o instalador Windows de uma nova versão. Use quando o usuário pedir checklist de release, preparar versão ou "posso lançar a versão X?".
argument-hint: "<versão, ex.: 0.2.0>"
disable-model-invocation: true
---

Esta skill só **confere e prepara**. Não cria tag, release nem upload: isso é feito por você ou pelo CI.

1. Versão `$ARGUMENTS` igual em `apps/desktop/package.json`, `apps/desktop/src-tauri/Cargo.toml` e `apps/desktop/src-tauri/tauri.conf.json`. Se divergir, proponha o diff e peça confirmação.
2. `CHANGELOG.md` tem a seção `$ARGUMENTS` com as mudanças desde a última tag (`git log <última-tag>..HEAD --oneline`).
3. CI verde na `main`: `gh run list --branch main --limit 5`.
4. Lint, testes e cobertura ≥ 80% passam localmente (comandos no `CLAUDE.md`).
5. Nenhum `[PREENCHER]` ou `BLOQUEADA` em tarefas marcadas como incluídas na versão.
6. Licenças dos modelos registradas em `backend/app/detectors/MODELS.md` (não comerciais são aceitas, pois o uso é pessoal; pesos sem licença, não).
7. O instalador é sem assinatura: `docs/INSTALACAO.md` explica o aviso do SmartScreen. O sidecar Python (`scripts/build-service.ps1`) foi gerado na mesma versão.
8. Toda tela e notificação mostra a faixa de incerteza e a palavra "estimativa" (confira com o agente `ux-reviewer`).

Relate cada item como ok, falha ou não verificado, e termine com "pronto para release" ou a lista do que falta.
