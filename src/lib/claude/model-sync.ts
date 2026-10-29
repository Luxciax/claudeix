import type { ClaudeCustomModelDef } from "./models";

export interface ModelDiscovery {
  models: ClaudeCustomModelDef[];
  // Only an explicit end-of-pagination marker establishes completeness.
  complete: boolean;
}
export interface ModelSyncSelection {
  add: string[];
  remove: string[];
  updateMetadata: boolean;
}
export function diffModels(local: ClaudeCustomModelDef[], discovery: ModelDiscovery) {
  const remote = new Map(discovery.models.map(model => [model.id, model]));
  const localIds = new Set(local.map(model => model.id));
  return {
    added: discovery.models.filter(model => !localIds.has(model.id)),
    existing: local.filter(model => remote.has(model.id)),
    changed: local.filter(model => {
      const name = remote.get(model.id)?.name;
      return name !== undefined && name !== model.name;
    }),
    notReturned: local.filter(model => !remote.has(model.id)),
  };
}

export function applyModelSync(local: ClaudeCustomModelDef[], discovery: ModelDiscovery, selection: ModelSyncSelection) {
  const diff = diffModels(local, discovery);
  const additions = new Map(diff.added.map(model => [model.id, model]));
  const removable = new Set(diff.notReturned.filter(model =>
    discovery.complete && discovery.models.length > 0 && model.provenance === "discovered"
  ).map(model => model.id));
  if (selection.add.some(id => !additions.has(id)) || selection.remove.some(id => !removable.has(id))) {
    throw new Error("同步选择已失效，或模型不符合安全移除条件，请重新预览");
  }
  const remove = new Set(selection.remove);
  const remote = new Map(discovery.models.map(model => [model.id, model]));
  const models = local.filter(model => !remove.has(model.id)).map(model => {
    const name = remote.get(model.id)?.name;
    return selection.updateMetadata && name !== undefined ? { ...model, name } : { ...model };
  });
  for (const id of new Set(selection.add)) {
    models.push({ ...additions.get(id)!, provenance: "discovered" });
  }
  return models;
}
