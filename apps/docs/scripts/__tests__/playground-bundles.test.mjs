import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { zstdCompressSync } from "node:zlib";
import { syncPlaygroundBundles } from "../sync-playground-bundles.mjs";

const oldVersion = "v12.3.1";
const newVersion = "v13.0.0-alpha.8";

function fixture(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "playground-sync-"));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const directory = path.join(root, "public");
  const source = path.join(root, "fixture");
  fs.mkdirSync(source);
  fs.writeFileSync(path.join(source, "compiler.js"), "compiler");
  fs.mkdirSync(path.join(source, "compiler-builtins"));
  fs.writeFileSync(path.join(source, "compiler-builtins/cmij.js"), "stdlib");
  const archive = path.join(root, "fixture.tar");
  execFileSync("tar", ["-cf", archive, "-C", source, "."]);
  return { directory, bytes: zstdCompressSync(fs.readFileSync(archive)) };
}

test("only fully synced archives enter the deployment catalog", async (t) => {
  const { directory, bytes } = fixture(t);
  const calls = [];
  let published = false;
  const fetchBundle = async (url) => {
    calls.push(url.pathname);
    if (url.pathname.endsWith("versions.json"))
      return Response.json([oldVersion, newVersion]);
    if (url.pathname.endsWith(`${oldVersion}.tar.zst`) || published)
      return new Response(bytes);
    return new Response("not yet published", { status: 404 });
  };
  const manifest = path.join(directory, "versions.json");
  assert.deepEqual(await syncPlaygroundBundles({ directory, fetchBundle }), [
    oldVersion,
  ]);
  assert.deepEqual(JSON.parse(fs.readFileSync(manifest, "utf8")), [oldVersion]);
  assert.equal(fs.existsSync(path.join(directory, newVersion)), false);
  // When the archive appears, the next deployment exposes it, but never
  // changes the old snapshot before a successful sync.
  published = true;
  calls.length = 0;
  assert.deepEqual(await syncPlaygroundBundles({ directory, fetchBundle }), [
    oldVersion,
    newVersion,
  ]);
  assert.equal(
    calls.some((url) => url.endsWith(`${oldVersion}.tar.zst`)),
    false,
  );
  assert.deepEqual(JSON.parse(fs.readFileSync(manifest, "utf8")), [
    oldVersion,
    newVersion,
  ]);
  assert.equal(
    fs.readFileSync(
      path.join(directory, newVersion, "compiler-builtins/cmij.js"),
      "utf8",
    ),
    "stdlib",
  );
});

test("failed extraction leaves no partial version or manifest entry", async (t) => {
  const { directory, bytes } = fixture(t);
  const fetchBundle = async (url) => {
    if (url.pathname.endsWith("versions.json"))
      return Response.json([oldVersion, newVersion]);
    return new Response(
      url.pathname.endsWith(`${oldVersion}.tar.zst`) ? bytes : "broken archive",
    );
  };
  assert.deepEqual(await syncPlaygroundBundles({ directory, fetchBundle }), [
    oldVersion,
  ]);
  assert.equal(fs.existsSync(path.join(directory, newVersion)), false);
  assert.deepEqual(
    fs.readdirSync(directory).sort(),
    [oldVersion, "versions.json"].sort(),
  );
});

test("an invalid remote catalog never overwrites a complete previous manifest", async (t) => {
  const { directory, bytes } = fixture(t);
  await syncPlaygroundBundles({
    directory,
    fetchBundle: async (url) =>
      url.pathname.endsWith("versions.json")
        ? Response.json([oldVersion])
        : new Response(bytes),
  });
  await assert.rejects(
    syncPlaygroundBundles({
      directory,
      fetchBundle: async () => Response.json(["../../wrong"]),
    }),
    /Invalid compiler versions/,
  );
  assert.deepEqual(
    JSON.parse(fs.readFileSync(path.join(directory, "versions.json"), "utf8")),
    [oldVersion],
  );
});
