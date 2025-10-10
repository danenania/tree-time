# frozen_string_literal: true

require "mkmf"
require "rb_sys/mkmf"

# Cargo.toml lives at the gem root (two levels up from ext/mstamp)
create_rust_makefile("mstamp") do |r|
  r.ext_dir = File.expand_path("../..", __dir__)
end
