import { useState } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import { BuilderPage } from "./BuilderPage";
import type { MethodContract } from "../types/contract";

export function EndpointsPage({ spec }: { spec: any }) {
  const [contract, setContract] = useState<MethodContract | null>(null);

  if (contract) {
    return <BuilderPage contract={contract} onBack={() => setContract(null)} />;
  }

  const paths = spec.paths ?? {};

  const onPick = async (path: string, method: string) => {
    const c = await invoke<MethodContract>("build_method_contract", {
      spec,
      path,
      method
    });
    setContract(c);
  };

  return (
    <div style={{ padding: 16 }}>
      <h2>Endpoints</h2>

      {Object.entries(paths).map(([path, methods]: any) => (
        <div key={path} style={{ marginBottom: 12, borderBottom: "1px solid #ddd", paddingBottom: 8 }}>
          <div style={{ fontWeight: 600 }}>{path}</div>

          <div style={{ display: "flex", gap: 8, flexWrap: "wrap", marginTop: 6 }}>
            {Object.keys(methods).map((method) => (
              <button key={method} onClick={() => onPick(path, method)}>
                {method.toUpperCase()}
              </button>
            ))}
          </div>
        </div>
      ))}
    </div>
  );
}