import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = new URL("../../", import.meta.url);
const bytes = file => readFileSync(new URL(file, root));
const pin = JSON.parse(bytes("form.json"));
assert.equal(pin.source, "globals-mojo");
assert.match(pin.commit, /^[0-9a-f]{40}$/);
const sibling = fileURLToPath(new URL("../" + pin.source, root));
for (const path of pin.files) {
    const source = execFileSync("git", ["-C", sibling, "show", pin.commit + ":" + path]);
    assert(bytes(path).equals(source), path);
}

function filesIn(folder) {
    return readdirSync(new URL(folder + "/", root), { withFileTypes: true }).flatMap(entry => {
        const path = folder + "/" + entry.name;
        if (!entry.isDirectory()) return [path];
        return filesIn(path);
    });
}

const section = bytes("docs/design.md").toString().split("### Source and test inventory\n")[1];
assert(section, "Missing LLD §2 source and test inventory");
const rows = section.split("\n## ")[0].matchAll(/^\| `((?:src|test)\/[^`\n]+)` \|/gm);
const expected = [...pin.files, ...Array.from(rows, row => row[1])];
assert.deepEqual([...filesIn("src"), ...filesIn("test")].sort(), expected.sort());
