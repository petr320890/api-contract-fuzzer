export type PrimitiveType =
  | "string"
  | "integer"
  | "number"
  | "boolean"
  | "object"
  | "array"
  | "null";

export type FieldLocation = "header" | "query" | "path" | "body";

export interface Constraints {
  // strings
  minLength?: number;
  maxLength?: number;
  pattern?: string;
  format?: string; // uuid, email, date-time, uri...
  // numbers
  minimum?: number;
  maximum?: number;
  exclusiveMinimum?: number;
  exclusiveMaximum?: number;
  multipleOf?: number;
  // arrays
  minItems?: number;
  maxItems?: number;
  uniqueItems?: boolean;
  // enums
  enum?: (string | number | boolean | null)[];
  // objects
  additionalProperties?: boolean;
}

export interface ContractField {
  id: string;              // stable id for UI edits
  name: string;            // header/query/path param name or body field name
  location: FieldLocation;
  required: boolean;
  type: PrimitiveType;     // simplified
  description?: string;
  constraints?: Constraints;

  // for object / array
  properties?: ContractField[];   // object fields
  items?: ContractField;          // array items
}

export interface MethodContract {
  id: string;             // operationId or generated
  title: string;          // "POST /v1/users"
  method: string;         // GET/POST/...
  path: string;           // /v1/users/{id}
  servers: string[];      // base urls from spec (or empty)
  headers: ContractField[];
  query: ContractField[];
  pathParams: ContractField[];
  body?: {
    contentType: string;        // application/json
    schema: ContractField;      // root schema (object/array)
  };
  seed?: {
    headers: Record<string, string>;
    query: Record<string, string>;
    body?: any;                 // JSON
  };
  expectations?: {
    validationStatusCodes: number[]; // default [400, 422]
    authStatusCodes: number[];       // default [401, 403]
    contentTypeStatusCodes: number[];// default [415]
  };
}