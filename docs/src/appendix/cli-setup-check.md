# Paladin Setup Check

Comprehensive environment validation to ensure your Paladin installation is correctly configured.

## Overview

`paladin-cli setup-check` runs a fixed set of checks and prints one section for each of the four
groups, always in this order:

1. **System**: the CLI version and the Rust toolchain
2. **Environment**: whether a `.env` file exists in the working directory
3. **LLM Provider**: OpenAI, Anthropic and DeepSeek keys
4. **Service**: Redis and Qdrant URLs

It checks nothing else. In particular, no object store is checked.

## Command and Options

Build the binary with the `cli` feature. It carries `required-features = ["cli"]` and is not
produced by a default `cargo build`:

```bash
cargo build --release --features cli --bin paladin-cli
```

```text
$ paladin-cli setup-check --help
Check environment setup and configuration

Usage: paladin-cli setup-check [OPTIONS]

Options:
      --verbose  Show detailed diagnostic information
      --quiet    Enable quiet mode (minimal output)
  -h, --help     Print help
```

- `--verbose` adds an "All checks passed" line under each passing row, and a `Skipped:` count to the
  summary when at least one check was skipped.
- `--quiet` is the global flag shared by every subcommand. `setup-check` accepts it, but it
  has no effect on this command: the output is the same with and without it.

There is no machine-readable output option.

## What Is Checked

Each row starts with a mark: `✓` passed, `⚠` warning, `✗` failed, `○` skipped because nothing is
configured. A skipped check is not an error and does not change the exit code.

### System

- **Paladin CLI**: prints the version of the binary. It always passes.
- **Rust Toolchain**: runs `rustc --version` and prints what it returns. The check fails only when
  `rustc` cannot be started. Its exit status is not examined, so a `rustc` that starts and reports an
  error shows a passing row with empty parentheses.

### Environment

The command only tests whether a file named `.env` exists in the working directory. A missing file
is a warning. The file is not opened, read or validated.

`paladin-cli` does not load `.env`. The provider and service checks below read the process
environment, so the variables have to be exported before you run the command:

```bash
set -a; . ./.env; set +a
paladin-cli setup-check
```

### LLM Provider

| Row | Variable | Request made when the variable is set |
|-----|----------|---------------------------------------|
| OpenAI | `OPENAI_API_KEY` | `GET https://api.openai.com/v1/models` |
| Anthropic | `ANTHROPIC_API_KEY` | `POST https://api.anthropic.com/v1/messages`, one token |
| DeepSeek | `DEEPSEEK_API_KEY` | `GET https://api.deepseek.com/v1/models` |

A variable that is unset or empty gives a skipped row that names it, and no request is made.
Otherwise the check passes on a successful (2xx) reply. The addresses are fixed, each request times
out after 10 seconds, and redirects are not followed, so a redirect counts as a failure.

The Anthropic request goes to the Anthropic adapter's default model (the seeded model the CLI was
built with). It asks for at most one output token.

A failed check shows the HTTP status and the provider's reply, with credentials redacted and the
length bounded. An Anthropic failure with a reply also names the model. When no reply arrives, the
message is the request error instead.

### Service

- **Redis** (`REDIS_URL`): only the URL scheme is checked. The value must start with `redis://` or
  `rediss://`. No connection is opened, so a passing row does not mean the server is reachable.
- **Qdrant** (`QDRANT_URL`): one request, `GET <QDRANT_URL>/collections`, with a timeout of
  5 seconds. No API key is sent. The check passes on a successful (2xx) reply.

A variable that is unset or empty gives a skipped row that names it. A failure message does not
show the URL value.

## Output

A run with none of the five variables set, in a directory with no `.env` file, prints the text
below and exits with code 2. `[VERSION]` and `[RUSTC VERSION]` stand for your own CLI version and
`rustc --version` text.

```text
┌═══════════════════════┐
│ Paladin Setup Check │
└═══════════════════════┘



System:
  ✓ Paladin CLI v[VERSION]
  ✓ Rust Toolchain ([RUSTC VERSION])

Environment:
  ⚠ .env file
⚠   Not found - run 'paladin-cli onboarding' to create

LLM Provider:
  ○ OpenAI
ℹ   OPENAI_API_KEY not configured
  ○ Anthropic
ℹ   ANTHROPIC_API_KEY not configured
  ○ DeepSeek
ℹ   DEEPSEEK_API_KEY not configured

Service:
  ○ Redis
ℹ   REDIS_URL not configured
  ○ Qdrant
ℹ   QDRANT_URL not configured

┌═══════════┐
│ Summary │
└═══════════┘
  Passed: 2
  Warnings: 1

⚠ Setup check completed with warnings

┌────────────────────────────────────────────────────────────────┐
│ Next Steps:                                                    │
│ 1. Run 'paladin-cli onboarding' to configure missing providers │
│ 2. Verify environment variables in your .env file              │
│ 3. Run 'paladin-cli setup-check' again to verify               │
└────────────────────────────────────────────────────────────────┘
```

In a terminal, two progress lines, `LLM provider checks complete` and `Service checks complete`,
also appear above the first section. They are written to standard error and are not shown when the
output is redirected. Failure messages (the text under a `✗` row) are written to standard error too.

## Exit Codes

| Exit Code | What sets it |
|-----------|--------------|
| `0` | No row failed and there is no warning. Skipped rows do not count. |
| `1` | At least one row failed: `rustc` could not be started, a provider request failed, or a service check failed. A failure wins over a warning. |
| `2` | No row failed and there is a warning. The only warning is the missing `.env` file. |

Keys exported in the environment do not avoid the warning: without a `.env` file in the working
directory the command exits with `2` at best. The command line parser also exits with `2` when an
option is not recognised.

## Troubleshooting

### The command is not found

The binary is `paladin-cli`. After the build above it is at `target/release/paladin-cli`:

```bash
which paladin-cli
export PATH="$PATH:/path/to/paladin/target/release"
```

### The Rust Toolchain row fails or shows empty parentheses

```bash
rustc --version
```

Install a toolchain, or select a default one, until this prints a version.

### A provider row fails

The message under the row carries the HTTP status and the provider's reply, or the request error
when no reply arrived.

1. Check that the variable is exported in the shell that runs the command, without printing it:

   ```bash
   test -n "$OPENAI_API_KEY" && echo "set" || echo "not set"
   ```

2. Repeat the request yourself:

   ```bash
   curl https://api.openai.com/v1/models \
     -H "Authorization: Bearer $OPENAI_API_KEY"
   ```

3. Run `paladin-cli onboarding` to configure the key again, then export the variables as shown under
   [Environment](#environment).

A request waits at most 10 seconds for a reply. The limit is fixed; when a request error names a
timeout or a connection failure, check the network and any proxy settings in your environment:

```bash
# A proxy URL can hold a user name and password; the sed hides them
env | grep -i proxy | sed -E 's#//[^/]*@#//***@#'
```

### The Redis row fails

Only the scheme of the value can make this row fail. For example,
`REDIS_URL=valkey://example paladin-cli setup-check` prints the row `✗ Redis` and, on standard
error:

```text
✗   Connection failed: Configuration validation failed: Invalid Redis URL format: expected a redis:// or rediss:// URL (value not shown)
```

Use a `redis://` or `rediss://` URL. To test the server itself, which this command does not do:

```bash
redis-cli -u "$REDIS_URL" ping
```

### The Qdrant row fails

The message under the row says whether the request could not be made or which status came back.
Repeat it yourself:

```bash
curl "$QDRANT_URL/collections"
```

The command sends no API key, so a Qdrant server that requires one fails this check.

## Use in CI

A CI job usually has no `.env` file, so it gets exit code `2` when nothing failed. Treat `1` as the
failure and let `2` pass.

```yaml
# GitHub Actions
- name: Validate Paladin Environment
  run: |
    status=0
    paladin-cli setup-check || status=$?
    case "$status" in
      0|2) ;;
      *) exit "$status" ;;
    esac
  env:
    OPENAI_API_KEY: ${{ secrets.OPENAI_API_KEY }}
```

```groovy
// Jenkins
stage('Validate Environment') {
  steps {
    sh '''
      status=0
      paladin-cli setup-check || status=$?
      case "$status" in
        0|2) ;;
        *) exit "$status" ;;
      esac
    '''
  }
}
```

## Related Commands

- **[`paladin-cli onboarding`](cli-onboarding.md)** - Set up environment from scratch
- **[`paladin-cli features`](cli-usage.md)** - Check available features
- **[`paladin-cli agent run`](cli-usage.md)** - Run agents after validation

## See Also

- [CLI Usage Guide](cli-usage.md)
- [Installation Guide](../getting-started/installation.md)
- [Troubleshooting Guide](../operations/troubleshooting.md)
