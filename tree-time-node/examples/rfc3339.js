// RFC3339 output example
const { latestMtimeRfc3339 } = require('../index.js');

async function main() {
  // Get RFC3339 formatted timestamp
  const timestamp = await latestMtimeRfc3339(['.']);
  console.log(timestamp);
  // Example output: "2024-10-03T18:07:58.123456789Z"

  // This format is great for logging and human-readable output
  console.log(`\nLast modified at: ${timestamp}`);
}

main().catch(console.error);
