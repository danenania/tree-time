const nativeBinding = require('./index.js')

const {
  latestMtime: nativeLatestMtime,
  latestMtimeMs: nativeLatestMtimeMs,
  latestMtimeRfc3339: nativeLatestMtimeRfc3339,
  latestMtimeDate: nativeLatestMtimeDate
} = nativeBinding

// Helper to parse variadic arguments (paths + optional options object)
function parseVariadicArgs(args) {
  if (args.length === 0) {
    return { paths: [], options: undefined }
  }

  const lastArg = args[args.length - 1]

  // Check if last arg is an options object (has known option properties)
  const isOptions = lastArg != null
    && typeof lastArg === 'object'
    && !Array.isArray(lastArg)
    && (
      'exclude' in lastArg ||
      'include' in lastArg ||
      'followSymlinks' in lastArg ||
      'gitignore' in lastArg ||
      'ignoreHidden' in lastArg ||
      'maxDepth' in lastArg ||
      'threads' in lastArg ||
      'timeoutMs' in lastArg ||
      'cwd' in lastArg
    )

  if (isOptions) {
    const pathsArgs = args.slice(0, -1)
    // Support array form: if single arg before options is an array, use it directly
    // This allows: latestMtime(["a", "b"], { gitignore: true })
    // alongside: latestMtime("a", "b", { gitignore: true })
    const paths = pathsArgs.length === 1 && Array.isArray(pathsArgs[0])
      ? pathsArgs[0]
      : pathsArgs
    return { paths, options: lastArg }
  }

  // No options - just paths
  // Support array form here too: latestMtime(["a", "b"])
  const paths = args.length === 1 && Array.isArray(args[0])
    ? args[0]
    : Array.from(args)
  return { paths, options: undefined }
}

function latestMtime(...args) {
  const { paths, options } = parseVariadicArgs(args)
  return nativeLatestMtime(paths, options)
}

function latestMtimeMs(...args) {
  const { paths, options } = parseVariadicArgs(args)
  return nativeLatestMtimeMs(paths, options)
}

function latestMtimeRfc3339(...args) {
  const { paths, options } = parseVariadicArgs(args)
  return nativeLatestMtimeRfc3339(paths, options)
}

function latestMtimeDate(...args) {
  const { paths, options } = parseVariadicArgs(args)
  return nativeLatestMtimeDate(paths, options)
}

module.exports.latestMtime = latestMtime
module.exports.latestMtimeMs = latestMtimeMs
module.exports.latestMtimeRfc3339 = latestMtimeRfc3339
module.exports.latestMtimeDate = latestMtimeDate
