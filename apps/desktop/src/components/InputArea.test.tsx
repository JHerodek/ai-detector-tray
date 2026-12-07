import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { InputArea, MAX_TXT_BYTES } from "./InputArea";

function renderArea(disabled = false) {
  const onText = vi.fn<(text: string) => void>();
  const onRejected = vi.fn<(error: string) => void>();
  render(<InputArea disabled={disabled} onText={onText} onRejected={onRejected} />);
  return { box: screen.getByLabelText("Texto para analisar"), onText, onRejected };
}

function txtFile(content: string, name = "texto.txt"): File {
  return new File([content], name, { type: "text/plain" });
}

describe("InputArea", () => {
  afterEach(() => {
    cleanup();
  });

  it("colar envia o texto e não o deixa na caixa", () => {
    const { box, onText } = renderArea();
    const notCancelled = fireEvent.paste(box, {
      clipboardData: { getData: () => "um texto colado" },
    });
    expect(onText).toHaveBeenCalledWith("um texto colado");
    expect(notCancelled).toBe(false);
  });

  it("ignora colagem enquanto analisa", () => {
    const { box, onText } = renderArea(true);
    fireEvent.paste(box, { clipboardData: { getData: () => "x" } });
    expect(onText).not.toHaveBeenCalled();
  });

  it("soltar um .txt lê o arquivo e envia o conteúdo", async () => {
    const { box, onText } = renderArea();
    fireEvent.drop(box, { dataTransfer: { files: [txtFile("conteúdo do arquivo")] } });
    await waitFor(() => expect(onText).toHaveBeenCalledWith("conteúdo do arquivo"));
  });

  it("recusa arquivo que não é .txt", () => {
    const { box, onText, onRejected } = renderArea();
    fireEvent.drop(box, { dataTransfer: { files: [txtFile("x", "foto.png")] } });
    expect(onRejected).toHaveBeenCalledWith("file_not_txt");
    expect(onText).not.toHaveBeenCalled();
  });

  it("recusa .txt acima de 1 MB", () => {
    const { box, onText, onRejected } = renderArea();
    const grande = txtFile("x", "grande.txt");
    Object.defineProperty(grande, "size", { value: MAX_TXT_BYTES + 1 });
    fireEvent.drop(box, { dataTransfer: { files: [grande] } });
    expect(onRejected).toHaveBeenCalledWith("file_too_large");
    expect(onText).not.toHaveBeenCalled();
  });

  it("informa erro de leitura quando o arquivo não pode ser lido", async () => {
    const { box, onRejected } = renderArea();
    const quebrado = txtFile("x");
    Object.defineProperty(quebrado, "text", { value: () => Promise.reject(new Error("io")) });
    fireEvent.drop(box, { dataTransfer: { files: [quebrado] } });
    await waitFor(() => expect(onRejected).toHaveBeenCalledWith("file_read_error"));
  });

  it("soltar sem arquivo não faz nada", () => {
    const { box, onText, onRejected } = renderArea();
    fireEvent.drop(box, { dataTransfer: { files: [] } });
    expect(onText).not.toHaveBeenCalled();
    expect(onRejected).not.toHaveBeenCalled();
  });

  it("ignora soltar enquanto analisa", () => {
    const { box, onText, onRejected } = renderArea(true);
    fireEvent.drop(box, { dataTransfer: { files: [txtFile("x")] } });
    expect(onText).not.toHaveBeenCalled();
    expect(onRejected).not.toHaveBeenCalled();
  });

  it("arrastar sobre a caixa marca o estado de arrastar", () => {
    const { box } = renderArea();
    fireEvent.dragOver(box);
    expect(box.getAttribute("data-dragging")).toBe("true");
    fireEvent.dragLeave(box);
    expect(box.getAttribute("data-dragging")).toBe("false");
  });
});
