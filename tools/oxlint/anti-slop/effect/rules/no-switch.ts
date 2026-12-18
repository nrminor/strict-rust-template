import { defineRule } from "@oxlint/plugins";

/** Reject all `switch` statements, including exhaustive ones. */
export const noSwitchRule = defineRule({
  meta: {
    type: "problem",
    messages: {
      noSwitch:
        "Use the union's matcher, a typed handler record or Effect Match instead of switch. Name the fallback for an open set.",
    },
  },
  createOnce(context) {
    return {
      SwitchStatement(node) {
        context.report({ node, messageId: "noSwitch" });
      },
    };
  },
});
