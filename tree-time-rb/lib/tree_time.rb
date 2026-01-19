# frozen_string_literal: true

# Load the native extension first
require_relative "tree_time/tree_time"
require_relative "tree_time/version"

require "time"

# Fast, cross-language file mtime aggregation library
#
# This module provides functions to get the latest modification time across
# multiple files and directories with nanosecond precision.
#
# @example Basic usage
#   require "tree_time"
#   ns = TreeTime.latest_mtime(["src", "Gemfile"])
#   puts "mtime: #{ns} ns"
#
# @example Human-friendly
#   puts TreeTime.latest_mtime_time(["src"])
#   # => 2024-10-03 18:07:58 UTC
#
# @example RFC3339
#   puts TreeTime.latest_mtime_rfc3339(["."])
#   # => "2024-10-03T18:07:58.123456789Z"
#
# @example With filters
#   puts TreeTime.latest_mtime(["lib"], gitignore: true, exclude: ["*.tmp"])
module TreeTime
  class Error < StandardError; end

  class << self
    alias_method :__native_latest_mtime, :latest_mtime
    alias_method :__native_latest_mtime_ms, :latest_mtime_ms
    alias_method :__native_latest_mtime_time, :latest_mtime_time
    alias_method :__native_latest_mtime_rfc3339, :latest_mtime_rfc3339

    def latest_mtime(*args)
      paths, options = split_paths_and_options(*args)
      __native_latest_mtime(ensure_paths_array(paths), options)
    end

    def latest_mtime_ms(*args)
      paths, options = split_paths_and_options(*args)
      __native_latest_mtime_ms(ensure_paths_array(paths), options)
    end

    def latest_mtime_time(*args)
      paths, options = split_paths_and_options(*args)
      __native_latest_mtime_time(ensure_paths_array(paths), options)
    end

    def latest_mtime_rfc3339(*args)
      paths, options = split_paths_and_options(*args)
      __native_latest_mtime_rfc3339(ensure_paths_array(paths), options)
    end

    private

    def split_paths_and_options(*args)
      options = args.last.is_a?(Hash) ? args.pop : nil
      paths = args.length == 1 ? args[0] : args
      [paths, options]
    end

    def ensure_paths_array(paths)
      paths_array = Array(paths)
      if paths_array.empty?
        raise ArgumentError, "no paths were checked: provide at least one path or glob"
      end

      paths_array
    end
  end
end
