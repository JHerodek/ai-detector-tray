import { describe, expect, it } from "vitest";
import { strings } from "../i18n/pt-BR";
import {
  type AnalysisView,
  errorKindFrom,
  formatError,
  formatResult,
  toPercent,
} from "./formatResult";

const base: AnalysisView = {
  score: 0.62,
  low: 0.45,
  high: 0.78,
  method: "model",
  truncated: false,
};

describe("formatResult", () => {
  it("mostra porcentagem, faixa e a palavra estimativa", () => {
    const result = formatResult(base);
    expect(result.summary).toBe("62% (faixa 45–78%) · estimativa");
  });

  it("sempre traz faixa e 'estimativa', em qualquer método", () => {
    const methods: AnalysisView["method"][] = ["c2pa", "model", "model+translation", "stub"];
    for (const method of methods) {
      const { summary } = formatResult({ ...base, method });
      expect(summary).toContain("–");
      expect(summary).toContain("estimativa");
    }
  });

  it("traduz o método e inclui o aviso de estimativa", () => {
    const result = formatResult({ ...base, method: "model+translation" });
    expect(result.methodLabel).toBe("modelo com tradução");
    expect(result.disclaimer).toContain("Estimativa");
  });

  it("repassa o aviso de truncamento", () => {
    expect(formatResult({ ...base, truncated: true }).truncated).toBe(true);
    expect(formatResult(base).truncated).toBe(false);
  });
});

describe("toPercent", () => {
  it("arredonda para o inteiro mais próximo", () => {
    expect(toPercent(0.624)).toBe(62);
    expect(toPercent(0.626)).toBe(63);
  });

  it("limita valores fora de [0, 1]", () => {
    expect(toPercent(-0.1)).toBe(0);
    expect(toPercent(1.2)).toBe(100);
  });
});

describe("errorKindFrom", () => {
  it("reconhece um kind conhecido", () => {
    expect(errorKindFrom("timeout")).toBe("timeout");
  });

  it("trata valor desconhecido como falha de serviço", () => {
    expect(errorKindFrom(new Error("boom"))).toBe("service_unavailable");
    expect(errorKindFrom("qualquer")).toBe("service_unavailable");
  });
});

describe("formatError", () => {
  it("devolve o texto pt-BR do motivo", () => {
    expect(formatError("file_too_large")).toBe(strings.errors.file_too_large);
  });
});
