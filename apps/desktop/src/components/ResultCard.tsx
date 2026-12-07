import { strings } from "../i18n/pt-BR";
import { type AnalysisView, type ErrorKind, formatError, formatResult } from "../lib/formatResult";

/** Estado da área de resultado. */
export type ResultStatus =
  | { kind: "empty" }
  | { kind: "analyzing" }
  | { kind: "result"; view: AnalysisView }
  | { kind: "error"; error: ErrorKind };

interface ResultCardProps {
  status: ResultStatus;
}

export function ResultCard({ status }: ResultCardProps) {
  switch (status.kind) {
    case "empty":
      return <p>{strings.result.empty}</p>;
    case "analyzing":
      return <p role="status">{strings.result.analyzing}</p>;
    case "error":
      return <p role="alert">{formatError(status.error)}</p>;
    case "result":
      return <ResultView view={status.view} />;
  }
}

function ResultView({ view }: { view: AnalysisView }) {
  const result = formatResult(view);
  return (
    <section>
      <p>
        <strong>{result.summary}</strong>
      </p>
      <p>
        {strings.result.methodLabel}: {result.methodLabel}
      </p>
      <p>{result.disclaimer}</p>
      {result.truncated && <p role="alert">{strings.result.truncated}</p>}
    </section>
  );
}
