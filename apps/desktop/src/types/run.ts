import type { MethodContract } from "./contract";

export type CaseCategory =
  | "required"
  | "type"
  | "format"
  | "enum"
  | "constraints"
  | "contentType"
  | "auth";

export interface FieldPointer {
  location: "header" | "query" | "path" | "body";
  // path to field, для body: ["user","email"], для header/query/path: ["X-Auth"]
  path: string[];
}

export type Mutation =
  | { kind: "remove"; target: FieldPointer }
  | { kind: "set"; target: FieldPointer; value: any }
  | { kind: "setContentType"; value: string }
  | { kind: "dropAuth" };

export interface TestCase {
  id: string;
  name: string;
  category: CaseCategory;
  mutation: Mutation;
  expectedStatus: number[]; // например [400,422]
}

export interface CaseResult {
  caseId: string;
  status?: number;
  ok: boolean; // попал в expectedStatus
  suspicious: boolean; // например 2xx на плохие данные
  durationMs: number;
  error?: string; // network/timeout/etc
  responseBody?: string;
  responseHeaders?: Record<string, string>;
  curl: string;
}

export interface RunRequest {
  baseUrl: string;     // выбранный host
  contract: MethodContract;
  cases: TestCase[];
  concurrency: number; // например 8
  timeoutMs: number;   // например 8000
}

export interface RunResponse {
  runId: string;
  results: CaseResult[];
}