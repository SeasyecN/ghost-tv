import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const rootDir = resolve(__dirname, "..");

const SEMVER_RE = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;

const JSON_TARGETS = [
  "package.json",
  "src-tauri/tauri.conf.json",
  "extensions/browser-companion/manifest.json",
];

const TOML_TARGETS = [
  "src-tauri/Cargo.toml",
  "src-tauri/crates/ghost-core/Cargo.toml",
];

const REGEX_TARGETS = [
  {
    file: "extensions/browser-companion/popup.html",
    pattern: /(<span class="version-badge">v)([^<]+)(<\/span>)/,
  },
  {
    file: "src/adapters/runtime.ts",
    pattern: /(version:\s*")(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)(")/,
  },
  {
    file: "src/shared/types.ts",
    pattern: /(appVersion:\s*")(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)(")/,
  },
];

function readJsonVersion(relPath) {
  const fullPath = resolve(rootDir, relPath);
  const data = JSON.parse(readFileSync(fullPath, "utf8"));
  if (typeof data.version !== "string") {
    throw new Error(`Missing string "version" field in ${relPath}`);
  }
  return data.version;
}

function writeJsonVersion(relPath, nextVersion) {
  const fullPath = resolve(rootDir, relPath);
  const raw = readFileSync(fullPath, "utf8");
  const data = JSON.parse(raw);
  data.version = nextVersion;
  const trailingNewline = raw.endsWith("\n") ? "\n" : "";
  writeFileSync(fullPath, `${JSON.stringify(data, null, 2)}${trailingNewline}`);
}

function extractTomlPackageVersion(raw, relPath) {
  const pkgMatch = raw.match(/\[package\][\s\S]*?(?=\n\[|$)/);
  if (!pkgMatch) {
    throw new Error(`Missing [package] section in ${relPath}`);
  }
  const verMatch = pkgMatch[0].match(/^version\s*=\s*"([^"]+)"/m);
  if (!verMatch) {
    throw new Error(`Missing version field in [package] section of ${relPath}`);
  }
  return verMatch[1];
}

function readTomlVersion(relPath) {
  const raw = readFileSync(resolve(rootDir, relPath), "utf8");
  return extractTomlPackageVersion(raw, relPath);
}

function writeTomlVersion(relPath, nextVersion) {
  const fullPath = resolve(rootDir, relPath);
  const raw = readFileSync(fullPath, "utf8");
  const pkgMatch = raw.match(/\[package\][\s\S]*?(?=\n\[|$)/);
  if (!pkgMatch || pkgMatch.index === undefined) {
    throw new Error(`Missing [package] section in ${relPath}`);
  }
  const updatedSection = pkgMatch[0].replace(
    /^version\s*=\s*"([^"]+)"/m,
    `version = "${nextVersion}"`,
  );
  if (updatedSection === pkgMatch[0] && extractTomlPackageVersion(raw, relPath) !== nextVersion) {
    throw new Error(`Failed to update version in ${relPath}`);
  }
  const updated =
    raw.slice(0, pkgMatch.index) +
    updatedSection +
    raw.slice(pkgMatch.index + pkgMatch[0].length);
  writeFileSync(fullPath, updated);
}

function readRegexVersion(target) {
  const raw = readFileSync(resolve(rootDir, target.file), "utf8");
  const match = raw.match(target.pattern);
  if (!match) {
    throw new Error(`Missing version pattern in ${target.file}`);
  }
  return match[2];
}

function writeRegexVersion(target, nextVersion) {
  const fullPath = resolve(rootDir, target.file);
  const raw = readFileSync(fullPath, "utf8");
  if (!target.pattern.test(raw)) {
    throw new Error(`Missing version pattern in ${target.file}`);
  }
  const updated = raw.replace(target.pattern, `$1${nextVersion}$3`);
  writeFileSync(fullPath, updated);
}

function collectVersions() {
  const entries = [];
  for (const relPath of JSON_TARGETS) {
    entries.push([relPath, readJsonVersion(relPath)]);
  }
  for (const relPath of TOML_TARGETS) {
    entries.push([relPath, readTomlVersion(relPath)]);
  }
  for (const target of REGEX_TARGETS) {
    entries.push([target.file, readRegexVersion(target)]);
  }
  return entries;
}

function assertConsistent(entries, expectedVersion) {
  const baseline = expectedVersion ?? entries[0]?.[1];
  const mismatches = entries.filter(([, ver]) => ver !== baseline);
  if (mismatches.length > 0) {
    const lines = entries.map(([file, ver]) => `  - ${file}: ${ver}`).join("\n");
    throw new Error(`Version mismatch detected (expected ${baseline}):\n${lines}`);
  }
  return baseline;
}

function hasChangelogSection(version) {
  const raw = readFileSync(resolve(rootDir, "CHANGELOG.md"), "utf8");
  const escaped = version.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const re = new RegExp(`^##\\s+\\[?v?${escaped}\\]?(?:\\s|\\(|$)`, "m");
  return re.test(raw);
}

const args = process.argv.slice(2);
if (args.length !== 1) {
  console.error("Usage: pnpm bump <x.y.z> | pnpm bump --check");
  process.exit(1);
}

const mode = args[0];
if (mode === "--check") {
  const entries = collectVersions();
  const version = assertConsistent(entries);
  if (!hasChangelogSection(version)) {
    throw new Error(`Missing "## v${version}" section in CHANGELOG.md`);
  }
  console.log(
    `[ghost-tv] All ${entries.length} version files and CHANGELOG.md match: ${version}`,
  );
  process.exit(0);
}

if (!SEMVER_RE.test(mode)) {
  console.error(`Invalid semver version: "${mode}" (expected e.g. 0.3.0)`);
  process.exit(1);
}

for (const relPath of JSON_TARGETS) {
  writeJsonVersion(relPath, mode);
}
for (const relPath of TOML_TARGETS) {
  writeTomlVersion(relPath, mode);
}
for (const target of REGEX_TARGETS) {
  writeRegexVersion(target, mode);
}

const entries = collectVersions();
assertConsistent(entries, mode);
console.log(`[ghost-tv] Synced ${entries.length} version files to ${mode}`);
for (const [file, ver] of entries) {
  console.log(`  - ${file}: ${ver}`);
}
