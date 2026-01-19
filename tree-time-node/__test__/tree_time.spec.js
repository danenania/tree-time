const { describe, it, before, after } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs/promises');
const path = require('node:path');
const os = require('node:os');

// Import tree-time functions
const {
  latestMtime,
  latestMtimeMs,
  latestMtimeRfc3339,
  latestMtimeDate
} = require('..');

describe('tree-time', () => {
  let tmpDir;
  let testFile;

  before(async () => {
    // Create a temporary directory for tests
    tmpDir = await fs.mkdtemp(path.join(os.tmpdir(), 'tree-time-test-'));
    testFile = path.join(tmpDir, 'test.txt');
    await fs.writeFile(testFile, 'test content');
  });

  after(async () => {
    // Clean up
    await fs.rm(tmpDir, { recursive: true, force: true });
  });

  it('latestMtime returns BigInt for a known file', async () => {
    const result = await latestMtime(testFile);
    assert.strictEqual(typeof result, 'bigint', 'Result should be a BigInt');
    assert.ok(result > 0n, 'BigInt should be positive');
  });

  it('latestMtimeMs matches floor division of BigInt/1e6', async () => {
    const ns = await latestMtime(testFile);
    const ms = await latestMtimeMs(testFile);

    const expectedMs = Number(ns / 1000000n);
    assert.strictEqual(ms, expectedMs, 'Milliseconds should match floor(ns/1e6)');
  });

  it('latestMtimeDate returns Date and matches ms value', async () => {
    const ms = await latestMtimeMs(testFile);
    const date = await latestMtimeDate(testFile);

    assert.ok(date instanceof Date, 'Result should be a Date object');
    assert.strictEqual(date.getTime(), ms, 'Date.getTime() should match milliseconds');
  });

  it('latestMtimeRfc3339 parses to same instant', async () => {
    const rfc3339 = await latestMtimeRfc3339(testFile);
    const date = await latestMtimeDate(testFile);

    // Parse RFC3339 string to Date
    const parsedDate = new Date(rfc3339);

    assert.strictEqual(
      parsedDate.getTime(),
      date.getTime(),
      'Parsed RFC3339 should match Date timestamp'
    );

    // Check format matches RFC3339 with nanosecond precision
    assert.match(
      rfc3339,
      /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{9}Z$/,
      'Should match RFC3339 format with nanoseconds'
    );
  });

  it('Invalid glob rejects promise with readable message', async () => {
    await assert.rejects(
      async () => {
        await latestMtime(tmpDir, { include: ['[invalid'] });
      },
      (err) => {
        assert.ok(err.message.includes('glob') || err.message.includes('pattern'),
          'Error message should mention glob or pattern');
        return true;
      },
      'Should reject with glob error'
    );
  });

  it('Empty paths array rejects with error', async () => {
    await assert.rejects(
      async () => {
        await latestMtime();
      },
      (err) => {
        assert.ok(err.message.includes('path') || err.message.includes('required') || err.message.includes('checked'),
          'Error message should mention path, required, or checked');
        return true;
      },
      'Should reject with parameter error'
    );
  });

  it('Timeout option is accepted (may or may not trigger)', async () => {
    // Note: This test is inherently flaky since the timeout may or may not trigger
    // depending on machine speed. We just verify the option is accepted.
    try {
      // Use a very small timeout - may or may not trigger
      const result = await latestMtime(tmpDir, { timeoutMs: 1 });
      // If it succeeds, that's okay - the operation was fast enough
      assert.ok(result > 0n, 'Should return valid timestamp if no timeout');
    } catch (err) {
      // If it times out, verify the error message
      assert.strictEqual(err.message, 'timeout', 'Timeout error should say "timeout"');
    }
  });

  it('Works with multiple paths', async () => {
    const file2 = path.join(tmpDir, 'test2.txt');
    await fs.writeFile(file2, 'test content 2');

    const result = await latestMtime(testFile, file2);
    assert.ok(result > 0n, 'Should return valid timestamp for multiple paths');
  });

  it('Works with options (exclude, gitignore)', async () => {
    const result = await latestMtime(tmpDir, {
      exclude: ['*.tmp'],
      gitignore: true
    });
    assert.ok(result > 0n, 'Should work with options');
  });

  it('All formats return consistent timestamps for same file', async () => {
    const ns = await latestMtime(testFile);
    const ms = await latestMtimeMs(testFile);
    const rfc3339 = await latestMtimeRfc3339(testFile);
    const date = await latestMtimeDate(testFile);

    // Verify all represent the same instant (within ms precision)
    const nsAsMs = Number(ns / 1000000n);
    assert.strictEqual(ms, nsAsMs, 'ns and ms should be consistent');
    assert.strictEqual(date.getTime(), ms, 'date and ms should be consistent');

    const parsedRfc = new Date(rfc3339);
    assert.strictEqual(parsedRfc.getTime(), ms, 'rfc3339 and ms should be consistent');
  });
});
