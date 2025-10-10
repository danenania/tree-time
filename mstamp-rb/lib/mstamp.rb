# frozen_string_literal: true

# Load the native extension first
require_relative "mstamp/mstamp"
require_relative "mstamp/version"

# Fast, cross-language file mtime aggregation library
#
# This module provides functions to get the latest modification time across
# multiple files and directories with nanosecond precision.
#
# @example Basic usage
#   require "mstamp"
#   ns = Mstamp.latest_mtime(["src", "Gemfile"])
#   puts "mtime: #{ns} ns"
#
# @example Human-friendly
#   puts Mstamp.latest_mtime_time(["src"])
#   # => 2024-10-03 18:07:58 UTC
#
# @example RFC3339
#   puts Mstamp.latest_mtime_rfc3339(["."])
#   # => "2024-10-03T18:07:58.123456789Z"
#
# @example With filters
#   puts Mstamp.latest_mtime(["lib"], gitignore: true, exclude: ["*.tmp"])
module Mstamp
  class Error < StandardError; end
end
