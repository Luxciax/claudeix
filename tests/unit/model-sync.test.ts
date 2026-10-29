import { expect, it } from "vitest";
import { applyModelSync, diffModels } from "@/lib/claude/model-sync";

const local = [
  { id: "manual", name: "Manual", provenance: "manual" },
  { id: "old", name: "Old", provenance: "discovered" },
  { id: "models/keep", name: "Local", provenance: "discovered", contextWindow: 123 },
];
const discovery = { models: [{ id: "models/keep", name: "Remote" }, { id: "new", name: "New" }], complete: true };
const selection = { add: ["new"], remove: ["old"], updateMetadata: false };

it("compares exact IDs and applies selected changes without overwriting local metadata", () => {
  expect(diffModels(local, discovery).added.map(m => m.id)).toEqual(["new"]);
  expect(diffModels(local, discovery).changed.map(m => m.id)).toEqual(["models/keep"]);
  expect(applyModelSync(local, discovery, selection)).toEqual([
    local[0], local[2], { id: "new", name: "New", provenance: "discovered" },
  ]);
});

it("updates only the name when explicitly selected", () => {
  const result = applyModelSync(local, discovery, { add: [], remove: [], updateMetadata: true });
  expect(result[2]).toEqual({ ...local[2], name: "Remote" });
});

it("rejects deletion of manual models and deletion from unknown or empty results", () => {
  expect(() => applyModelSync(local, discovery, { ...selection, remove: ["manual"] })).toThrow();
  expect(() => applyModelSync(local, { ...discovery, complete: false }, selection)).toThrow();
  expect(() => applyModelSync(local, { models: [], complete: true }, { ...selection, add: [] })).toThrow();
});
