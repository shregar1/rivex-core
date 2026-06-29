Gem::Specification.new do |s|
  s.name        = 'rivex'
  s.version     = '0.1.0'
  s.summary     = 'Rivex — high-performance Rust HTTP engine for Ruby'
  s.description = 'Ruby bindings for the Rivex Rust core: HTTP server, password hashing, JWT, caching, validation, and more — all backed by native Rust via FFI.'
  s.authors     = ['Rivex Contributors']
  s.email       = 'dev@rivex.dev'
  s.files       = Dir['lib/**/*.rb'] + ['LICENSE', 'README.md']
  s.homepage    = 'https://github.com/rivex-dev/core.rivex.vexarr.com'
  s.license     = 'MIT'
  s.required_ruby_version = '>= 3.0'
  s.add_dependency 'ffi', '~> 1.15'
end
