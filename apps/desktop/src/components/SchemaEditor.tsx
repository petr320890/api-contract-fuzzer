import type { ContractField, PrimitiveType, FieldLocation } from "../types/contract";

const TYPES: PrimitiveType[] = ["string", "integer", "number", "boolean", "object", "array", "null"];

function updateField(fields: ContractField[], id: string, patch: Partial<ContractField>): ContractField[] {
  return fields.map((f) => (f.id === id ? { ...f, ...patch } : f));
}

export default function SchemaEditor({
  fields,
  onChange,
  location
}: {
  fields: ContractField[];
  onChange: (v: ContractField[]) => void;
  location: FieldLocation;
}) {
  const toggleRequired = (id: string) => {
    const f = fields.find((x) => x.id === id);
    if (!f) return;
    onChange(updateField(fields, id, { required: !f.required }));
  };

  const changeType = (id: string, t: PrimitiveType) => {
    onChange(updateField(fields, id, { type: t }));
  };

  const changeConstraints = (id: string, jsonText: string) => {
    try {
      const v = JSON.parse(jsonText);
      onChange(updateField(fields, id, { constraints: v }));
    } catch {
      // ignore invalid json typing
    }
  };

  if (!fields.length) {
    return <div style={{ opacity: 0.7 }}>No {location} fields</div>;
  }

  return (
    <div style={{ border: "1px solid #ddd", borderRadius: 8, overflow: "hidden" }}>
      <table style={{ width: "100%", borderCollapse: "collapse" }}>
        <thead>
          <tr style={{ background: "#f5f5f5" }}>
            <th style={{ textAlign: "left", padding: 8 }}>Name</th>
            <th style={{ textAlign: "left", padding: 8 }}>Required</th>
            <th style={{ textAlign: "left", padding: 8 }}>Type</th>
            <th style={{ textAlign: "left", padding: 8 }}>Constraints (JSON)</th>
          </tr>
        </thead>
        <tbody>
          {fields.map((f) => (
            <tr key={f.id} style={{ borderTop: "1px solid #eee" }}>
              <td style={{ padding: 8, verticalAlign: "top" }}>
                <div style={{ fontWeight: 600 }}>{f.name}</div>
                {f.description ? <div style={{ fontSize: 12, opacity: 0.75 }}>{f.description}</div> : null}
              </td>

              <td style={{ padding: 8, verticalAlign: "top" }}>
                <input type="checkbox" checked={f.required} onChange={() => toggleRequired(f.id)} />
              </td>

              <td style={{ padding: 8, verticalAlign: "top" }}>
                <select value={f.type} onChange={(e) => changeType(f.id, e.target.value as PrimitiveType)}>
                  {TYPES.map((t) => (
                    <option key={t} value={t}>
                      {t}
                    </option>
                  ))}
                </select>
              </td>

              <td style={{ padding: 8, verticalAlign: "top" }}>
                <textarea
                  style={{ width: "100%", height: 70 }}
                  defaultValue={JSON.stringify(f.constraints ?? {}, null, 2)}
                  onChange={(e) => changeConstraints(f.id, e.target.value)}
                />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}