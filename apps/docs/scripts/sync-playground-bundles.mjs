import * as path from "node:path";
import * as fs from "node:fs";
import * as childProcess from "node:child_process";
import { Readable } from "node:stream";
import * as stream from "node:stream/promises";
import { pathToFileURL } from "node:url";

const bucketUrl = new URL("https://cdn.rescript-lang.org");
const bundlesDir = path.join(
  import.meta.dirname,
  "../public/playground-bundles",
);

// The manifest is a snapshot of the archives present in this deployment, not
// the compiler CDN's live catalog. Publish it only after successful extraction.
export async function syncPlaygroundBundles({
  directory = bundlesDir,
  fetchBundle = fetch,
} = {}) {
  fs.mkdirSync(directory, { recursive: true });
  const manifest = path.join(directory, "versions.json");
  const previous = fs.existsSync(manifest)
    ? JSON.parse(fs.readFileSync(manifest, "utf8"))
    : [];
  const response = await fetchBundle(
    new URL("/playground-bundles/versions.json", bucketUrl),
  );
  if (!response.ok) {
    throw new Error(`Could not load compiler versions (${response.status})`);
  }
  const versions = await response.json();
  if (
    !Array.isArray(versions) ||
    !versions.every(
      (version) =>
        typeof version === "string" &&
        /^v\d+\.\d+\.\d+(?:-[a-zA-Z0-9.]+)?$/.test(version),
    )
  ) {
    throw new Error("Invalid compiler versions manifest");
  }

  const synced = [];
  for (const version of versions) {
    const versionDir = path.join(directory, version);
    if (
      previous.includes(version) &&
      fs.existsSync(path.join(versionDir, "compiler.js"))
    ) {
      console.log(`%s has already been synced.`, version);
      synced.push(version);
      continue;
    }

    console.group(`Syncing %s...`, version);
    const temporary = fs.mkdtempSync(path.join(directory, ".sync-"));
    try {
      const res = await fetchBundle(
        new URL(`/playground-bundles/${version}.tar.zst`, bucketUrl),
      );
      if (!res.ok) {
        console.warn(
          `Archive not available (${res.status}); omitting ${version} from this deployment.`,
        );
        continue;
      }
      const archive = path.join(temporary, "bundle.tar.zst");
      const extracted = path.join(temporary, "bundle");
      fs.mkdirSync(extracted);
      await stream.pipeline(
        Readable.fromWeb(res.body),
        fs.createWriteStream(archive),
      );
      childProcess.execFileSync("tar", [
        "--zstd",
        "-xf",
        archive,
        "-C",
        extracted,
      ]);
      if (!fs.existsSync(path.join(extracted, "compiler.js"))) {
        throw new Error("Archive has no compiler.js");
      }
      fs.rmSync(versionDir, { recursive: true, force: true });
      fs.renameSync(extracted, versionDir);
      synced.push(version);
    } catch (error) {
      // A broken/incomplete download must not advertise a new version or leave
      // a partially extracted directory that a subsequent run sees as synced.
      console.warn(`Could not sync ${version}: ${error.message}`);
    } finally {
      fs.rmSync(temporary, { recursive: true, force: true });
      console.groupEnd();
    }
  }

  if (synced.length === 0) {
    throw new Error("No compiler bundles were synced");
  }
  fs.writeFileSync(`${manifest}.tmp`, JSON.stringify(synced));
  fs.renameSync(`${manifest}.tmp`, manifest);
  return synced;
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  await syncPlaygroundBundles();
}
