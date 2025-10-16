# Contributing to GoLinks-rs

Thank you for considering contributing to GoLinks-rs! We welcome contributions from everyone.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [How to Contribute](#how-to-contribute)
- [Pull Request Process](#pull-request-process)
- [Coding Guidelines](#coding-guidelines)
- [Testing](#testing)
- [Reporting Bugs](#reporting-bugs)
- [Suggesting Features](#suggesting-features)

## Code of Conduct

This project and everyone participating in it is governed by our [Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/golinks-rs.git`
3. Add upstream remote: `git remote add upstream https://github.com/0xRaduan/golinks-rs.git`
4. Create a new branch: `git checkout -b feature/your-feature-name`

## Development Setup

### Prerequisites

- Rust 1.70 or higher
- SQLite3 (usually pre-installed on most systems)
- Git

### Building from Source

```bash
# Clone the repository
git clone https://github.com/0xRaduan/golinks-rs.git
cd golinks-rs

# Build the project
cargo build

# Run tests
cargo test

# Run the application
cargo run

# Run with debug logging
RUST_LOG=debug cargo run
```

### Development Tools

We recommend using:
- **cargo-watch** for auto-reloading: `cargo install cargo-watch`
- **rustfmt** for code formatting: `rustup component add rustfmt`
- **clippy** for linting: `rustup component add clippy`

### Quick Development Loop

```bash
# Auto-restart on code changes
cargo watch -x run

# Run tests on changes
cargo watch -x test

# Run clippy on changes
cargo watch -x clippy
```

## How to Contribute

### Good First Issues

Look for issues labeled `good first issue` - these are great for newcomers!

### Types of Contributions

- **Bug fixes**: Fix issues reported in the issue tracker
- **Features**: Implement new features from the roadmap
- **Documentation**: Improve docs, add examples, fix typos
- **Tests**: Add or improve test coverage
- **Performance**: Optimize code for speed or memory
- **Refactoring**: Improve code quality and structure

## Pull Request Process

1. **Update your fork** before starting work:
   ```bash
   git fetch upstream
   git checkout main
   git merge upstream/main
   ```

2. **Create a feature branch**:
   ```bash
   git checkout -b feature/your-feature-name
   ```

3. **Make your changes**:
   - Write clear, concise commit messages
   - Follow the coding guidelines below
   - Add tests for new functionality
   - Update documentation as needed

4. **Test your changes**:
   ```bash
   cargo test
   cargo clippy
   cargo fmt --check
   ```

5. **Commit your changes**:
   ```bash
   git add .
   git commit -m "Add feature: brief description"
   ```

6. **Push to your fork**:
   ```bash
   git push origin feature/your-feature-name
   ```

7. **Open a Pull Request**:
   - Go to the original repository
   - Click "New Pull Request"
   - Select your fork and branch
   - Fill out the PR template
   - Link any related issues

8. **Respond to feedback**:
   - Address review comments
   - Push additional commits to your branch
   - Request re-review when ready

### PR Requirements

Before your PR can be merged, it must:
- [ ] Pass all CI checks (tests, clippy, formatting)
- [ ] Include tests for new functionality
- [ ] Update documentation if needed
- [ ] Have a clear description of changes
- [ ] Be reviewed and approved by a maintainer

## Coding Guidelines

### Rust Style

- Follow the [Rust Style Guide](https://doc.rust-lang.org/nightly/style-guide/)
- Use `cargo fmt` to format code
- Use `cargo clippy` to catch common mistakes
- Write idiomatic Rust code

### Code Organization

- Keep functions small and focused
- Use meaningful variable and function names
- Add comments for complex logic
- Organize code into logical modules

### Error Handling

- Use `Result<T, E>` for operations that can fail
- Provide meaningful error messages
- Don't use `unwrap()` or `expect()` in production code
- Use `?` operator for error propagation

### Documentation

- Add doc comments for public APIs
- Include examples in doc comments where helpful
- Keep comments up-to-date with code changes

### Example

```rust
/// Creates a new short link and saves it to the database.
///
/// # Arguments
///
/// * `short` - The short name for the link (e.g., "github")
/// * `url` - The full URL to redirect to
///
/// # Examples
///
/// ```
/// let link = create_link("gh", "https://github.com").await?;
/// ```
///
/// # Errors
///
/// Returns an error if:
/// - The short name already exists
/// - The URL is invalid
/// - The database operation fails
pub async fn create_link(short: &str, url: &str) -> Result<GoLink, Error> {
    // Implementation
}
```

## Testing

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run a specific test
cargo test test_name

# Run benchmarks
cargo bench
```

### Writing Tests

- Write unit tests for individual functions
- Write integration tests for end-to-end functionality
- Test both success and error cases
- Use descriptive test names

### Test Coverage

We aim for high test coverage. Please add tests for:
- New features
- Bug fixes
- Edge cases
- Error conditions

## Reporting Bugs

### Before Submitting

1. Check if the bug has already been reported
2. Test with the latest version
3. Gather information about your environment

### Bug Report Template

Use the bug report template when creating an issue. Include:
- Clear description of the bug
- Steps to reproduce
- Expected behavior
- Actual behavior
- Environment details (OS, Rust version, etc.)
- Relevant logs or error messages

## Suggesting Features

### Before Submitting

1. Check if the feature has already been requested
2. Consider if it fits the project's scope
3. Think about implementation challenges

### Feature Request Template

Use the feature request template when creating an issue. Include:
- Clear description of the feature
- Use case and motivation
- Proposed solution
- Alternative approaches considered
- Willingness to implement it yourself

## Development Workflow

### Branch Naming

- `feature/description` - New features
- `fix/description` - Bug fixes
- `docs/description` - Documentation changes
- `refactor/description` - Code refactoring
- `test/description` - Test improvements

### Commit Messages

Follow the conventional commit format:

```
type(scope): brief description

Longer explanation if needed.

Fixes #123
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Test changes
- `chore`: Build process or auxiliary tool changes

**Examples:**
```
feat(api): add bulk delete endpoint
fix(db): resolve connection pool exhaustion
docs(readme): update installation instructions
```

## Getting Help

- **Questions**: Open a discussion or issue
- **Chat**: Join our community (if available)
- **Email**: Contact maintainers for private matters

## Recognition

Contributors will be:
- Listed in CHANGELOG.md
- Mentioned in release notes
- Added to the contributors list

Thank you for contributing to GoLinks-rs!
