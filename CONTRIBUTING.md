# Contributing to AEGIS

This document outlines the contributing guidelines for the AEGIS project.

## Development Workflow

### 1. Branch Naming Convention

```
feature/descriptive-name
bugfix/descriptive-name
docs/improvement
chore/maintenance
```

### 2. Commit Messages

Use [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation
- `style`: Formatting
- `refactor`: Code refactoring
- `test`: Tests
- `chore`: Maintenance

**Examples:**
```
feat(cosmos): add ZK verifier contract

fix(solana): correct credential signature validation

docs(readme): update installation instructions

test(circuits): add nullifier replay attack test
```

### 3. Code Style

- **Rust**: Follow `rustfmt` and `clippy` recommendations
- **TypeScript**: Follow ESLint/Prettier configuration
- **Documentation**: Add doc comments for public APIs

## Testing Requirements

- Unit tests for all functions
- Integration tests for cross-component interactions
- Minimum 85% code coverage
- Security tests for cryptographic functions

## Pull Request Process

1. Ensure all tests pass
2. Update documentation as needed
3. Add tests for new functionality
4. Run `cargo clippy --workspace --all-targets --all-features`
5. Run `cargo fmt --all --check`
6. Request review from maintainers

## Security Policy

- Report security vulnerabilities to security@aegis.network
- Do not disclose vulnerabilities publicly before fix
- Security audits conducted quarterly

## Code of Conduct

- Be respectful and inclusive
- Focus on constructive feedback
- Accept constructive criticism
- Prioritize community over individual preferences

## Review Guidelines

Reviewers should check:

- [ ] Code compiles without warnings
- [ ] Tests pass
- [ ] Security implications considered
- [ ] Documentation updated
- [ ] No unnecessary dependencies added
- [ ] Gas optimization (for smart contracts)
- [ ] Proper error handling
- [ ] Clear commit messages

## Sign-off

All commits must be signed off:
```
git commit -s -m "feat: add new feature"
```

---

For questions, open an issue or join our community discussions.
