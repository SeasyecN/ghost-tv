import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const tag = process.argv[2];
const outFile = process.argv[3] ?? "release-notes.md";
const repo = process.env.GITHUB_REPOSITORY ?? "SeasyecN/ghost-tv";

if (!tag) {
  console.error("Usage: node scripts/generate-release-notes.mjs <tag> [outFile]");
  process.exit(1);
}

function runGit(args) {
  try {
    return execFileSync("git", args, { encoding: "utf8" }).trim();
  } catch {
    return "";
  }
}

function extractChangelogSection(targetTag) {
  if (!existsSync("CHANGELOG.md")) {
    return "";
  }
  const content = readFileSync("CHANGELOG.md", "utf8").replace(/\r\n/g, "\n");
  const bare = targetTag.replace(/^v/i, "");
  const escapedTag = targetTag.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const escapedBare = bare.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const headingRe = new RegExp(
    `^##\\s+\\[?(?:${escapedTag}|v?${escapedBare})\\]?(?:\\s|\\(|$)`,
    "im",
  );
  const lines = content.split("\n");
  const startIdx = lines.findIndex((line) => headingRe.test(line));
  if (startIdx === -1) {
    return "";
  }
  const bodyLines = [];
  for (let i = startIdx + 1; i < lines.length; i++) {
    if (/^##\s+/.test(lines[i])) {
      break;
    }
    bodyLines.push(lines[i]);
  }
  return bodyLines.join("\n").trim();
}

function findPreviousTag(targetTag) {
  const tagsRaw = runGit(["tag", "--sort=-v:refname"]);
  if (!tagsRaw) {
    return "";
  }
  const tags = tagsRaw.split("\n").map((t) => t.trim()).filter(Boolean);
  const idx = tags.indexOf(targetTag);
  if (idx !== -1) {
    return tags[idx + 1] ?? "";
  }
  return tags[0] ?? "";
}

function collectGroupedCommits(prevTag, currentRef) {
  const range = prevTag ? `${prevTag}..${currentRef}` : currentRef;
  const raw = runGit(["log", range, "--pretty=format:%h%x09%s"]);
  if (!raw) {
    return "";
  }

  const buckets = {
    feat: [],
    perf: [],
    fix: [],
    other: [],
  };

  for (const line of raw.split("\n")) {
    const [hash, ...rest] = line.split("\t");
    const subject = rest.join("\t").trim();
    if (!hash || !subject) {
      continue;
    }
    if (/^chore\(release\):/i.test(subject)) {
      continue;
    }
    const entry = `- ${subject} (\`${hash}\`)`;
    if (/^feat(\(|:)/i.test(subject)) {
      buckets.feat.push(entry);
    } else if (/^perf(\(|:)/i.test(subject)) {
      buckets.perf.push(entry);
    } else if (/^fix(\(|:)/i.test(subject)) {
      buckets.fix.push(entry);
    } else {
      buckets.other.push(entry);
    }
  }

  const parts = [];
  if (buckets.feat.length > 0) {
    parts.push(`#### ✨ Features\n${buckets.feat.join("\n")}`);
  }
  if (buckets.perf.length > 0) {
    parts.push(`#### ⚡ Performance\n${buckets.perf.join("\n")}`);
  }
  if (buckets.fix.length > 0) {
    parts.push(`#### 🐛 Fixes\n${buckets.fix.join("\n")}`);
  }
  if (buckets.other.length > 0) {
    parts.push(`#### 🔧 Maintenance & Docs\n${buckets.other.join("\n")}`);
  }
  return parts.join("\n\n");
}

const currentRef = runGit(["rev-parse", "-q", "--verify", `refs/tags/${tag}`])
  ? tag
  : "HEAD";
const prevTag = findPreviousTag(tag);
const changelogBody = extractChangelogSection(tag);
const groupedCommits = collectGroupedCommits(prevTag, currentRef);

const sections = [];
if (changelogBody) {
  sections.push(changelogBody);
}
if (groupedCommits) {
  sections.push(`### 提交变更 / Commits\n\n${groupedCommits}`);
}
sections.push(
  `### 下载说明 / Downloads\n` +
    `- **安装版 (Installer)**: \`GhostTV_*_x64-setup.exe\`\n` +
    `- **绿色便携版 (Portable)**: \`GhostTV_${tag}_x64_portable.exe\`\n` +
    `- **Edge / Chrome 一键摸鱼扩展**: \`GhostTV_${tag}_browser-extension.zip\`\n` +
    `- **SHA256 校验**: \`SHA256SUMS.txt\``,
);
if (prevTag) {
  sections.push(
    `**Full Changelog**: https://github.com/${repo}/compare/${prevTag}...${tag}`,
  );
}

const finalNotes = `${sections.join("\n\n---\n\n")}\n`;
writeFileSync(outFile, finalNotes, "utf8");
console.log(`[ghost-tv] Generated release notes for ${tag} -> ${outFile}`);
