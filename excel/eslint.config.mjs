import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
const require = createRequire(
  resolve(
    process.env.RICEMATH_JS_TOOLS ?? `${homedir()}/.local/share/ricemath-js-tools`,
    "package.json",
  ),
);
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = dirname(fileURLToPath(import.meta.url));
const config = ts.readConfigFile(resolve(root, "tsconfig.json"), ts.sys.readFile);
if (config.error) throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, root);
const tests = ts.sys.readDirectory(resolve(root, "tests"), [".ts"]);
const program = ts.createProgram([...parsed.fileNames, ...tests], {
  ...parsed.options,
  types: ["node"],
  typeRoots: [resolve(require.resolve("@types/node/package.json"), "../..")],
});
export default tseslint.config(
  { ignores: ["**/*.mjs"] },
  ...[...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked].map(
    (entry) => ({ ...entry, files: ["excel/**/*.ts"] }),
  ),
  {
    files: ["excel/**/*.ts"],
    languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
