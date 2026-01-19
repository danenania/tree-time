// Basic usage example
const { latestMtime } = require('../index.js');

async function main() {
  // Get the latest modification time for src directory
  const ns = await latestMtime(['src']);
  console.log(`Latest mtime: ${ns}ns`);

  // You can also check multiple paths
  const multiNs = await latestMtime(['src', 'package.json', 'README.md']);
  console.log(`Latest mtime (multiple paths): ${multiNs}ns`);
}

main().catch(console.error);
