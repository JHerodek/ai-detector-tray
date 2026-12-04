import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import App from "./App";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (_cmd: string, args: { name: string }) => `Olá, ${args.name}`),
}));

describe("App", () => {
  afterEach(() => {
    cleanup();
  });

  it("mostra o título inicial", () => {
    render(<App />);

    expect(screen.getByRole("heading", { level: 1 }).textContent).toContain("Welcome");
  });

  it("envia o nome ao comando Tauri e mostra a resposta", async () => {
    render(<App />);

    fireEvent.change(screen.getByPlaceholderText("Enter a name..."), {
      target: { value: "Ana" },
    });
    fireEvent.submit(screen.getByRole("button", { name: "Greet" }).closest("form")!);

    await waitFor(() => expect(screen.getByText("Olá, Ana")).toBeTruthy());
  });
});
