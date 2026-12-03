---
name: executar-plano
description: Executa o plano de desenvolvimento em docs/PLANO-DESENVOLVIMENTO.md, uma tarefa por vez, abrindo um PR por tarefa e seguindo para a próxima. Use quando o usuário pedir para executar, continuar ou seguir o plano de desenvolvimento.
argument-hint: "[ID-da-tarefa | quantidade]"
disable-model-invocation: true
model: haiku
---

Você executa o plano de desenvolvimento do projeto, uma tarefa por vez, e continua até acabar o limite ou o plano. Siga os passos na ordem. Não improvise arquitetura.

## Parâmetros fixos (não pergunte de novo)

- **Autorização:** pode fazer commit, push da branch da tarefa e abrir o PR.
- **Base da branch:** se a tarefa depende de um PR ainda aberto (não mergeado), crie a branch a partir da branch dessa dependência e abra o PR com `--base <branch-da-dependência>`.
- **Limite:** até o fim do plano. Se `$ARGUMENTS` trouxer um número, esse é o limite de tarefas. Se trouxer um ID (`F1-T03`), execute só essa tarefa.
- **Branch principal:** `main`. **Padrão de branch:** `feat/<ID>-<descricao-curta>` (use `fix/` ou `chore/` quando a tarefa for correção ou manutenção). **Commit:** Conventional Commits, por exemplo `feat(desktop): add tray icon (F1-T03)`.

## Etapa 0: mostrar as tarefas e perguntar ANTES de começar

1. Leia `docs/PLANO-DESENVOLVIMENTO.md` e monte a fila: tarefas `- [ ]` na ordem do plano (fase, depois prioridade P0, P1, P2), com todas as dependências `- [x]` ou na própria fila antes delas. Pule tarefas com `BLOQUEADA`.
2. Mostre no chat uma tabela: ID, descrição, dependências, branch que será criada.
3. Leia cada tarefa da fila e anote toda dúvida: requisito ambíguo, arquivo que não existe, critério de aceite que não dá para rodar, escolha que a tarefa não define.
4. Faça **todas** as perguntas de uma vez com a ferramenta `AskUserQuestion` (até 4 perguntas por chamada; faça mais chamadas se precisar). Cada pergunta cita o ID da tarefa e tem de 2 a 4 opções curtas. A última pergunta é sempre "Posso começar?", com as opções "Sim, executar a fila" e "Ajustar a fila".
5. Só siga para o passo 6 depois do "Sim". Use as respostas como parte da descrição das tarefas.

## Para cada tarefa da fila

6. **Delegue a tarefa ao agente `plan-executor`**, uma de cada vez, nunca em paralelo. Passe: o ID da tarefa, as respostas da Etapa 0 para ela, a branch base e o texto dos passos 7 a 13 abaixo. Espere o resultado antes de seguir.

O `plan-executor` cumpre os passos 7 a 13:

7. **Prepare a branch.** `git status` precisa estar limpo; se não estiver, pare. Rode `git fetch origin`. Se todas as dependências estão mergeadas, crie a branch a partir de `origin/main`. Se alguma dependência tem PR aberto (`gh pr list --head <branch> --state open`), crie a partir da branch dela. Nome: `feat/<ID>-<descricao-curta>`.
8. **Implemente só o que a tarefa descreve**, nos arquivos que ela indica. Siga `.claude/rules/`. Ideia fora do escopo não entra no código: anote em "Sugestões fora do escopo" do plano e siga.
9. **Verifique.** Rode o critério de aceite da tarefa, o lint e os testes da parte afetada (comandos no `CLAUDE.md`). Se falhar, corrija e rode de novo, no máximo 2 tentativas. Se continuar falhando, pare.
10. **Atualize o plano.** Marque a tarefa `- [x]` no mesmo commit da implementação.
11. **Entregue.** `git add` dos arquivos da tarefa, commit no padrão, `git push -u origin <branch>`. Abra o PR com `gh pr create --base <base> --title "<tipo>(<escopo>): <descrição> (<ID>)" --body "<corpo>"`. Corpo: o que mudou, como verificar, resultado dos testes e, se houver, o teste manual no Windows. Se o `gh` falhar (`gh auth status`), informe a branch e o comando que falta, e continue.
12. **Registre.** Uma linha: ID, link do PR, resultado da verificação.
13. **Devolva** ao orquestrador essa linha, ou o motivo da parada.

14. **Continue.** Sem esperar o merge, volte ao passo 6 com a próxima tarefa da fila, até o limite ou até não haver tarefas executáveis.

## Quando parar

Pare e avise quando:
- teste ou lint continuar falhando após 2 tentativas de correção;
- o requisito for ambíguo e não tiver sido respondido na Etapa 0;
- for preciso mexer fora do escopo da tarefa ou depender de uma decisão em aberto (D-xx no plano);
- a tarefa tocar segredo, credencial, AWS real, produção ou release.

Ao parar, relate: tarefas concluídas com seus PRs, a tarefa em que parou e o motivo. Se a tarefa travada bloquear só as dependentes dela, marque-a no plano com `BLOQUEADA: <motivo>`, pule para a próxima tarefa independente e inclua o bloqueio no relatório final.

## Nunca

- Fazer merge, force push, push na `main` ou deploy.
- Marcar uma tarefa como concluída sem a verificação passar.
- Alterar arquivos fora do escopo da tarefa ou caminhos com segredos (`.env*`, certificados, credenciais).
- Pular a ordem de dependências do plano.
- Exibir uma porcentagem sem faixa de incerteza e sem a palavra "estimativa".
