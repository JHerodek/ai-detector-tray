import { strings } from "../i18n/pt-BR";

/** Método que produziu a estimativa. Espelha `Method` em `src-tauri/src/api/types.rs`. */
export type Method = keyof typeof strings.result.methods;

/** Resultado enviado pelo comando `analyze_text`. Frações em [0, 1]. Espelha `AnalysisView`. */
export interface AnalysisView {
  score: number;
  low: number;
  high: number;
  method: Method;
  truncated: boolean;
}

/** Motivos de erro: os do comando Rust (`CommandErrorKind`) e os da entrada de arquivo. */
export type ErrorKind = keyof typeof strings.errors;

/** Texto pronto para a tela. `summary` sempre traz a faixa e a palavra "estimativa". */
export interface FormattedResult {
  summary: string;
  methodLabel: string;
  disclaimer: string;
  truncated: boolean;
}

const ERROR_KINDS = Object.keys(strings.errors) as ErrorKind[];

/** Converte uma fração em porcentagem inteira, limitada a 0..100. */
export function toPercent(fraction: number): number {
  return Math.round(Math.min(1, Math.max(0, fraction)) * 100);
}

/** Formata o resultado para a janela. A faixa e "estimativa" são sempre incluídas. */
export function formatResult(view: AnalysisView): FormattedResult {
  return {
    summary: strings.result.summary(
      toPercent(view.score),
      toPercent(view.low),
      toPercent(view.high),
    ),
    methodLabel: strings.result.methods[view.method],
    disclaimer: strings.result.disclaimer,
    truncated: view.truncated,
  };
}

/** Texto de erro para a tela. */
export function formatError(kind: ErrorKind): string {
  return strings.errors[kind];
}

/** Reconhece o `kind` que o Tauri entrega ao rejeitar o comando. Desconhecido vira falha de serviço. */
export function errorKindFrom(error: unknown): ErrorKind {
  return ERROR_KINDS.find((kind) => kind === error) ?? "service_unavailable";
}
