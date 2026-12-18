import { defineRule, type ESTree } from "@oxlint/plugins";

// Effect namespaces also declared by the project's ES and DOM libraries.
const sharedNames = new Set([
  "Array",
  "BigInt",
  "Boolean",
  "Cache",
  "Console",
  "FileSystem",
  "Function",
  "Iterable",
  "Number",
  "Option",
  "Record",
  "RegExp",
  "Request",
  "Scheduler",
  "String",
  "Symbol",
]);

function moduleName(source: string, specifier: ESTree.ImportDeclarationSpecifier) {
  if (source === "effect" && specifier.type === "ImportSpecifier") {
    const { imported } = specifier;

    return imported.type === "Identifier" ? imported.name : imported.value;
  }

  if (source.startsWith("effect/") && specifier.type === "ImportNamespaceSpecifier") {
    return source.slice("effect/".length);
  }

  return undefined;
}

/**
 * Reject aliases for Effect modules whose names overlap with ES or DOM globals.
 * Check named imports from `effect` and namespace imports from `effect/*`.
 */
export const keepEffectImportNamesRule = defineRule({
  meta: {
    type: "problem",
    messages: {
      alias:
        "Import Effect's {{name}} without an alias. Use globalThis.{{name}} for the native name.",
    },
  },
  createOnce(context) {
    return {
      ImportDeclaration(node) {
        for (const specifier of node.specifiers) {
          const name = moduleName(node.source.value, specifier);

          if (!name || name === specifier.local.name || !sharedNames.has(name)) continue;
          context.report({ node: specifier, messageId: "alias", data: { name } });
        }
      },
    };
  },
});
