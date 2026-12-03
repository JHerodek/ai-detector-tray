---
name: review
description: Revisa as mudanças da branch atual (ou do PR indicado) antes de pedir merge. Use quando o usuário pedir revisão de código, de um PR ou "revise antes de eu mergear".
argument-hint: "[número-do-PR]"
---

1. Defina o alvo: se `$ARGUMENTS` tiver um número, use `gh pr diff $ARGUMENTS`; senão, use `git diff origin/main...HEAD`.
2. Rode o lint e os testes das partes afetadas (comandos no `CLAUDE.md`) e anote o resultado real.
3. Delegue em paralelo, passando o diff:
   - `code-reviewer`: sempre;
   - `security-auditor`: se o diff toca rede, autenticação, arquivos do usuário, registro do Windows, CI ou infra;
   - `privacy-reviewer`: se toca o envio ou o processamento de conteúdo do usuário;
   - `ml-eval-reviewer`: se toca `backend/app/detectors/`, calibração ou a exibição do score;
   - `ux-reviewer`: se toca `apps/desktop/src/` ou textos da bandeja.
4. Junte os achados, remova duplicatas e ordene por gravidade: bloqueante, importante, sugestão. Cada achado traz `arquivo:linha`, o problema e a correção proposta.
5. Não edite código. Termine com o veredito: "pronto para merge" ou "precisa de ajustes".
