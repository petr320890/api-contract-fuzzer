import { open } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";

export default function ImportPage({
  onLoaded,
}: {
  onLoaded: (spec: any) => void;
}) {
  const loadSpec = async () => {
    const file = await open({
      multiple: false,
      filters: [{ name: "OpenAPI", extensions: ["json", "yaml", "yml"] }],
    });

    if (!file) return;

    const path = Array.isArray(file) ? file[0] : file;

    const spec = await invoke<any>("load_openapi_from_file", { path });
    onLoaded(spec);
  };

  return (
    <div style={{ padding: 16 }}>
      <h2>Import OpenAPI</h2>
      <button onClick={loadSpec}>Load Swagger / OpenAPI</button>
    </div>
  );
}