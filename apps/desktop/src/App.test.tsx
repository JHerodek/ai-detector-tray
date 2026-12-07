import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "./App";

const invokeMock = vi.hoisted(() => vi.fn<(cmd: string, args: unknown) => Promise<unknown>>());

vi.mock("@tauri-apps/api/core", () => ({
  invoke: invokeMock,
}));

function paste(text: string) {
  const box = screen.getByLabelText("Texto para analisar");
  fireEvent.paste(box, { clipboardData: { getData: () => text } });
}

describe("App", () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  afterEach(() => {
    cleanup();
  });

  it("começa no estado vazio com o título", () => {
    render(<App />);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toContain("Detector de IA");
    expect(screen.getByText(/Cole ou arraste um texto/)).toBeTruthy();
  });

  it("colar chama analyze_text e mostra o resultado", async () => {
    invokeMock.mockResolvedValue({
      score: 0.62,
      low: 0.45,
      high: 0.78,
      method: "stub",
      truncated: false,
    });
    render(<App />);

    paste("um texto para analisar");

    expect(await screen.findByText("62% (faixa 45–78%) · estimativa")).toBeTruthy();
    expect(invokeMock).toHaveBeenCalledWith("analyze_text", { text: "um texto para analisar" });
  });

  it("mostra o estado analisando enquanto espera", async () => {
    let resolve: (value: unknown) => void = () => undefined;
    invokeMock.mockReturnValue(new Promise((done) => (resolve = done)));
    render(<App />);

    paste("texto");

    expect(await screen.findByRole("status")).toBeTruthy();
    resolve({ score: 0.1, low: 0, high: 0.25, method: "model", truncated: false });
    await waitFor(() => expect(screen.queryByRole("status")).toBeNull());
  });

  it("mostra o aviso de truncamento vindo do comando", async () => {
    invokeMock.mockResolvedValue({
      score: 0.5,
      low: 0.35,
      high: 0.65,
      method: "model",
      truncated: true,
    });
    render(<App />);

    paste("x".repeat(10));

    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.getByRole("alert").textContent).toContain("só o início foi analisado");
  });

  it("mostra o erro devolvido pelo comando", async () => {
    invokeMock.mockRejectedValue("timeout");
    render(<App />);

    paste("texto");

    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.getByRole("alert").textContent).toBe("O serviço demorou demais para responder.");
  });

  it("erro desconhecido vira falha de serviço", async () => {
    invokeMock.mockRejectedValue(new Error("qualquer coisa"));
    render(<App />);

    paste("texto");

    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.getByRole("alert").textContent).toContain("serviço de análise");
  });

  it("arquivo recusado na entrada mostra o motivo sem chamar o comando", async () => {
    render(<App />);

    const box = screen.getByLabelText("Texto para analisar");
    fireEvent.drop(box, {
      dataTransfer: { files: [new File(["x"], "foto.png", { type: "image/png" })] },
    });

    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.getByRole("alert").textContent).toBe("Use um arquivo .txt.");
    expect(invokeMock).not.toHaveBeenCalled();
  });
});
