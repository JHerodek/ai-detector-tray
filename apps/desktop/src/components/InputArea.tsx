import { type ClipboardEvent, type DragEvent, useState } from "react";
import { strings } from "../i18n/pt-BR";
import type { ErrorKind } from "../lib/formatResult";

/** Limite de tamanho do arquivo `.txt` (1 MB). */
export const MAX_TXT_BYTES = 1024 * 1024;

interface InputAreaProps {
  disabled: boolean;
  /** Recebe o texto colado ou lido do arquivo. */
  onText: (text: string) => void;
  /** Recebe o motivo quando o arquivo arrastado não pode ser usado. */
  onRejected: (error: ErrorKind) => void;
}

/** Motivo para recusar o arquivo, ou `null` se ele pode ser lido. */
function txtRejection(file: File): ErrorKind | null {
  if (!file.name.toLowerCase().endsWith(".txt")) {
    return "file_not_txt";
  }
  if (file.size > MAX_TXT_BYTES) {
    return "file_too_large";
  }
  return null;
}

export function InputArea({ disabled, onText, onRejected }: InputAreaProps) {
  const [dragging, setDragging] = useState(false);

  function handlePaste(event: ClipboardEvent<HTMLTextAreaElement>) {
    // O texto colado vai para a análise, não para dentro da caixa.
    event.preventDefault();
    if (disabled) {
      return;
    }
    onText(event.clipboardData.getData("text/plain"));
  }

  function handleDragOver(event: DragEvent<HTMLTextAreaElement>) {
    event.preventDefault();
    setDragging(true);
  }

  function handleDrop(event: DragEvent<HTMLTextAreaElement>) {
    event.preventDefault();
    setDragging(false);
    const [file] = Array.from(event.dataTransfer.files);
    if (!file || disabled) {
      return;
    }
    void readTxt(file);
  }

  async function readTxt(file: File) {
    const rejection = txtRejection(file);
    if (rejection) {
      onRejected(rejection);
      return;
    }
    try {
      onText(await file.text());
    } catch {
      onRejected("file_read_error");
    }
  }

  return (
    <div>
      <textarea
        aria-label={strings.input.label}
        placeholder={strings.input.placeholder}
        disabled={disabled}
        data-dragging={dragging}
        onPaste={handlePaste}
        onDragOver={handleDragOver}
        onDragLeave={() => setDragging(false)}
        onDrop={handleDrop}
        rows={6}
        cols={60}
      />
      <p>{strings.input.hint}</p>
    </div>
  );
}
