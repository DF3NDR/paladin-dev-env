# Paladin Onboarding Wizard

Interactive setup wizard to configure your Paladin environment quickly and correctly.

## Overview

The `paladin-cli onboarding` command provides a step-by-step wizard that:
- Guides you through provider selection (OpenAI, Anthropic, DeepSeek)
- Collects API keys without showing them, and checks each one with one request to its provider
- Creates/updates your `.env` file with proper configuration
- Generates sample configuration files for quick start
- Provides next steps and helpful resources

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

# Follow the interactive prompts
# 1. Welcome
# 2. Provider selection
# 3. API key input (nothing is shown while you type)
# 4. Key check
# 5. .env file
# 6. Sample files
# 7. Summary
```

The `onboarding` subcommand takes no flags beyond the two global ones:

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

The wizard takes no arguments of its own, reads no environment variable of its own and needs a
terminal. It runs seven steps, and each one opens with a `━━ name ━━` line and a boxed
title. The screens below are the text the wizard prints, without its colours. On a real terminal the
right edge of a boxed title does not line up with its top and bottom.

### Step 1: Welcome Screen

```text
━━ Welcome ━━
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

Press Enter or `y` to go on. With `n` the wizard prints
`⚠ Onboarding cancelled. Run 'paladin-cli onboarding' anytime to restart.` and
`Error: Operation cancelled by user`, and exits with code 2.

### Step 2: Provider Selection

```text
━━ Provider Selection ━━
┌══════════════════════════┐
│ LLM Provider Selection │
└══════════════════════════┘

Select one or more LLM providers to configure:

Select providers (use Space to select, Enter to confirm):
> [x] OpenAI
  [ ] Anthropic
  [ ] DeepSeek
```

You can select several providers. OpenAI is selected when the question opens. After Enter the wizard
prints the selection, for example `✓ Selected providers: OpenAI, Anthropic`.

Select at least one. With nothing selected the wizard prints
`✗ At least one provider must be selected.` and does not ask again: it stops at the next step with
`Error: Configuration validation failed: No providers selected`. Run it again.

**Supported Providers:**

| Provider | Variable in `.env` | Model in the sample Paladins | How the key is checked |
|----------|--------------------|------------------------------|------------------------|
| **OpenAI** | `OPENAI_API_KEY` | `gpt-4o-mini` | Requests the model list |
| **Anthropic** | `ANTHROPIC_API_KEY` | `claude-haiku-5-5` | Sends a one-token message |
| **DeepSeek** | `DEEPSEEK_API_KEY` | `deepseek-chat` | Requests the model list |

### Step 3: API Key Input

The wizard asks for one key for each selected provider:

```text
━━ API Key Input ━━
┌═════════════════════════┐
│ API Key Configuration │
└═════════════════════════┘

Enter your OpenAI API key:
OPENAI_API_KEY:
```

Nothing is shown while you type or paste. After Enter the line reads `OPENAI_API_KEY: [hidden]`, and
after the last key the wizard prints how many it has, for example `✓ Configured 1 API key(s)`.

An empty answer is not accepted: the same question is asked again. To leave out a provider you
selected, press Ctrl+C and start the wizard again. Nothing has been written at this point.

### Step 4: API Key Validation

The wizard sends one request to each provider you entered a key for. When the OpenAI key is accepted:

```text
━━ API Validation ━━
┌══════════════════┐
│ API Validation │
└══════════════════┘

Testing API connectivity...

⠏ OpenAI ✓

✓ All API keys validated successfully!
```

When the request fails, here because the provider could not be reached:

```text
Testing API connectivity...

⠏ OpenAI ✗
✗ Validation failed: Paladin execution error: API request failed: error sending request for url (https://api.openai.com/v1/models)

⚠ You can continue setup, but verify your API key later.


⚠ 1 of 1 API key validations failed; setup continues
```

When the provider answers with an error, the line after the `✗` names the HTTP status and holds an
excerpt of the reply with the key redacted. The wizard goes on to the next step either way.

**What the check does:**

- OpenAI: a `GET` of `https://api.openai.com/v1/models`.
- DeepSeek: a `GET` of `https://api.deepseek.com/v1/models`.
- Anthropic: a `POST` to `https://api.anthropic.com/v1/messages` that asks the model
  `claude-haiku-5-5` for at most one token.

A key passes when the reply has a success status. The wizard reads nothing else from a successful
reply, so it does not check which models your account can use. A request waits at most 10 seconds and
follows no redirect.

### Step 5: Environment File Creation

The wizard creates or updates your `.env` file in the working directory. When the file exists, it
asks what to do with it. Merge is listed first and is selected, so pressing Enter merges:

```text
⚠ Found existing file: .env

How should we proceed?:
> Merge (keep every existing line, update the keys you entered)
  Overwrite (replace existing file)
  Skip (keep existing file)
```

Merge then prints `✓ Merged with existing .env file`, Overwrite prints `✓ Created .env file`, and Skip
prints `ℹ Keeping existing .env file` and writes nothing. When there is no `.env` the wizard does not
ask: it prints `Creating new .env file...` and `✓ Created .env file`.

**Merge Strategy:**

1. Every existing line stays where it is, comments, blank lines and unknown keys included.
2. Only the value of a key you entered changes, where it stands, at every place it is assigned. An
   assignment is found however `paladin-cli` accepts it: indented, after `export`, with spaces or
   tabs around the `=`, or with a quoted value that continues over several lines.
3. Keys the file lacks are added at the end.
4. The commented optional lines the file does not mention are added at the end.
5. No backup copy is made, and the file is readable by its owner only on unix.

If the existing `.env` cannot be read as text, the wizard stops with an error and writes nothing.

After Merge or Overwrite the wizard reads the file back the way `paladin-cli` loads it at start. It
warns when the file will not load as written:

- a line cannot be parsed, such as one with an unquoted value that holds a space, which some other
  tools accept. That line and the lines after it are not loaded, and Merge adds a missing key at
  the end;
- the file is [refused](cli-setup-check.md#only-run-paladin-cli-in-directories-you-trust) as a
  whole, because a line names a loader variable or uses `$` to expand a variable, such as one that
  holds `${HOME}`;
- a key you entered is not read back as you entered it.

```text
✓ Merged with existing .env file
⚠ The .env file will not load as written. Line 1 could not be read; that line and the lines after it were not loaded. Fix it, then run 'paladin-cli setup-check'.
```

The warning holds a line number or a variable name, never a value. Merge does not change the line
that it names, so correct the file yourself.

**A new `.env` file** (also what Overwrite writes) holds one line for each key you entered:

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

A key that holds a space, `#`, a quote, a backslash or `$` is written in quotes, so that it loads as
you entered it: in single quotes, or, when the key holds a `'` or ends in a backslash, in double
quotes with `\`, `"` and `$` behind a backslash. Other keys are written without quotes. Merge writes
the values it changes the same way.

The queue lines apply to a build with the Cargo feature `redis-queue`, and the file-storage lines to
a build with `s3-storage`. `paladin-cli` loads `.env` from the working directory when it starts, so
`setup-check` sees the two setup-check variables once you uncomment them (see
[Environment](cli-setup-check.md#environment), and
[only run `paladin-cli` in directories you trust](cli-setup-check.md#only-run-paladin-cli-in-directories-you-trust)).
The vector store is configured in the `sanctum` section or with the `APP_SANCTUM_*` variables, which
an application reads through its own `Settings` (see
[Sanctum](../getting-started/configuration.md#sanctum-long-term-vector-memory)).

### Step 6: Sample Configuration Generation

```text
━━ Sample Configurations ━━
┌═════════════════════════┐
│ Sample Configurations │
└═════════════════════════┘

Create sample configuration files? [Y/n]
```

The two Battalion samples use OpenAI. When you did not select it, the wizard says so before it asks:

```text
⚠ You did not select OpenAI. The two Battalion samples, formation.yaml and phalanx.yaml, use OpenAI whatever you selected and need OPENAI_API_KEY to run.
```

Press Enter or `y`, and the wizard writes four files into `examples/` under the working directory,
creating the directory if needed:

```text
⠏ Sample files created
  • examples/basic_paladin.yaml
  • examples/formation.yaml
  • examples/phalanx.yaml
  • examples/paladin_with_rag.yaml
```

A file of the same name that is already there is overwritten without a question. With `n` the wizard
prints `ℹ Skipped sample generation` and writes none.

| File | What it holds | Provider it names |
|------|---------------|-------------------|
| `basic_paladin.yaml` | One Paladin, `Assistant` | The first one you selected |
| `formation.yaml` | A Formation of two Paladins, run in sequence | OpenAI, whatever you selected |
| `phalanx.yaml` | A Phalanx of three Paladins, run in parallel | OpenAI, whatever you selected |
| `paladin_with_rag.yaml` | A Paladin with a SQLite Garrison (`./garrison.db`, 100 entries) | The first one you selected |

"First" follows the order of the list: OpenAI, Anthropic, DeepSeek. The two Battalion samples need
`OPENAI_API_KEY`: [`battalion run` uses OpenAI only](cli-usage.md#the-provider-battalion-run-supports).

If the first provider you selected is Anthropic, the two Paladin samples name `claude-haiku-5-5` and
set `temperature: 1.0`. The model takes no other temperature, and `agent run` refuses a file that
has another value. A file with no `temperature` line runs, and the request then carries none.
`paladin-cli agent new -p anthropic` writes the same two values.

### Step 7: Completion Summary

When every key you entered was validated, the wizard ends like this (here with two providers, a
merged `.env` and the sample files):

```text
━━ Summary ━━
┌════════════════════════┐
│ Setup Complete! 🎉 │
└════════════════════════┘

✓ Your Paladin environment is ready!

Completed:
  ✓ Configured 2 LLM provider(s)
  ✓ Merged into existing .env file
  ✓ Generated sample configurations

┌───────────────────────────────────────────────────────────────┐
│ Next Steps:                                                   │
│ 1. Run 'paladin-cli setup-check' to verify your configuration │
│ 2. Try the examples in the examples/ directory                │
│ 3. Run 'paladin-cli features' to explore available commands   │
│ 4. Read the docs at https://github.com/DF3NDR/paladin         │
└───────────────────────────────────────────────────────────────┘
```

The screen says the environment is ready only when every key that was checked validated, at least
one was checked, and `paladin-cli` will use the keys you entered: the `.env` the wizard wrote loads
and gives them, or, after Skip, your environment or the kept `.env` already does. A file that will
not load gives the headline `Setup finished with warnings` and repeats the warning of step 5.

The number of configured providers counts the validated keys. If a key failed validation, the
headline is `Setup finished with warnings`, the ready line is left out, and a warning names each
provider whose key failed. A failed key is still written to `.env` by Merge and by Overwrite, so
correct it and run `paladin-cli setup-check`.

After Skip, the list reads `Kept existing .env file unchanged`: the keys you entered were not
written, even the ones that were validated. When a variable in your environment or the kept `.env`
already gives each of them, the screen can still say ready. Otherwise the headline is
`Setup finished with warnings`, no provider is counted as configured, and the warning names the
providers:

```text
⚠ The keys you entered were not written to .env. paladin-cli has no key, or one that was not checked, for OpenAI. Add the key to .env, then run 'paladin-cli setup-check'.
```

A variable that is set wins over `.env`, so one that holds another value gives this warning too.

## Troubleshooting

### API Key Validation Fails

**Problem:** A `✗ Validation failed:` line under a provider.

**Solutions:**
1. **Read the rest of the line.** `API request failed: error sending request for url (...)` means that
   no reply came back: check the network, proxy and firewall. An HTTP status such as
   `401 Unauthorized` means that the provider answered and refused the request.

2. **Verify the key is active:**
   - Log into the provider dashboard
   - Check that the key was copied completely and has not been revoked
   - Verify that the account has credits or billing set up

3. **Test the connection yourself.** Your shell does not read `.env`, so export the variable first:
   ```bash
   # Test OpenAI connectivity
   curl https://api.openai.com/v1/models \
     -H "Authorization: Bearer $OPENAI_API_KEY"
   ```

### .env File Not Created

**Problem:** No `.env` file, or an unchanged one, after the wizard ends.

**Solutions:**
1. **Check how far the wizard got.** It writes `.env` in step 5, so a run that you cancelled or that
   stopped earlier wrote nothing. Skip in step 5 keeps the file as it is.

2. **Run the wizard directly in a terminal.** When its output is piped or redirected, as with
   `2>&1 | tee onboarding.log`, it stops at the first question with
   `Error: User input error: IO error: not a terminal`.

3. **Check file permissions:**
   ```bash
   # Ensure write permissions in current directory
   ls -la .
   ```

4. **Create manually** from a checkout of the repository:
   ```bash
   # Copy from the example file
   cp .env.example .env
   chmod 600 .env
   # Edit with your keys
   vim .env
   ```
   The example also sets server, Redis and MinIO variables, which `paladin-cli` then loads too, so
   delete the lines you do not use.

### Sample Configs Not Generated

**Problem:** `✗ Error generating samples:`, or no files in `examples/` because you answered `n`.

**Solutions:**
1. **Check directory exists:**
   ```bash
   mkdir -p examples
   ```

2. **Verify write permissions:**
   ```bash
   chmod u+w examples
   ```

3. **Generate manually:**
   ```bash
   # Use agent command to create templates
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
- [Contributing New LLM Providers](../contributing/contributing-providers.md)
