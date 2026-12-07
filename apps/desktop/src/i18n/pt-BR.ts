/**
 * Textos da interface em pt-BR. Toda string visível passa por aqui.
 *
 * Regra do projeto: porcentagem nunca aparece sem a faixa e a palavra "estimativa".
 * Os `errors` usam as mesmas chaves do `kind` que o comando Rust devolve.
 */
export const strings = {
  app: {
    title: "Detector de IA (estimativa)",
  },
  input: {
    label: "Texto para analisar",
    placeholder: "Cole um texto aqui (Ctrl+V) ou arraste um arquivo .txt",
    hint: "Até 50.000 caracteres são analisados; textos maiores são cortados.",
  },
  result: {
    empty: "Cole ou arraste um texto para ver a estimativa.",
    analyzing: "Analisando…",
    summary: (score: number, low: number, high: number) =>
      `${score}% (faixa ${low}–${high}%) · estimativa`,
    methodLabel: "Método",
    methods: {
      c2pa: "procedência C2PA",
      model: "modelo",
      "model+translation": "modelo com tradução",
      stub: "teste (stub)",
    },
    disclaimer:
      "Estimativa de probabilidade, não prova. Pode errar, sobretudo em textos curtos ou traduzidos.",
    truncated: "O texto passa de 50.000 caracteres: só o início foi analisado.",
  },
  errors: {
    empty_text: "O texto está vazio.",
    service_unavailable: "O serviço de análise está parado ou não respondeu. Tente de novo.",
    timeout: "O serviço demorou demais para responder.",
    too_large: "O texto é grande demais para o serviço.",
    unsupported_language: "O idioma do texto não é suportado.",
    invalid_response: "O serviço devolveu uma resposta inesperada.",
    file_too_large: "O arquivo passa de 1 MB.",
    file_not_txt: "Use um arquivo .txt.",
    file_read_error: "Não foi possível ler o arquivo.",
  },
} as const;
