Gem::Specification.new do |s|
  s.name        = 'rivex'
  s.version     = '0.1.0'
  s.summary     = 'Rivex — high-performance Rust HTTP engine for Ruby'
  s.description = 'Ruby bindings for the Rivex Rust core: HTTP server, password hashing, JWT, caching, validation, and more — all backed by native Rust via FFI.'
  s.authors     = ['Shreyansh Singh']
  s.email       = 'sengarsinghshreyansh@gmail.com'
  s.files       = Dir['lib/**/*.rb'] + ['LICENSE', 'README.md']
  s.homepage    = 'https://github.com/shregar1/rivex-core'
  s.license     = 'MIT'
  s.required_ruby_version = '>= 3.0'
  s.add_dependency 'ffi', '~> 1.15'
end
