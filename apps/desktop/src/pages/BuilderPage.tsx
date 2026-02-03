import { useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { MethodContract, ContractField } from "../types/contract";
import type { TestCase, RunResponse } from "../types/run";
import SchemaEditor from "../components/SchemaEditor";
import ReportPage from "./ReportPage";

export default function BuilderPage({
  contract,
  onBack,
}: {
  contract: MethodContract;
  onBack: () => void;
}) {
  const [draft, setDraft] = useState<MethodContract>(contract);
  const [baseUrl, setBaseUrl] = useState<string>(
    contract.servers?.[0] ?? "http://localhost:8080"
  );
  const [cases, setCases] = useState<TestCase[] | null>(null);
  const [report, setReport] = useState<RunResponse | null>(null);
  const [busy, setBusy] = useState(false);

  const serverHint = useMemo(() => {
    if (!draft.servers?.length) return "No servers in spec";
    return draft.servers.join(" , ");
  }, [draft.servers]);

  const updateList = (key: "headers" | "query" | "pathParams", next: ContractField[]) => {
    setDraft({ ...draft, [key]: next });
  };

  const onGenerate = async () => {
    const c = await invoke<TestCase[]>("generate_negative_cases", { contract: draft });
    setCases(c);
  };

  const onRun = async () => {
    if (!cases?.length) return;
    setBusy(true);
    try {
      const resp = await invoke<RunResponse>("run_cases", {
        runReq: {
          baseUrl,
          contract: draft,
          cases,
          concurrency: 8,
          timeoutMs: 8000,
        },
      });
      setReport(resp);
    } finally {
      setBusy(false);
    }
  };

  if (report && cases) {
    return (
      <ReportPage
        cases={cases}
        results={report.results}
        onBack={() => setReport(null)}
      />
    );
  }

  return (
    <div style={{ padding: 16 }}>
      <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
        <button onClick={onBack}>← Back</button>
        <h2 style={{ margin: 0 }}>{draft.title}</h2>
      </div>

      <div style={{ marginTop: 8, fontSize: 12, color: "#444" }}>
        Servers: {serverHint}
      </div>

      <div style={{ marginTop: 10, display: "flex", gap: 8, alignItems: "center" }}>
        <div style={{ width: 80, fontSize: 12, opacity: 0.8 }}>Base URL</div>
        <input
          style={{ flex: 1, padding: 6 }}
          value={baseUrl}
          onChange={(e) => setBaseUrl(e.target.value)}
          placeholder="https://api.example.com"
        />
      </div>

      <h3>Headers</h3>
      <SchemaEditor
        fields={draft.headers}
        onChange={(v) => updateList("headers", v)}
        location="header"
      />

      <h3>Query</h3>
      <SchemaEditor
        fields={draft.query}
        onChange={(v) => updateList("query", v)}
        location="query"
      />

      <h3>Path params</h3>
      <SchemaEditor
        fields={draft.pathParams}
        onChange={(v) => updateList("pathParams", v)}
        location="path"
      />

      <h3>Body</h3>
      {!draft.body ? (
        <div style={{ opacity: 0.7 }}>No requestBody in spec</div>
      ) : (
        <div style={{ border: "1px solid #ddd", padding: 12, borderRadius: 8 }}>
          <div style={{ fontSize: 12, opacity: 0.8 }}>
            Content-Type: {draft.body.contentType}
          </div>
          <SchemaEditor
            fields={draft.body.schema.properties ?? []}
            onChange={(v) =>
              setDraft({
                ...draft,
                body: {
                  ...draft.body!,
                  schema: { ...draft.body!.schema, properties: v },
                },
              })
            }
            location="body"
          />
        </div>
      )}

      <h3>Seed request</h3>
      <div style={{ display: "grid", gap: 8, gridTemplateColumns: "1fr 1fr" }}>
        <div style={{ border: "1px solid #ddd", padding: 12, borderRadius: 8 }}>
          <div style={{ fontWeight: 600 }}>Seed headers (JSON)</div>
          <textarea
            style={{ width: "100%", height: 120 }}
            value={JSON.stringify(draft.seed?.headers ?? {}, null, 2)}
            onChange={(e) => {
              try {
                const v = JSON.parse(e.target.value);
                setDraft({
                  ...draft,
                  seed: { ...(draft.seed ?? { query: {} }), headers: v },
                });
              } catch {}
            }}
          />
        </div>

        <div style={{ border: "1px solid #ddd", padding: 12, borderRadius: 8 }}>
          <div style={{ fontWeight: 600 }}>Seed query (JSON)</div>
          <textarea
            style={{ width: "100%", height: 120 }}
            value={JSON.stringify(draft.seed?.query ?? {}, null, 2)}
            onChange={(e) => {
              try {
                const v = JSON.parse(e.target.value);
                setDraft({
                  ...draft,
                  seed: { ...(draft.seed ?? { headers: {} }), query: v },
                });
              } catch {}
            }}
          />
        </div>
      </div>

      <div style={{ marginTop: 16, display: "flex", gap: 8, alignItems: "center" }}>
        <button onClick={onGenerate} disabled={busy}>
          Generate negative cases
        </button>

        <button onClick={onRun} disabled={busy || !cases?.length}>
          Run {cases?.length ? `(${cases.length})` : ""}
        </button>

        {busy ? <div style={{ fontSize: 12, opacity: 0.8 }}>Running…</div> : null}
      </div>

      {cases ? (
        <div style={{ marginTop: 10, fontSize: 12, opacity: 0.8 }}>
          Generated cases: {cases.length}
        </div>
      ) : null}
    </div>
  );
}