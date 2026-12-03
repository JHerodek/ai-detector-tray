#!/usr/bin/env bash
# PreToolUse hook for Bash: blocks dangerous commands before they run.
#
# IMPORTANT: text-pattern filtering is a safety net, NOT a security boundary.
# A determined or creative command can bypass it. The real barriers are the
# "deny" permissions in .claude/settings.json and minimally scoped credentials
# (GitHub token without admin/merge rights, no AWS keys on the dev machine).
#
# Input: hook JSON on stdin; the command is at .tool_input.command.
# Output: exit 2 + reason on stderr blocks the call; exit 0 lets normal
# permission rules decide.

set -u

input="$(cat)"

extract_command() {
  if command -v jq >/dev/null 2>&1; then
    printf '%s' "$input" | jq -r '.tool_input.command // empty'
  elif command -v node >/dev/null 2>&1; then
    printf '%s' "$input" | node -e '
      let d = "";
      process.stdin.on("data", c => d += c);
      process.stdin.on("end", () => {
        try { process.stdout.write((JSON.parse(d).tool_input || {}).command || ""); }
        catch { process.exit(3); }
      });'
  elif command -v python3 >/dev/null 2>&1; then
    printf '%s' "$input" | python3 -c 'import sys, json; print(json.load(sys.stdin).get("tool_input", {}).get("command", ""), end="")'
  else
    return 3
  fi
}

if ! cmd="$(extract_command)"; then
  echo "validate-bash: could not parse hook input (need jq, node or python3). Blocking to be safe." >&2
  exit 2
fi

[ -z "$cmd" ] && exit 0

block() {
  echo "Blocked by .claude/hooks/validate-bash.sh: $1" >&2
  echo "Command: $cmd" >&2
  exit 2
}

# Normalize whitespace for matching.
norm="$(printf '%s' "$cmd" | tr '\n\t' '  ' | tr -s ' ')"

# 1. Force push (any form).
if printf '%s' "$norm" | grep -Eq '(^|[;&|( ])git( +-[^ ]+)* +push( |$)'; then
  if printf '%s' "$norm" | grep -Eq 'git( +-[^ ]+)* +push.*( --force([= ]|$)| --force-with-lease| --force-if-includes| -[a-zA-Z]*f[a-zA-Z]*( |$)| \+[^ ]+)'; then
    block "force push is forbidden. Push the task branch normally."
  fi
  # 2. Push to main/master (explicit refspec or HEAD:main).
  if printf '%s' "$norm" | grep -Eq 'git( +-[^ ]+)* +push( +[^;&|]*)? +([^ ;&|]*:)?(refs/heads/)?(main|master)( |$|;|&|\|)'; then
    block "pushing to main/master is forbidden. Push the task branch and open a PR."
  fi
  # 3. Bare 'git push' while on main/master.
  current_branch="$(git -C "${CLAUDE_PROJECT_DIR:-.}" rev-parse --abbrev-ref HEAD 2>/dev/null || true)"
  if [ "$current_branch" = "main" ] || [ "$current_branch" = "master" ]; then
    block "you are on '$current_branch'; create a task branch before pushing."
  fi
fi

# 4. Merging PRs.
if printf '%s' "$norm" | grep -Eq '(^|[;&|( ])gh +pr +merge( |$)'; then
  block "merging PRs is done by the human, never by Claude."
fi
if printf '%s' "$norm" | grep -Eq '(^|[;&|( ])gh +api .*pulls/[0-9]+/merge'; then
  block "merging PRs via the API is forbidden."
fi

# 5. Deploys (only CI deploys, after merge).
if printf '%s' "$norm" | grep -Eq '(^|[;&|( ])(terraform|tofu) +(apply|destroy)( |$)'; then
  block "infrastructure apply/destroy is done only by CI."
fi
if printf '%s' "$norm" | grep -Eq '(^|[;&|( ])(npx +)?(cdk|sam) +(deploy|destroy)( |$)'; then
  block "deploys are done only by CI."
fi
if printf '%s' "$norm" | grep -Eq '(^|[;&|( ])aws +(cloudformation +(deploy|delete-stack)|ecs +update-service|sagemaker +(create|update)-endpoint)'; then
  block "AWS deploy commands are done only by CI."
fi

exit 0
