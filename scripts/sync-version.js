// Keeps every release version field aligned with package.json.
//   node scripts/sync-version.js          -> rewrite mismatched fields
//   node scripts/sync-version.js --check  -> fail (exit 1) on any mismatch
const fs = require('fs');
const path = require('path');

const root = path.join(__dirname, '..');
const check = process.argv.includes('--check');
const version = JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8')).version;
if (!/^\d+\.\d+\.\d+$/.test(version)) {
  console.error(`package.json version is not plain semver: ${version}`);
  process.exit(1);
}

const targets = [
  {
    file: 'src-tauri/tauri.conf.json',
    pattern: /("version":\s*")(\d+\.\d+\.\d+)(")/
  },
  {
    file: 'src-tauri/Cargo.toml',
    pattern: /(\[package\][\s\S]*?\nversion = ")(\d+\.\d+\.\d+)(")/
  },
  {
    file: 'src-tauri/Cargo.lock',
    pattern: /(\[\[package\]\]\nname = "palguard"\nversion = ")(\d+\.\d+\.\d+)(")/
  }
];

let mismatches = 0;
for (const target of targets) {
  const filePath = path.join(root, target.file);
  const content = fs.readFileSync(filePath, 'utf8');
  const match = content.match(target.pattern);
  if (match === null) {
    console.error(`${target.file}: version field not found`);
    process.exit(1);
  }
  if (match[2] === version) continue;
  mismatches += 1;
  if (check) {
    console.error(`${target.file}: ${match[2]} != package.json ${version}`);
  } else {
    fs.writeFileSync(filePath, content.replace(target.pattern, `$1${version}$3`), 'utf8');
    console.log(`${target.file}: ${match[2]} -> ${version}`);
  }
}
if (check && mismatches > 0) process.exit(1);
console.log(`version ${version}: ${check ? 'in sync' : 'synced'}`);
