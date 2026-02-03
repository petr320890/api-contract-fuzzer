import { useState } from "react";
import type { MethodContract } from "./types/contract";

import ImportPage from "./pages/ImportPage";
import EndpointsPage from "./pages/EndpointsPage";
import BuilderPage from "./pages/BuilderPage";

export default function App() {
  const [spec, setSpec] = useState<any | null>(null);
  const [contract, setContract] = useState<MethodContract | null>(null);

  // 1) Import OpenAPI
  if (!spec) {
    return (
      <ImportPage
        onLoaded={(loadedSpec) => {
          setSpec(loadedSpec);
          setContract(null);
        }}
      />
    );
  }

  // 2) Pick endpoint -> build MethodContract
  if (!contract) {
    return (
      <EndpointsPage
        spec={spec}
        onSelect={(c) => {
          setContract(c);
        }}
      />
    );
  }

  // 3) Builder (он внутри сам делает Run -> Report)
  return <BuilderPage contract={contract} onBack={() => setContract(null)} />;
}