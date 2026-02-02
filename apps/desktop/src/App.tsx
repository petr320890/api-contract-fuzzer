import { useState } from "react";
import { ImportPage } from "./pages/ImportPage";
import { EndpointsPage } from "./pages/EndpointsPage";

function App() {
  const [spec, setSpec] = useState<any>(null);

  if (!spec) {
    return <ImportPage onLoaded={setSpec} />;
  }

  return <EndpointsPage spec={spec} />;
}

export default App;