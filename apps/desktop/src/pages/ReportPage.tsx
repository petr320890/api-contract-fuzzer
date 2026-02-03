import { useState } from "react";
import type { CaseResult, TestCase } from "../types/run";

export default function ReportPage({
  cases,
  results,
  onBack,
}: {
  cases: TestCase[];
  results: CaseResult[];
  onBack: () => void;
}) {
  const caseById = new Map(cases.map((c) => [c.id, c]));
  const [selected, setSelected] = useState<CaseResult | null>(null);

  return (
    <div style={{ padding: 16 }}>
      <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
        <button onClick={onBack}>← Back</button>
        <h2 style={{ margin: 0 }}>Report</h2>
      </div>

      <div style={{ marginTop: 8, display: "flex", gap: 12, fontSize: 12 }}>
        <div>✅ OK: {results.filter((r) => r.ok).length}</div>
        <div>⚠ Suspicious: {results.filter((r) => r.suspicious).length}</div>
        <div>❌ Errors: {results.filter((r) => r.error).length}</div>
      </div>

      <div style={{ marginTop: 12, border: "1px solid #ddd", borderRadius: 8, overflow: "hidden" }}>
        <table style={{ width: "100%", borderCollapse: "collapse" }}>
          <thead>
            <tr style={{ background: "#f5f5f5" }}>
              <th style={{ textAlign: "left", padding: 8 }}>Case</th>
              <th style={{ textAlign: "left", padding: 8 }}>Category</th>
              <th style={{ textAlign: "left", padding: 8 }}>Status</th>
              <th style={{ textAlign: "left", padding: 8 }}>Verdict</th>
              <th style={{ textAlign: "left", padding: 8 }}>ms</th>
            </tr>
          </thead>
          <tbody>
            {results.map((r) => {
              const c = caseById.get(r.caseId);
              const verdict = r.error ? "❌" : r.suspicious ? "⚠" : r.ok ? "✅" : "❌";
              return (
                <tr
                  key={r.caseId}
                  style={{ borderTop: "1px solid #eee", cursor: "pointer" }}
                  onClick={() => setSelected(r)}
                >
                  <td style={{ padding: 8 }}>{c?.name ?? r.caseId}</td>
                  <td style={{ padding: 8 }}>{c?.category ?? ""}</td>
                  <td style={{ padding: 8 }}>{r.status ?? "-"}</td>
                  <td style={{ padding: 8 }}>{verdict}</td>
                  <td style={{ padding: 8 }}>{r.durationMs}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>

      {selected ? (
        <div
          style={{
            position: "fixed",
            top: 0,
            right: 0,
            width: "45%",
            height: "100%",
            background: "white",
            borderLeft: "1px solid #ddd",
            padding: 16,
            overflow: "auto",
          }}
        >
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <h3 style={{ margin: 0 }}>Case details</h3>
            <button onClick={() => setSelected(null)}>✕</button>
          </div>

          <div style={{ marginTop: 8, fontSize: 12, opacity: 0.85 }}>
            Status: {selected.status ?? "—"} {selected.error ? ` | Error: ${selected.error}` : ""}
          </div>

          <h4>cURL</h4>
          <textarea style={{ width: "100%", height: 140 }} readOnly value={selected.curl} />
          <button onClick={() => navigator.clipboard.writeText(selected.curl)}>Copy cURL</button>

          <h4 style={{ marginTop: 12 }}>Response headers</h4>
          <pre style={{ whiteSpace: "pre-wrap" }}>
            {JSON.stringify(selected.responseHeaders ?? {}, null, 2)}
          </pre>

          <h4>Response body</h4>
          <pre style={{ whiteSpace: "pre-wrap" }}>{selected.responseBody ?? ""}</pre>
        </div>
      ) : null}
    </div>
  );
}