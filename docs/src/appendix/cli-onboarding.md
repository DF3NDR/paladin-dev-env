# Paladin Onboarding Wizard

Interactive setup wizard to configure your Paladin environment quickly and correctly.

## Overview

The `paladin-cli onboarding` command is a step-by-step wizard. It works in the current directory and:
- Asks which providers to configure (OpenAI, Anthropic, DeepSeek)
- Asks for an API key for each one, without echoing it
- Tests each key with one request to the provider
- Writes the keys to a `.env` file
- Writes four sample configuration files into `examples/`, if you want them
- Prints next steps

The wizard needs a terminal. See [Limits](#limits).

## Quick Start

The `paladin-cli` binary carries `required-features = ["cli"]` and is not produced by a default
`cargo build`; build it once with `cargo build --release --features cli --bin paladin-cli`.

From crates.io, install it instead:

```bash
cargo install paladin-ai --features cli --locked --bin paladin-cli
```

The `cli` feature is required, and `--locked` builds against the lockfile published with the crate.

```bash
# Run the wizard
paladin-cli onboarding
```

The `onboarding` subcommand takes no flags beyond the two global ones, and the wizard's output does
not change with either of them:

```text
$ paladin-cli onboarding --help
Interactive onboarding wizard for initial setup

Usage: paladin-cli onboarding [OPTIONS]

Options:
      --quiet    Enable quiet mode (minimal output)
      --verbose  Enable verbose mode (detailed output)
  -h, --help     Print help
```

## Wizard Flow

The screens below are shortened: the step titles and some blank lines are left out.

### Step 1: Welcome Screen

```text
┌═══════════════════════════════┐
│ Welcome to Paladin! 🛡️ │
└═══════════════════════════════┘

✓ Let's get you set up with a multi-agent orchestration framework.

This wizard will help you:
  • Configure LLM provider API keys
  • Set up your environment file
  • Validate API connectivity
  • Generate sample configurations

Ready to begin? [Y/n]
```

The default is yes. If you answer no, the wizard ends with `Error: Operation cancelled by user`.

### Step 2: Provider Selection

```text
Select one or more LLM providers to configure:

Select providers (use Space to select, Enter to confirm):
> [x] OpenAI
  [ ] Anthropic
  [ ] DeepSeek
```

OpenAI is preselected, and you may choose several. If you choose none, the wizard prints
`At least one provider must be selected.` and then ends with
`Error: Configuration validation failed: No providers selected`. It does not ask again, so run it
once more.

| Provider | Variable written to `.env` |
|----------|----------------------------|
| OpenAI | `OPENAI_API_KEY` |
| Anthropic | `ANTHROPIC_API_KEY` |
| DeepSeek | `DEEPSEEK_API_KEY` |

### Step 3: API Key Input

```text
Enter your OpenAI API key:

OPENAI_API_KEY: [hidden]

✓ Configured 1 API key(s)
```

There is one prompt for each provider you chose. Nothing is echoed while you type or paste; after
Enter the line shows `[hidden]`. An empty entry asks again. The wizard does not check the format of
a key, and it asks even when the key is already set in your environment.

### Step 4: API Key Validation

```text
Testing API connectivity...

⠏ OpenAI ✓

✓ All API keys validated successfully!
```

For OpenAI and DeepSeek the wizard requests the list of models. For Anthropic it sends a message
request for at most one output token to the Anthropic adapter's default model. Each request has a
timeout of 10 seconds and follows no redirect. The wizard shows one result line per provider and one
summary line.

A key that fails does not stop the setup, and it is still written to `.env`:

```text
⠏ OpenAI ✗
✗ Validation failed: Paladin execution error: API request failed: error sending request for url (https://api.openai.com/v1/models)

⚠ You can continue setup, but verify your API key later.

⚠ 1 of 1 API key validations failed; setup continues
```

### Step 5: Environment File Creation

Without a `.env` file the wizard prints `Creating new .env file...` and writes one. With one, it
asks:

```text
⚠ Found existing file: .env

How should we proceed?:
  Overwrite (replace existing file)
  Skip (keep existing file)
  Merge (combine configurations)
```

No entry is highlighted at first; move with the arrow keys and press Enter. On unix a file that the
wizard writes gets mode 0600. **The wizard makes no backup.** Copy the file first, outside your
project directory so that the copy cannot be committed, and delete the copy when you are done:

```bash
cp -p .env ~/paladin-env.backup
```

**Overwrite** replaces the whole file. Nothing from the old one is kept.

**Skip** leaves the file as it is. The keys you entered are not saved anywhere, so add them by hand.

**Merge** updates the keys you entered. It keeps your other OpenAI, Anthropic and DeepSeek keys and
every setting whose name does not end in `_API_KEY`, in no fixed order. It also loses data, which is
a known defect:

- Merge drops every comment in the existing file. The commented optional settings that a new file
  gets are not added either.
- Merge drops every other name that ends in `_API_KEY`. A `ZAI_API_KEY` or `GEMINI_API_KEY` line is
  gone afterwards.
- A line without `=` is dropped.
- A line written as `export NAME=value` is read as the name `export NAME`, so an exported API key is
  lost as well.
- If the file is not valid UTF-8, nothing of it is kept, and the wizard still prints
  `Merged with existing .env file`.

If any of this matters to you, choose Skip and edit the file by hand.

**Generated .env example** (a new file; the order of the key lines is not fixed):
```bash
# Paladin Environment Configuration
# Generated by 'paladin-cli onboarding'

# LLM Provider Configuration
OPENAI_API_KEY=sk-...
ANTHROPIC_API_KEY=sk-ant-...
DEEPSEEK_API_KEY=sk-...

# Optional Services (uncomment to use)
# Optional: queue (Redis)
# APP_REDIS_HOST=localhost
# APP_REDIS_PORT=6379

# Optional: file storage (MinIO or another S3 endpoint)
# APP_MINIO_ENDPOINT=localhost:9000
# APP_MINIO_ACCESS_KEY=minioadmin
# APP_MINIO_SECRET_KEY=minioadmin

# Optional: setup check. Only `paladin-cli setup-check` reads these two.
# They configure neither the queue nor the vector store.
# REDIS_URL=redis://localhost:6379
# QDRANT_URL=http://localhost:6333
```

The queue lines apply to a build with the Cargo feature `redis-queue`, and the file-storage lines to
a build with `s3-storage`. `paladin-cli` does not load `.env`, so export the two setup-check
variables before you run `setup-check` (see [Environment](cli-setup-check.md#environment)). The
vector store is configured in the `sanctum` section or with the `APP_SANCTUM_*` variables, which an
application reads through its own `Settings` (see
[Sanctum](../getting-started/configuration.md#sanctum-long-term-vector-memory)).

### Step 6: Sample Configuration Generation

```text
Create sample configuration files? [Y/n]
⠏ Sample files created
  • examples/basic_paladin.yaml
  • examples/formation.yaml
  • examples/phalanx.yaml
  • examples/paladin_with_rag.yaml
```

The default is yes. **Existing files with these names are replaced without a question.** The two
agent files use the first provider you chose:

- `basic_paladin.yaml`: a single agent
- `formation.yaml`: sequential execution (Formation)
- `phalanx.yaml`: parallel execution (Phalanx)
- `paladin_with_rag.yaml`: an agent with a SQLite Garrison (conversation memory). Despite its name,
  it does no retrieval over documents.

### Step 7: Completion Summary

```text
┌════════════════════════┐
│ Setup Complete! 🎉 │
└════════════════════════┘

✓ Your Paladin environment is ready!

Completed:
  ✓ Configured 1 LLM provider(s)
  ✓ Created/updated .env file
  ✓ Generated sample configurations

┌───────────────────────────────────────────────────────────────┐
│ Next Steps:                                                   │
│ 1. Run 'paladin-cli setup-check' to verify your configuration │
│ 2. Try the examples in the examples/ directory                │
│ 3. Run 'paladin-cli features' to explore available commands   │
│ 4. Read the docs at https://github.com/DF3NDR/paladin         │
└───────────────────────────────────────────────────────────────┘
```

The line `Created/updated .env file` is printed after Skip too, although the file was not touched.

## Limits

- The wizard needs a terminal. Without one it prints the welcome text and stops at the first prompt
  with `Error: User input error: IO error: not a terminal` (exit status 2).
- It always asks for each key. It takes no arguments and reads no dedicated environment variable of
  its own.
- Nothing is saved between runs. `.env` is written in step 5 and the sample files in step 6. If the
  wizard is interrupted before step 5, it has written nothing.

For scripts, write `.env` yourself or export the variables, then run
[`paladin-cli setup-check`](cli-setup-check.md). `setup-check` does not load `.env`; see
[Environment](cli-setup-check.md#environment).

## Troubleshooting

### API Key Validation Fails

**Problem:** step 4 shows `✗` and a line that starts with `Validation failed:`.

- `API request failed: error sending request for url (...)`: the provider was not reached.
- `OpenAI API validation failed (401 Unauthorized): ...`, the same for DeepSeek, or
  `Anthropic API validation failed for model '...' (401 Unauthorized): ...`: the provider answered
  with an error. The status and the reply, with the key removed, say which.

The failed key is still written to `.env`, unless you chose Skip. To correct it, edit the line in
`.env`.

**Solutions:**
1. **Verify the key is active:**
   - Log into the provider dashboard
   - Check that the API key has not been revoked
   - Verify that the account has credits or billing set up

2. **Check network connectivity:**
   ```bash
   # Test OpenAI connectivity (export OPENAI_API_KEY first)
   curl https://api.openai.com/v1/models \
     -H "Authorization: Bearer $OPENAI_API_KEY"
   ```

### .env File Not Created

**Problem:** no `.env` file after completion

**Solutions:**
1. **Check where you ran the wizard.** The file is written to the current directory.

2. **Check file permissions:**
   ```bash
   # Ensure write permissions in the current directory
   ls -ld .
   ```

3. **Create it by hand.** In a checkout of the repository, which has the template `.env.example`:
   ```bash
   cp .env.example .env
   # Edit with your keys
   vim .env
   ```
   After an install from crates.io there is no template. Create a file named `.env` with the line
   `OPENAI_API_KEY=` followed by your key (or the variable of your provider).

### Sample Configs Not Generated

**Problem:** the sample files are missing from `examples/`

**Solutions:**
1. **Check the directory exists:**
   ```bash
   mkdir -p examples
   ```

2. **Verify write permissions:**
   ```bash
   chmod 755 examples
   ```

3. **Generate them by hand.** If a file of the same name exists, each command asks before it replaces
   it, and stops when there is no terminal to ask in:
   ```bash
   paladin-cli agent new -n basic -o examples/basic_paladin.yaml
   paladin-cli battalion new -n formation -t formation -o examples/formation.yaml
   ```

## Related Commands

- **[`paladin-cli setup-check`](cli-setup-check.md)** - Validate configuration after onboarding
- **[`paladin-cli features`](cli-usage.md)** - Discover available capabilities
- **[`paladin-cli agent`](cli-usage.md)** - Run your first agent

## See Also

- [CLI Usage Guide](cli-usage.md)
- [Quick Start Guide](../getting-started/quickstart.md)
- [Installation Guide](../getting-started/installation.md)
- [Provider Configuration](../contributing/contributing-providers.md)
