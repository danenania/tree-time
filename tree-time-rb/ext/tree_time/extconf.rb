# frozen_string_literal: true

require "mkmf"
require "rb_sys/mkmf"

# Cargo.toml lives at the gem root (two levels up from ext/tree_time)
create_rust_makefile("tree_time") do |r|
  r.ext_dir = File.expand_path("../..", __dir__)
end
