// Example with options
const { latestMtime, latestMtimeMs, latestMtimeDate } = require('../index.js');

async function main() {
  // Use options to customize behavior
  const ns = await latestMtime(['src', 'tests'], {
    exclude: ['*.tmp', '*.log'],
    gitignore: true,
    threads: 4,
    maxDepth: 5
  });

  console.log(`Latest mtime with options: ${ns}ns`);

  // Get milliseconds for compatibility with JavaScript Date
  const ms = await latestMtimeMs(['src'], {
    exclude: ['node_modules/**'],
    ignoreHidden: true
  });

  console.log(`Latest mtime in ms: ${ms}`);

  // Get as Date object
  const date = await latestMtimeDate(['.'], {
    gitignore: true,
    followSymlinks: false
  });

  console.log(`Latest mtime as Date: ${date.toISOString()}`);

  // Example with timeout
  try {
    await latestMtime(['/very/large/directory'], {
      timeoutMs: 5000 // 5 second timeout
    });
  } catch (err) {
    if (err.message === 'timeout') {
      console.error('Operation timed out!');
    } else {
      throw err;
    }
  }
}

main().catch(console.error);
