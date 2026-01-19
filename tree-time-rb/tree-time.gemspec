# frozen_string_literal: true

require_relative "lib/tree_time/version"

Gem::Specification.new do |spec|
  spec.name        = "tree-time"
  spec.version     = TreeTime::VERSION
  spec.authors     = ["Dane Schneider"]
  spec.email       = ["dane@danenania.com"]

  spec.summary     = "Fast, cross-language file mtime aggregation library"
  spec.description = "Get the latest modification time across directories, files, or glob patterns with nanosecond precision. Built with Rust for maximum performance."
  spec.homepage    = "https://github.com/danenania/tree-time"
  spec.license     = "MIT"
  spec.required_ruby_version = ">= 3.0.0"

  spec.metadata["homepage_uri"] = spec.homepage
  spec.metadata["source_code_uri"] = spec.homepage
  spec.metadata["changelog_uri"] = "#{spec.homepage}/blob/main/CHANGELOG.md"

  # Specify which files should be added to the gem when it is released.
  spec.files = Dir.chdir(__dir__) { `git ls-files -z`.split("\x0") }
  # Exclude built native artifacts just in case they exist in the working tree
  spec.files.reject! { |f| f.end_with?(".bundle", ".so", ".dll") }

  spec.bindir = "exe"
  spec.executables = []
  spec.require_paths = ["lib"]

  # Native extension
  spec.extensions = ["extconf.rb"]

  # Runtime dependencies
  spec.add_dependency "rb_sys", "= 0.9.117"

  # Development dependencies
  spec.add_development_dependency "rake", "~> 13.0"
  spec.add_development_dependency "rake-compiler", "~> 1.2"
  spec.add_development_dependency "rspec", "~> 3.0"
end
