import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { MethodContract } from "../types/contract";
import BuilderPage from "./BuilderPage";

export default function EndpointsPage({
  spec,
  onSelect,
}: {
  spec: any;
  onSelect?: (method: MethodContract) => void;
}) {
  const [selected, setSelected] = useState<MethodContract | null>(null);

  const paths = spec?.paths ?? {};

  const onPick = async (path: string, method: string) => {
    const c = await invoke<MethodContract>("build_method_contract", {
      spec,
      path,
      method,
    });

    if (onSelect) onSelect(c);
    else setSelected(c);
  };

  if (selected) {
    return <BuilderPage contract={selected} onBack={() => setSelected(null)} />;
  }

  return (
    <div style={{ padding: 16 }}>
      <h2>Endpoints</h2>

      {Object.entries(paths).map(([path, methods]: any) => (
        <div
          key={path}
          style={{
            marginBottom: 12,
            borderBottom: "1px solid #ddd",
            paddingBottom: 8,
          }}
        >
          <div style={{ fontWeight: 600 }}>{path}</div>

          <div style={{ display: "flex", gap: 8, flexWrap: "wrap", marginTop: 6 }}>
            {Object.keys(methods).map((m) => (
              <button key={m} onClick={() => onPick(path, m)}>
                {m.toUpperCase()}
              </button>
            ))}
          </div>
        </div>
      ))}
    </div>
  );
}