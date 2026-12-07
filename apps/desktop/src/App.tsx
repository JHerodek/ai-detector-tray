import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { InputArea } from "./components/InputArea";
import { ResultCard, type ResultStatus } from "./components/ResultCard";
import { strings } from "./i18n/pt-BR";
import { type AnalysisView, errorKindFrom } from "./lib/formatResult";
import "./App.css";

function App() {
  const [status, setStatus] = useState<ResultStatus>({ kind: "empty" });

  async function analyze(text: string) {
    setStatus({ kind: "analyzing" });
    try {
      const view = await invoke<AnalysisView>("analyze_text", { text });
      setStatus({ kind: "result", view });
    } catch (error) {
      setStatus({ kind: "error", error: errorKindFrom(error) });
    }
  }

  return (
    <main className="container">
      <h1>{strings.app.title}</h1>
      <InputArea
        disabled={status.kind === "analyzing"}
        onText={(text) => void analyze(text)}
        onRejected={(error) => setStatus({ kind: "error", error })}
      />
      <ResultCard status={status} />
    </main>
  );
}

export default App;
