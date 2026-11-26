import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const checkout = path.join(root, ".frontend");
const revision = "75a7275fd4e13b20f6d646583c5b6cbac8a9e92d";
const run = (cmd, args, cwd = checkout) =>
  execFileSync(cmd, args, { cwd, stdio: "inherit" });
if (!fs.existsSync(checkout))
  run("git", ["clone", "https://github.com/the-via/app.git", checkout], root);
run("git", ["checkout", "--detach", revision]);
run("npm", ["ci", "--ignore-scripts"]);
run("npm", [
  "install",
  "--save-dev",
  "vite@5.4.21",
  "@vitejs/plugin-react@4.7.0",
  "--ignore-scripts",
]);
const edit = (file, fn) => {
  const p = path.join(checkout, file);
  fs.writeFileSync(p, fn(fs.readFileSync(p, "utf8")));
};
edit("src/utils/device-store.ts", (s) =>
  s
    .replace(
      "//    const hash = await (await fetch('/definitions/hash.json')).json();",
      "const hash = await (await fetch('/definitions/hash.json')).json();",
    )
    .replace(
      "    const hash = document.getElementById('definition_hash')?.dataset.hash || '';",
      "    // Desktop reads the local catalog hash above.",
    ),
);
edit("src/store/devicesThunks.ts", (s) =>
  s.replace(
    "  dispatch(loadStoredCustomDefinitions());",
    "  await dispatch(loadStoredCustomDefinitions());",
  ),
);
run("git", ["apply", path.join(root, "scripts/webkit-fonts.patch")]);
run("npm", ["run", "build:kbs"]);
fs.copyFileSync(
  path.join(root, "profiles/Alice75.json"),
  path.join(checkout, "alice75.json"),
);
fs.copyFileSync(
  path.join(root, "scripts/vite.desktop.config.mjs"),
  path.join(checkout, "vite.desktop.config.mjs"),
);
fs.writeFileSync(
  path.join(checkout, "build-local.mjs"),
  `
import fs from 'node:fs';
import {createHash} from 'node:crypto';
import {keyboardDefinitionV3ToVIADefinitionV3} from '@the-via/reader';
import {build} from 'vite';
import config from './vite.desktop.config.mjs';
const d=keyboardDefinitionV3ToVIADefinitionV3(JSON.parse(fs.readFileSync('alice75.json')));
const base='public/definitions/';
fs.writeFileSync(base+'v3/'+d.vendorProductId+'.json',JSON.stringify(d));
const idx=JSON.parse(fs.readFileSync(base+'supported_kbs.json'));
idx.vendorProductIds.v3=[...new Set([...idx.vendorProductIds.v3,d.vendorProductId])];
fs.writeFileSync(base+'supported_kbs.json',JSON.stringify(idx));
fs.writeFileSync(base+'hash.json',JSON.stringify(createHash('sha256').update(JSON.stringify(idx)+JSON.stringify(d)).digest('hex')));
await build({...config,configFile:false});
`,
);
run("node", ["build-local.mjs"]);
fs.rmSync(path.join(root, "public"), { recursive: true, force: true });
fs.cpSync(path.join(checkout, "dist"), path.join(root, "public"), {
  recursive: true,
});
console.log("Bundled VIA frontend with Alice75 definition.");
