import { open } from "@tauri-apps/api/dialog";
import { invoke } from "@tauri-apps/api/tauri";

export function ImportPage({ onLoaded }: { onLoaded: (spec: any) => void }) {
  const loadSpec = async () => {
    const file = await open({
      filters: [{ name: "OpenAPI", extensions: ["json", "yaml", "yml"] }]
    });

    if (!file) return;

    const spec = await invoke("load_openapi_from_file", {
      path: file
    });

    onLoaded(spec);
  };

  return (
    <div>
      <h2>Import OpenAPI</h2>
      <button onClick={loadSpec}>Load Swagger / OpenAPI</button>
    </div>
  );
}