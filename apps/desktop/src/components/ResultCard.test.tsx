import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ResultCard } from "./ResultCard";

describe("ResultCard", () => {
  afterEach(() => {
    cleanup();
  });

  it("estado vazio pede um texto", () => {
    render(<ResultCard status={{ kind: "empty" }} />);
    expect(screen.getByText(/Cole ou arraste um texto/)).toBeTruthy();
  });

  it("estado analisando mostra o status", () => {
    render(<ResultCard status={{ kind: "analyzing" }} />);
    expect(screen.getByRole("status").textContent).toContain("Analisando");
  });

  it("estado resultado mostra porcentagem, faixa, método e estimativa", () => {
    render(
      <ResultCard
        status={{
          kind: "result",
          view: { score: 0.62, low: 0.45, high: 0.78, method: "stub", truncated: false },
        }}
      />,
    );
    expect(screen.getByText("62% (faixa 45–78%) · estimativa")).toBeTruthy();
    expect(screen.getByText(/teste \(stub\)/)).toBeTruthy();
    expect(screen.getByText(/Estimativa de probabilidade/)).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("avisa quando o texto foi truncado", () => {
    render(
      <ResultCard
        status={{
          kind: "result",
          view: { score: 0.5, low: 0.35, high: 0.65, method: "model", truncated: true },
        }}
      />,
    );
    expect(screen.getByRole("alert").textContent).toContain("50.000 caracteres");
  });

  it("estado erro mostra o motivo em pt-BR", () => {
    render(<ResultCard status={{ kind: "error", error: "unsupported_language" }} />);
    expect(screen.getByRole("alert").textContent).toBe("O idioma do texto não é suportado.");
  });
});
