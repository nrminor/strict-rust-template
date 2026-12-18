import { RuleTester } from "oxlint/plugins-dev";
import { noSwitchRule } from "./no-switch.ts";

new RuleTester().run("anti-slop/no-switch", noSwitchRule, {
  valid: [
    "Status.$match(status, handlers);",
    "Match.value(status).pipe(Match.tagsExhaustive(handlers));",
    "function run() { if (stopped) { return; } }",
  ],
  invalid: [
    {
      code: "switch (status) { case 'Ready': start(); break; default: stop(); }",
      errors: [{ messageId: "noSwitch" }],
    },
  ],
});
