import { RuleTester } from "oxlint/plugins-dev";
import { keepEffectImportNamesRule } from "./keep-effect-import-names.ts";

const tester = new RuleTester({ languageOptions: { parserOptions: { lang: "ts" } } });

tester.run("anti-slop/keep-effect-import-names", keepEffectImportNamesRule, {
  valid: [
    'import { Array, Effect as E, Option } from "effect";',
    'import * as Record from "effect/Record";',
    'import { Array as Items } from "effect/Schema";',
    'import * as Items from "./Array";',
    'import { Console as Log } from "effect-test";',
  ],
  invalid: [
    {
      code: 'import { Array as Items, Effect as E, Option as O } from "effect";',
      errors: [
        { messageId: "alias", data: { name: "Array" } },
        { messageId: "alias", data: { name: "Option" } },
      ],
    },
    {
      code: 'import type { Record as R } from "effect";',
      errors: [{ messageId: "alias", data: { name: "Record" } }],
    },
    {
      code: 'import * as Fs from "effect/FileSystem";',
      errors: [{ messageId: "alias", data: { name: "FileSystem" } }],
    },
  ],
});
