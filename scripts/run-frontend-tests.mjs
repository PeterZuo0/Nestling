import { mkdir, rm, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import ts from "typescript";

const root = resolve(fileURLToPath(new URL("..", import.meta.url)));
const outDir = resolve(root, ".tmp/frontend-tests");
const files = ["src/lib/formatters.ts", "src/lib/status.ts"];

await rm(outDir, { recursive: true, force: true });
await mkdir(outDir, { recursive: true });

for (const file of files) {
  const source = await ts.sys.readFile(resolve(root, file));
  const output = ts.transpileModule(source, {
    compilerOptions: {
      module: ts.ModuleKind.ES2022,
      target: ts.ScriptTarget.ES2022,
      isolatedModules: true,
    },
  });
  const outputName = file.split("/").pop().replace(/\.ts$/, ".mjs");
  await writeFile(resolve(outDir, outputName), output.outputText, "utf8");
}

const result = spawnSync(
  process.execPath,
  ["--test", "tests/frontend/formatters.test.mjs"],
  {
    cwd: root,
    env: {
      ...process.env,
      FRONTEND_TEST_BUILD_DIR: outDir,
    },
    stdio: "inherit",
  },
);

process.exit(result.status ?? 1);
