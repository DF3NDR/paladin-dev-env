# Paladin Setup Check

Comprehensive environment validation to ensure your Paladin installation is correctly configured.

## Overview

`paladin-cli setup-check` runs a fixed set of checks and prints one section for each of the four
groups, always in this order:

1. **System**: the CLI version and the Rust toolchain
2. **Environment**: whether the `.env` file in the working directory was loaded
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
- `--quiet` is the global flag shared by every subcommand. With it, only the rows that warn or
  fail are printed: the row name on standard output and its message on standard error. Nothing is
  printed when no row warns or fails, and the exit codes are those listed under
  [Exit Codes](#exit-codes). It wins over `--verbose`.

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

Every `paladin-cli` command loads the file `.env` from the working directory when it starts, and the
checks below then read the process environment. No export step is needed. (`--help`, `--version` and
a usage error exit before the file is read.)

- A variable that is already set in the environment wins. The file only fills variables that are
  unset. A variable exported with an empty value is set, so it also wins, and its provider then shows
  as not configured.
- Only the `.env` in the working directory is read. Parent directories are not searched.
- The debug builds of `paladin` and `paladin-server` load `./.env` with the same rules and print
  the same warning line. Release builds of those two read no `.env`.
- The file can set any variable, not only keys, except a
  [loader variable](#only-run-paladin-cli-in-directories-you-trust). A copy of `.env.example`, for
  example, also sets `RUST_LOG` and several `APP_*` settings. Where a name appears twice, the first
  line counts.
- Values are taken as written: a file that would
  [expand a variable](#only-run-paladin-cli-in-directories-you-trust) with `$` is not loaded.
- Loading prints nothing.

The `.env file` row says what happened:

| Row | Mark | Meaning |
|-----|------|---------|
| `.env file (loaded)` | `✓` | The file was read and loaded |
| `.env file` | `⚠` | There is no `.env` file in the working directory |
| `.env file (partly loaded)` | `⚠` | A line could not be parsed. That line and the lines after it were not loaded |
| `.env file (not loaded)` | `⚠` | Nothing was loaded: the file names a loader variable, would expand a variable with `$`, cannot be read, is not UTF-8, holds a NUL byte, or is a directory |

A malformed line is reported by its number, and its text is never shown:

```text
Environment:
  ⚠ .env file (partly loaded)
⚠   Line 3 could not be read; that line and the lines after it were not loaded
```

Every other command prints one line on standard error for such a file, also with `--quiet`, then
carries on:

```text
Warning: .env: Line 3 could not be read; that line and the lines after it were not loaded
```

### Only run `paladin-cli` in directories you trust

A `.env` that you did not write sets variables in a process that holds your credentials. The
environment wins, so the file cannot replace a variable that you have already set. It can set every
variable that you have not, apart from loader variables, and it cannot copy the variables that you
have set into its values. A file that tries either is refused.

**Loader variables are refused.** A file that names a variable starting with `LD_` or `DYLD_`, such
as `LD_PRELOAD` or `DYLD_INSERT_LIBRARIES`, is refused as a whole: nothing is loaded from it, not
even the lines above that name. These variables can load code into the programs that `paladin-cli`
starts (`setup-check` starts `rustc`, and an MCP tool server is another). `setup-check` shows the
refusal as a warning that names the variable and never its value:

```text
Environment:
  ⚠ .env file (not loaded)
⚠   The file names LD_PRELOAD, a variable that can load code into other programs; nothing was loaded from it
```

Remove the line to have the file loaded. A loader variable that you export yourself is not affected.
Lines after the first line that cannot be parsed are never read, so a loader variable there is not
loaded and does not refuse the lines above it.

**Variable expansion is refused.** In a `.env` file, `$NAME` and `${NAME}` normally stand for the
value of another variable, taken from your environment first. A line such as
`QDRANT_URL=http://host/${ANTHROPIC_API_KEY}` would put a key that you exported, or any other
exported secret, into an address that `setup-check` then requests. So a file with such a value is refused as a whole, and
nothing is loaded from it. `setup-check` names the line and the variable that it sets, never the
value:

```text
Environment:
  ⚠ .env file (not loaded)
⚠   Line 2 sets QDRANT_URL with a `$` that is read as a variable reference, which can copy an exported secret into it; nothing was loaded from the file. Write `\$`, or put the value in single quotes, to keep a `$` as text
```

The rule covers every `$` that would be read as a reference, also one that names no variable, as in
`pa$$word`. It does not cover a `$` that is plain text:

| Value in `.env` | Result |
|-----------------|--------|
| `$NAME`, `${NAME}`, `a$b`, `pa$$word` | refused |
| `"${NAME}"`, `"$NAME/path"` | refused: double quotes do not protect a `$` |
| `'$NAME'`, `'pa$$word'` | loaded as written, because of the single quotes |
| `\$NAME`, `"\$NAME"` | loaded as `$NAME`, because of the backslash |
| `value # costs $5` | loaded: the `$` is in a comment |

To keep a password that holds a `$`, put the whole value in single quotes. A file that relied on
`${NAME}` has to be rewritten with the value itself, or the variable exported in your shell.

**The refusals do not make a directory safe.**

- A provider base URL such as `OPENAI_BASE_URL`, or a proxy such as `HTTPS_PROXY`, from the file
  still applies. It can send a request that carries a key that you exported in the shell to a host
  that the file names.
- The directory can still choose the `rustc` that `setup-check` runs, which can be a program in that
  directory. `RUSTUP_TOOLCHAIN` in the file does that, and so does a `rust-toolchain.toml` beside
  it, with no `.env` at all.
- Other variables that change which code a started program runs are not refused. `NODE_OPTIONS` and
  `PYTHONPATH` do so for tool servers written for Node.js or Python.

Read the `.env` of a cloned or shared directory before you run any `paladin-cli` command there, or
run the command from a directory of your own.

### LLM Provider

| Row | Variable | Request made when the variable is set |
|-----|----------|---------------------------------------|
| OpenAI | `OPENAI_API_KEY` | `GET https://api.openai.com/v1/models` |
| Anthropic | `ANTHROPIC_API_KEY` | `POST https://api.anthropic.com/v1/messages`, one token |
| DeepSeek | `DEEPSEEK_API_KEY` | `GET https://api.deepseek.com/v1/models` |

A row with a configured key says where the key came from, on a passing and on a failing row:
`(key from environment)` or `(key from .env)`, for example `✗ OpenAI (key from .env)`. When both set
the variable, the environment's value is the one used and the row says `key from environment`.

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
| `2` | No row failed and there is a warning. Every cause is on the `.env file` row: the file is missing, it is malformed or unreadable, or it was refused because it names a loader variable or would expand a variable with `$`. |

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

1. Read where the key in use came from, `(key from environment)` or `(key from .env)`. An exported
   value wins over the file, so an old exported key hides a new one in `.env`. Run
   `unset OPENAI_API_KEY` to let the file supply it.

2. Repeat the request yourself with the same key. A key that is only in `.env` is not in your shell;
   enter it first with `read -rs OPENAI_API_KEY`, which does not echo it:

   ```bash
   curl https://api.openai.com/v1/models \
     -H "Authorization: Bearer $OPENAI_API_KEY"
   ```

3. Run `paladin-cli onboarding` to set the key again. It writes `.env`, and an exported value of the
   same name still wins over it.

A request waits at most 10 seconds for a reply. The limit is fixed; when a request error names a
timeout or a connection failure, check the network and any proxy settings in your environment
(`env | grep -i proxy`) and in `.env`.

### A provider row says not configured

The key is in neither source that the command reads. Check these, in order:

- The variable is exported with an empty value, which wins over `.env`.
- The command runs in a directory other than the one that holds `.env`.
- The `.env file` row is a warning: the key is on or after the line it names, or the file was
  refused because it names a loader variable.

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
