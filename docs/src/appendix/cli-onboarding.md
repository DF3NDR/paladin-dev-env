# Paladin Onboarding Wizard

Interactive setup wizard to configure your Paladin environment quickly and correctly.

## Overview

The `paladin-cli onboarding` command provides a step-by-step wizard that:
- Guides you through provider selection (OpenAI, Anthropic, DeepSeek)
- Securely collects and validates API keys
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
# ✓ Provider selection
# ✓ API key input (masked)
# ✓ Real-time validation
# ✓ Configuration file creation
# ✓ Sample generation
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
terminal.

### Step 1: Welcome Screen

```
╔══════════════════════════════════════════════════════════╗
║                                                          ║
║   Welcome to Paladin! 🛡️                                 ║
║                                                          ║
║   This wizard will help you set up your environment.    ║
║                                                          ║
╚══════════════════════════════════════════════════════════╝

What Paladin can do:
  • Run autonomous AI agents (Paladins)
  • Orchestrate multi-agent battalions
  • Execute complex workflows with memory
  • Integrate external tools via Arsenal
```

### Step 2: Provider Selection

Choose your LLM provider(s):

```
? Select your primary LLM provider:
  ❯ OpenAI (GPT-4, GPT-3.5)
    Anthropic (Claude 3)
    DeepSeek (DeepSeek V2)
```

**Supported Providers:**

| Provider | Models | Best For | API Key Format |
|----------|--------|----------|----------------|
| **OpenAI** | GPT-4, GPT-3.5-turbo | General purpose, function calling | `sk-...` |
| **Anthropic** | Claude 3 Opus/Sonnet/Haiku | Long context, analysis | `sk-ant-...` |
| **DeepSeek** | DeepSeek V2 | Cost-effective, code generation | `sk-...` |

### Step 3: API Key Input

Secure API key collection with masking:

```
? Enter your OpenAI API key:
  [****************************************]

✓ Validating API key...
✓ Connection successful!
  Available models: gpt-4o-mini, gpt-5.4-mini
```

**Security Features:**
- ✅ Input is masked (not visible in terminal history)
- ✅ Keys are validated before saving
- ✅ Real API calls test connectivity
- ✅ Clear error messages if validation fails

### Step 4: API Key Validation

Real-time validation ensures your keys work:

```
Validating OpenAI API key...
  ✓ Authentication successful
  ✓ Models accessible: gpt-4o-mini, gpt-5.4-mini
  ✓ Response time: 342ms

Configuration Status:
  ✓ OPENAI_API_KEY: Valid
  ⚠ ANTHROPIC_API_KEY: Not configured (optional)
  ⚠ DEEPSEEK_API_KEY: Not configured (optional)
```

**Validation Process:**
1. Calls provider's authentication endpoint
2. Lists available models
3. Measures response time
4. Reports any errors with suggestions

### Step 5: Environment File Creation

The wizard creates or updates your `.env` file in the working directory. When the file exists, it
asks what to do with it. Merge is listed first and is selected, so pressing Enter merges:

```text
⚠ Found existing file: .env

? How should we proceed?
  ❯ Merge (keep every existing line, update the keys you entered)
    Overwrite (replace existing file)
    Skip (keep existing file)
```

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
- a key you entered is not read back as you entered it, for example because it holds a space or a
  `#`.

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

The queue lines apply to a build with the Cargo feature `redis-queue`, and the file-storage lines to
a build with `s3-storage`. `paladin-cli` loads `.env` from the working directory when it starts, so
`setup-check` sees the two setup-check variables once you uncomment them (see
[Environment](cli-setup-check.md#environment), and
[only run `paladin-cli` in directories you trust](cli-setup-check.md#only-run-paladin-cli-in-directories-you-trust)).
The vector store is configured in the `sanctum` section or with the `APP_SANCTUM_*` variables, which
an application reads through its own `Settings` (see
[Sanctum](../getting-started/configuration.md#sanctum-long-term-vector-memory)).

### Step 6: Sample Configuration Generation

The wizard generates ready-to-use example files:

```
Generating sample configurations...
  ✓ examples/basic_paladin.yaml
  ✓ examples/formation.yaml
  ✓ examples/phalanx.yaml
  ✓ examples/paladin_with_rag.yaml

These examples demonstrate:
  • Basic single-agent configuration
  • Sequential execution (Formation)
  • Parallel execution (Phalanx)
  • RAG-enabled agent with memory
```

### Step 7: Completion Summary

When every key you entered was validated, the wizard ends like this (here with two providers, a
merged `.env` and the sample files):

```text
Setup Complete! 🎉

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
one was checked, and the `.env` the wizard wrote loads and gives the keys you entered. A file that
will not load gives the headline `Setup finished with warnings` and repeats the warning of step 5.

The number of configured providers counts the validated keys. If a key failed validation, the
headline is `Setup finished with warnings`, the ready line is left out, and a warning names each
provider whose key failed. A failed key is still written to `.env` by Merge and by Overwrite, so
correct it and run `paladin-cli setup-check`. If no key was validated, the headline is the same and
the warning reads `No API key was validated`. After Skip, the list reads
`Kept existing .env file unchanged`: the keys you entered were not written, even the ones that were
validated.

## Troubleshooting

### API Key Validation Fails

**Problem:** "Authentication failed" error

**Solutions:**
1. **Check key format:**
   - OpenAI: Must start with `sk-` (51+ characters)
   - Anthropic: Must start with `sk-ant-` (40+ characters)
   - DeepSeek: Must start with `sk-` (40+ characters)

2. **Verify key is active:**
   - Log into provider dashboard
   - Check API key hasn't been revoked
   - Verify account has credits/billing set up

3. **Network connectivity:**
   ```bash
   # Test OpenAI connectivity
   curl https://api.openai.com/v1/models \
     -H "Authorization: Bearer $OPENAI_API_KEY"
   ```

### .env File Not Created

**Problem:** No `.env` file after completion

**Solutions:**
1. **Check file permissions:**
   ```bash
   # Ensure write permissions in current directory
   ls -la .
   ```

2. **Run with explicit output:**
   ```bash
   # Check for error messages
   paladin-cli onboarding 2>&1 | tee onboarding.log
   ```

3. **Create manually** from a checkout of the repository:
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

**Problem:** Examples directory is empty

**Solutions:**
1. **Check directory exists:**
   ```bash
   mkdir -p examples
   ```

2. **Verify write permissions:**
   ```bash
   chmod 755 examples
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
- [Provider Configuration](../contributing/contributing-providers.md)
