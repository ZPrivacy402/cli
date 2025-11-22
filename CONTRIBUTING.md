# Contributing to ZPrivacy402 CLI

Thank you for your interest in contributing to ZPrivacy402 CLI! We welcome contributions from the community.

## Ways to Contribute

- **Bug Reports**: Found a bug? Open an issue with detailed reproduction steps
- **Feature Requests**: Have an idea? Open an issue describing the feature
- **Code Contributions**: Submit pull requests for bug fixes or new features
- **Documentation**: Help improve our docs, examples, and guides
- **Testing**: Test on different platforms and report issues

## Development Setup

### Prerequisites

- Rust 1.75+ (`rustup update stable`)
- Git
- Solana CLI (for integration testing)

### Clone and Build

```bash
git clone https://github.com/ZPrivacy402/cli
cd cli
cargo build
cargo test
```

### Run Development Version

```bash
cargo run -- assess --amount 100 --recipient test --intent "Test transaction"
```

## Code Guidelines

### Rust Style

- Follow [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Run `cargo fmt` before committing
- Run `cargo clippy` and fix all warnings
- Write tests for new features
- Add documentation comments (`///`) for public APIs

### Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: add wallet import command
fix: resolve proof verification bug
docs: update README examples
test: add integration tests for submit command
```

### Pull Request Process

1. **Fork** the repository
2. **Create** a feature branch (`git checkout -b feature/amazing-feature`)
3. **Commit** your changes (`git commit -m 'feat: add amazing feature'`)
4. **Push** to your fork (`git push origin feature/amazing-feature`)
5. **Open** a Pull Request

### PR Checklist

- [ ] Tests pass (`cargo test`)
- [ ] Code is formatted (`cargo fmt`)
- [ ] No clippy warnings (`cargo clippy`)
- [ ] Documentation updated (if applicable)
- [ ] CHANGELOG.md updated
- [ ] Commit messages follow conventional commits

## Testing

### Run All Tests

```bash
cargo test
```

### Run Specific Tests

```bash
cargo test assess
cargo test prover
```

### Integration Tests

```bash
cargo test --test integration
```

## Documentation

### Build Docs

```bash
cargo doc --open
```

### Update README

When adding new commands or features, update:
- README.md (usage examples)
- Help text in command definitions
- API documentation comments

## Release Process

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Create git tag: `git tag -a v1.0.0 -m "Release v1.0.0"`
4. Push tag: `git push --tags`
5. CI will automatically publish to crates.io and create GitHub release

## Community

- **Twitter/X**: [@ZPrivacy402](https://x.com/ZPrivacy402)
- **Email**: dev@zprivacy402.com

## Code of Conduct

Be respectful, inclusive, and constructive in all interactions.

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
