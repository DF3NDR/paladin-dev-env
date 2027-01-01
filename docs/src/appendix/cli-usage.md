# Paladin CLI Usage Guide

Complete guide to using the Paladin command-line interface for running AI agents and multi-agent battalions.

## Table of Contents

- [Quick Start](#quick-start)
- [Installation](#installation)
  - [Quiet and verbose output](#quiet-and-verbose-output)
- [Environment Setup](#environment-setup)
- [Getting Started](#getting-started)
  - [paladin-cli onboarding](#paladin-cli-onboarding)
  - [paladin-cli setup-check](#paladin-cli-setup-check)
  - [paladin-cli features](#paladin-cli-features)
- [Commands Reference](#commands-reference)
  - [paladin-cli agent](#paladin-cli-agent)
  - [paladin-cli battalion](#paladin-cli-battalion)
  - [paladin-cli muster](#paladin-cli-muster)
  - [paladin-cli council](#paladin-cli-council)
  - [paladin-cli maneuver](#paladin-cli-maneuver)
  - [paladin-cli arsenal](#paladin-cli-arsenal)
- [Configuration Files](#configuration-files)
- [Examples](#examples)
- [Troubleshooting](#troubleshooting)

> 📖 **For comprehensive configuration documentation**, see the [CLI Configuration Guide](cli-configuration.md) - covers garrison (memory) and arsenal (tools) configuration with complete examples.

## Quick Start

```bash
# 1. Run the interactive onboarding wizard
paladin-cli onboarding

# 2. Verify your setup
paladin-cli setup-check

# 3. Discover available features
paladin-cli features

# 4. Generate a battalion configuration from a task description (no model is called)
paladin-cli muster --task "Analyze market trends and generate a report"

# 5. Start a quick group discussion
paladin-cli council --topic "Best practices for AI agent design"
```

## Quick Start (Manual Setup)

```bash
# 1. Set your API key
export OPENAI_API_KEY="sk-..."

# 2. Generate a Paladin template
paladin-cli agent new -n my-agent -o my-agent.yaml

# 3. Edit the template (customize system_prompt, etc.)
vim my-agent.yaml

# 4. Run your Paladin
paladin-cli agent run -c my-agent.yaml -i "Hello, Paladin!"
```

## Installation

The `paladin-cli` binary carries `required-features = ["cli"]` and is not produced by a default
`cargo build`; the `cli` feature must be passed explicitly.

```bash
# Build from source
cargo build --release --features cli --bin paladin-cli

# Binary will be at: target/release/paladin-cli

# Add to PATH (optional)
sudo ln -s $(pwd)/target/release/paladin-cli /usr/local/bin/paladin-cli
```

### Command Overview

The top-level `--help` output lists every subcommand and the two global flags:

```text
$ paladin-cli --help
Paladin Multi-Agent Orchestration CLI

Usage: paladin-cli [OPTIONS] <COMMAND>

Commands:
  agent        Paladin agent operations (create, run)
  battalion    Battalion multi-agent operations (create, run)
  arsenal      Arsenal tool management (list, test)
  maneuver     Maneuver flow DSL operations (visualize, validate, execute)
  onboarding   Interactive onboarding wizard for initial setup
  setup-check  Check environment setup and configuration
  features     Discover available features and commands
  muster       Generate battalion configuration from task description
  eval         Evaluation harness operations (run scripted scenarios)
  graph        Graph document operations (export to Mermaid/DOT)
  run          Run/thread execution overlay operations (export to Mermaid)
  treasury     Treasurer spend ledger operations (view settled spend)
  council      Run a council discussion
  help         Print this message or the help of the given subcommand(s)

Options:
      --quiet    Enable quiet mode (minimal output)
      --verbose  Enable verbose mode (detailed output)
  -h, --help     Print help
  -V, --version  Print version
```

### Quiet and verbose output

`--quiet` and `--verbose` may stand before or after the subcommand. Five rules hold for every
command:

1. With `--quiet`, standard output carries the requested result and nothing else: no banner,
   ruler, progress line, timing, hint or "written to" message (the one path `muster` prints is its
   result, see below). With `--output` (`agent run`,
   `battalion run`, `maneuver visualize`) or `--out` (`graph export`, `run export`) the result goes
   to the file, and standard output stays empty.
2. Errors and warnings go to standard error, and exit codes do not change. So do an input prompt,
   an empty result and a tool server that could not be used.
3. The JSON, YAML, Mermaid and DOT text of a result, and every file a command writes, are the same
   with and without `--quiet`.
4. `--quiet` wins when both flags are given.
5. Without either flag a command prints its normal output.

`--verbose` adds detail to `agent run`, `battalion run`, `maneuver validate` and `setup-check`. The
other commands have none to add and accept the flag without effect.

What the result is, where that is not obvious:

| Command | With `--quiet`, standard output holds |
|---------|---------------------------------------|
| `agent run` | The answer |
| `battalion run` | The final or aggregated output; for a Phalanx, each output under a `Paladin N:` line |
| `maneuver validate` | The verdict |
| `maneuver visualize` | The diagram |
| `arsenal list` | The table's header and rows; a server that failed keeps its row, with the status `failed` |
| `arsenal test` | The tools, and for a STDIO server the first tool's schema |
| `setup-check` | The rows that fail or warn, their reasons on standard error; nothing when all pass |
| `agent new`, `battalion new` | Nothing |
| `council` | The round lines, every statement and the summary, also with `--save` |
| `features` | The feature table |
| `muster` | The configuration under review (nothing with `--no-review`), then, without `--output`, the path of the file it wrote, alone on its line |
| `onboarding` | The record of the files it created, merged or kept; its questions go to standard error |

For example, to capture an answer in a shell variable:

```bash
answer=$(paladin-cli agent run -c agent.yaml -i "What is Rust?" --quiet) || exit 1
printf '%s\n' "$answer"
```

**Exception: a Maneuver.** `battalion run` of type `maneuver` asks for its input on a terminal. It
cannot be piped or captured, with or without `--quiet`: when standard input or standard output is
not a terminal, the command stops with an error. On a terminal, `--quiet` prints the result alone,
and `--output <PATH>` saves it.

## Environment Setup

### Required: API Keys

Set the appropriate environment variable for your chosen LLM provider:

```bash
# OpenAI
export OPENAI_API_KEY="sk-..."

# DeepSeek
export DEEPSEEK_API_KEY="sk-..."

# Anthropic
export ANTHROPIC_API_KEY="sk-..."
```

Or put the same names in a `.env` file in the directory you run `paladin-cli` in. Every command loads
it at start. A variable already set in the environment wins, even with an empty value; parent
directories are not searched; and a malformed line is reported by number. A file is refused as a
whole, and nothing is loaded from it, when it names a variable starting with `LD_` or `DYLD_`, or
when a value holds a `$` that would expand a variable (in single quotes or written `\$`, a `$` is
text). The file can still set every other variable that you have not set, so
[only run `paladin-cli` in directories you trust](cli-setup-check.md#only-run-paladin-cli-in-directories-you-trust).

### Optional: MCP Servers

For external tool access (Arsenal), install MCP servers:

```bash
# Web search capability
pip install mcp-web-search

# Or use npx for Node-based servers
npx -y @modelcontextprotocol/server-filesystem /path/to/dir
```

---

## Getting Started

New to Paladin? Start here with these helpful commands.

### paladin-cli onboarding

Interactive wizard to set up your Paladin environment.

**Syntax:**
```bash
paladin-cli onboarding
```

**What it does:**
1. Welcomes you and explains Paladin capabilities
2. Guides you through provider selection (OpenAI, Anthropic, DeepSeek)
3. Validates your API keys with real connectivity tests
4. Creates/updates your `.env` file with secure configuration
5. Generates sample configuration files for quick start
6. Provides next steps and resources

**Examples:**
```bash
# Run the interactive onboarding wizard
paladin-cli onboarding

# The wizard will guide you through:
# ✓ Provider selection
# ✓ API key input (with secure masking)
# ✓ Connectivity validation
# ✓ Environment file creation
# ✓ Sample config generation
```

**Features:**
- ✅ Secure API key input with masking
- ✅ Real-time validation with actual API calls
- ✅ `.env` merging that keeps every existing line: only the values you enter change
- ✅ Resumable state (interruption-safe)
- ✅ Sample configuration generation

**See also:** [Onboarding Guide](cli-onboarding.md)

---

### paladin-cli setup-check

Validate your Paladin installation and environment configuration.

**Syntax:**
```bash
paladin-cli setup-check [OPTIONS]
```

**Options:**
- `--verbose` - Add detail under passing rows, and a skipped count to the summary
- `--quiet` - Print only the rows that fail or warn, with their reasons on standard error, and
  nothing when there are none; the exit code is the same

**What it checks:**
1. **System**: Paladin CLI version, Rust toolchain version
2. **Environment**: whether the `.env` file in the working directory was loaded; a malformed line is
   reported by number
3. **LLM Provider**: OpenAI, Anthropic and DeepSeek connectivity, when the key is set in the
   environment or in `.env`; the row says which of the two it came from
4. **Service**: the `REDIS_URL` scheme and Qdrant reachability, when the URL is set

**Examples:**
```bash
# Basic check with summary
paladin-cli setup-check

# More detail
paladin-cli setup-check --verbose
```

**Exit codes:**
- `0` - All checks passed
- `1` - Critical failures detected
- `2` - Warnings present (non-critical)

For what each row means and what the output looks like, see the guide below.

**See also:** [Setup Check Guide](cli-setup-check.md)

---

### paladin-cli features

Discover available Paladin features and capabilities.

**Syntax:**
```bash
paladin-cli features [OPTIONS]
```

**Options:**
- `--category <CATEGORY>` - Filter by category
  - Valid values: `agent`, `battalion`, `orchestration`, `memory`, `utilities`
- `--format <FORMAT>` - Output format (default: table)
  - Valid values: `table`, `json`

**Examples:**
```bash
# List all features
paladin-cli features

# Show only battalion patterns
paladin-cli features --category battalion

# Show orchestration patterns
paladin-cli features --category orchestration

# JSON output for scripting
paladin-cli features --format json
```

**Sample output:**
```
=== Paladin Features ===

Agent:
  • Basic Paladin         - Single autonomous AI agent
  • Autonomous Planning   - Self-directed task planning
  • Tool Integration      - External tool access via Arsenal

Battalion:
  • Formation            - Sequential agent execution
  • Phalanx              - Parallel agent execution
  • Campaign             - DAG-based workflow orchestration
  • Chain of Command     - Hierarchical delegation

Orchestration:
  • Conclave             - Expert panel discussions
  • Council              - Quick group discussions
  • Grove                - Dynamic routing patterns
  • Maneuver             - Flow-based orchestration

Memory:
  • In-Memory Garrison   - Fast, non-persistent memory
  • Persistent Garrison  - SQLite-backed memory
  • Sanctum (RAG)        - Vector-based retrieval

[24 features total]
```

**See also:** [Architecture Documentation](../architecture/overview.md)

---

## Commands Reference

### paladin-cli agent

Manage and run individual Paladin agents.

#### `paladin-cli agent new`

Generate a new Paladin configuration template.

**Syntax:**
```bash
paladin-cli agent new -n <name> -o <output> [-p <provider>]
```

**Options:**
- `-n, --name <NAME>` - Paladin name (required). It must not be empty or hold DEL or a C1
  control character
- `-o, --output <PATH>` - Output file path (required)
- `-p, --provider <PROVIDER>` - LLM provider (optional, default: openai)
  - Valid values: `openai`, `deepseek`, `anthropic`

**Examples:**
```bash
# Basic template with OpenAI
paladin-cli agent new -n MyAgent -o agent.yaml

# DeepSeek template
paladin-cli agent new -n DeepAgent -o deepseek-agent.yaml -p deepseek

# Anthropic template
paladin-cli agent new -n ClaudeAgent -o claude-agent.yaml -p anthropic
```

#### `paladin-cli agent run`

Execute a Paladin from a configuration file.

**Syntax:**
```bash
paladin-cli agent run -c <config> [-i <input>] [-o <output>] [-v]
```

**Options:**
- `-c, --config <PATH>` - Configuration file path (required)
- `-i, --input <TEXT>` - Input text (optional, prompts if omitted)
- `-o, --output <PATH>` - Save JSON output to file (optional)
- `-v, --verbose` - Show detailed execution logs (optional)

**Examples:**
```bash
# Run with command-line input
paladin-cli agent run -c agent.yaml -i "What is Rust?"

# Interactive mode (prompts for input)
paladin-cli agent run -c agent.yaml

# With verbose output
paladin-cli agent run -c agent.yaml -i "Query" --verbose

# Save results to file
paladin-cli agent run -c agent.yaml -i "Query" -o result.json
```

---

### paladin-cli battalion

Manage and run multi-agent battalions.

#### `paladin-cli battalion new`

Generate a new Battalion configuration template.

**Syntax:**
```bash
paladin-cli battalion new -n <name> -t <type> -o <output>
```

**Options:**
- `-n, --name <NAME>` - Battalion name (required)
- `-t, --type <TYPE>` - Battalion type (required)
  - `formation` - Sequential execution (pipeline)
  - `phalanx` - Parallel execution (concurrent)
  - `campaign` - DAG workflow (complex dependencies)
  - `chain-of-command` - Hierarchical delegation
  - `conclave` - Experts in parallel, synthesised by an aggregator
  - `maneuver` - Flow DSL orchestration
- `-o, --output <PATH>` - Output file path (required)

**Examples:**
```bash
# Formation (sequential)
paladin-cli battalion new -n MyFormation -t formation -o formation.yaml

# Phalanx (parallel)
paladin-cli battalion new -n MyPhalanx -t phalanx -o phalanx.yaml

# Campaign (DAG)
paladin-cli battalion new -n MyCampaign -t campaign -o campaign.yaml

# Chain of Command (hierarchical)
paladin-cli battalion new -n MyTeam -t chain-of-command -o team.yaml

# Conclave (experts and an aggregator)
paladin-cli battalion new -n MyPanel -t conclave -o conclave.yaml

# Maneuver (flow expression)
paladin-cli battalion new -n MyFlow -t maneuver -o maneuver.yaml
```

#### `paladin-cli battalion run`

Execute a Battalion from a configuration file.

**Syntax:**
```bash
paladin-cli battalion run -c <config> -t <type> [-o <output>] [-v]
```

**Options:**
- `-c, --config <PATH>` - Configuration file path (required)
- `-t, --type <TYPE>` - Battalion type; must match the type in the config file (required):
  `formation`, `phalanx`, `campaign`, `chain-of-command`, `conclave` or `maneuver`
- `-o, --output <PATH>` - Save JSON output to file (optional)
- `-v, --verbose` - Show detailed execution logs (optional)

**Examples:**
```bash
# Run formation
paladin-cli battalion run -c formation.yaml -t formation

# Run phalanx with verbose output
paladin-cli battalion run -c phalanx.yaml -t phalanx --verbose

# Run a conclave and save the result
paladin-cli battalion run -c conclave.yaml -t conclave -o results.json
```

##### What each type does

| Type | What `battalion run` does | Where the input comes from |
|------|---------------------------|----------------------------|
| `formation` | Runs the Paladins in order, each on the output of the one before | One line from standard input |
| `phalanx` | Runs the Paladins in parallel on the same input | One line from standard input |
| `campaign` | Loads and checks the file, then stops with an error | No input is read |
| `chain-of-command` | Loads and checks the file, then stops with an error | No input is read |
| `conclave` | Runs the experts in parallel, then the aggregator | One line from standard input |
| `maneuver` | Runs the Paladins in the order of the flow expression | A prompt on a terminal; without a terminal the command stops |

To run a Campaign or a Chain of Command, use `CampaignExecutionService` or
`ChainOfCommandExecutionService` of the `paladin-battalion` crate from Rust, as
[`campaign_workflow.rs`](https://github.com/DF3NDR/paladin-dev-env/blob/main/examples/campaign_workflow.rs)
and
[`chain_of_command_delegation.rs`](https://github.com/DF3NDR/paladin-dev-env/blob/main/examples/chain_of_command_delegation.rs)
do.

##### The provider `battalion run` supports

`battalion run` supports only `openai` for now. A Formation, Phalanx, Conclave or Maneuver with a
Paladin entry whose `provider.type` is `anthropic` or `deepseek`, written in the entry or in the
file a `file:` entry names, is refused: the command names the entry and the provider on standard
error and exits with code 1, before it asks for an API key and without sending a request. Before
this check, such an entry's requests went to OpenAI. To run a single Paladin on another provider,
use `agent run`.

##### Settings that `battalion run` does not apply

A battalion file may hold these, in a Paladin entry or in the file a `file:` entry names. The
command loads them, does not apply them and gives no warning:

- `inputs` (Phalanx): every Paladin gets the same line.
- `pass_output_to_next: false` (Formation): each output is still passed on.
- In a Paladin entry:
  - `timeout_seconds`: a Paladin attempt is bounded by `max_loops` times 60 seconds instead. A
    Formation and a Phalanx also bound each attempt at 600 seconds, and a Conclave bounds it by
    the top-level `timeout_seconds` of its file (300 if not set). The shipped examples,
    `battalion new` and `muster` write no `timeout_seconds` in a Paladin entry.
  - `garrison`, `arsenal`, `autonomous`, `vision_enabled`, `images` and `documents`: the Paladin
    gets no memory, tools, autonomous features or images.

`observability_level` (Conclave) is passed on, but `paladin-cli` prints none of the log it
controls.

`agent run` applies `provider`, `garrison`, `arsenal` and `autonomous` to a single Paladin. It does
not apply `timeout_seconds` either, and it takes images and documents from its `--image` and
`--document` flags, not from the file.

---

### paladin-cli muster

Generate a battalion configuration from the words of a task description.

**Syntax:**
```bash
paladin-cli muster [OPTIONS]
```

**Options:**
- `--task <DESCRIPTION>` - Task description (prompts if omitted)
- `-o, --output <PATH>` - Output file path (default: muster_<name>_<timestamp>.yaml)
- `--provider <PROVIDER>` - Accepted; changes nothing in this release
- `--model <MODEL>` - Accepted; changes nothing in this release
- `--no-review` - Skip interactive review (non-interactive mode)
- `--execute` - Saves the file, then exits with code 2; nothing is run

**What it does:**
1. Looks for words in your task description; it calls no LLM
2. Picks a battalion pattern: Formation, Phalanx or Conclave
3. Writes fixed agent roles and system prompts for that pattern
4. Creates the YAML configuration
5. Shows it for review
6. Saves configuration to file

**Examples:**
```bash
# Interactive mode (wizard)
paladin-cli muster

# With task description
paladin-cli muster --task "Analyze market trends and generate investment report"

# Custom output path
paladin-cli muster --task "Code review workflow" -o code-review.yaml

# Non-interactive mode (for scripting)
paladin-cli muster --task "Data pipeline" --no-review -o pipeline.yaml
```

**How the pattern is picked** (the first row that matches wins):

| The task text holds | Pattern |
|---------------------|---------|
| `then`, `after`, `followed by`, or both `analyze` and `summarize` | Formation |
| `multiple`, `different perspectives`, `various`, `compare` | Phalanx |
| `discuss`, `debate`, `consensus`, `decide` | Conclave |
| none of these | Formation |

Campaign and Chain of Command are never recommended.

**See also:** [Muster Guide](cli-muster.md)

---

### paladin-cli council

Start a quick multi-agent discussion on a topic.

**Syntax:**
```bash
paladin-cli council [OPTIONS]
```

**Options:**
- `--topic <TOPIC>` - Discussion topic (prompts if omitted)
- `--participants <COUNT>` - Number of participants (default: 3, min: 2, max: 10)
- `--roles <ROLES>` - Custom roles (comma-separated, overrides default assignment)
- `--max-rounds <COUNT>` - Maximum discussion rounds (default: 5)
- `--save <PATH>` - Save transcript to file (markdown format)
- `--model <MODEL>` - LLM model to use (optional)
- `--temperature <TEMP>` - LLM temperature (optional)

**Default Role Assignment:**
- 2 participants: Advocate, Critic
- 3 participants: + Moderator
- 4 participants: + Synthesizer
- 5 participants: + Subject Matter Expert
- 6+ participants: + Expert 2, Expert 3, etc.

**Examples:**
```bash
# Interactive mode (wizard)
paladin-cli council

# With topic
paladin-cli council --topic "Best practices for microservices architecture"

# Custom participant count
paladin-cli council --topic "AI ethics" --participants 5

# Custom roles
paladin-cli council --topic "Product roadmap" --roles "PM,Engineer,Designer,Customer"

# Save transcript
paladin-cli council --topic "Security review" --save security-discussion.md

# Full configuration
paladin-cli council \
  --topic "System design review" \
  --participants 4 \
  --max-rounds 3 \
  --model gpt-4o-mini \
  --temperature 0.8 \
  --save design-review.md
```

**Sample Output:**
```
=== Council Discussion: Best Practices for Microservices ===

Participants: 3
Roles: Advocate, Critic, Moderator

──────────────────────────────────────────
Round 1
──────────────────────────────────────────

[Advocate] (Proponent):
Microservices offer excellent scalability and independent deployment...

[Critic] (Skeptic):
However, the operational complexity increases significantly...

[Moderator] (Facilitator):
Both perspectives raise valid points. Let's explore the trade-offs...

──────────────────────────────────────────
Round 2
──────────────────────────────────────────

[... discussion continues ...]

=== Summary ===

Rounds: 5
Total Contributions: 15

Key Points:
• Scalability benefits clear for large teams
• Operational overhead requires investment
• Event-driven patterns recommended

Consensus:
Start with monolith, extract services as needed

Conclusion:
The council recommends a pragmatic approach: begin with a well-structured
monolith and extract microservices only when clear boundaries emerge.
```

**Transcript Format** (when using --save):
```markdown
# Council Discussion: [Topic]

**Started:** 2026-02-09 10:30:00  
**Ended:** 2026-02-09 10:45:00  
**Participants:** 3

## Participants

- **Alice** - Advocate (Proponent)
- **Bob** - Critic (Skeptic)
- **Carol** - Moderator (Facilitator)

## Discussion

### Round 1

**Alice** (Advocate): [message]
**Bob** (Critic): [message]
**Carol** (Moderator): [message]

### Round 2

[... continues ...]

## Summary

[Summary content]
```

**See also:** [Council Guide](cli-council.md), [Conclave Documentation](council.md)

---

### paladin-cli maneuver

Visualize and validate Flow DSL orchestration patterns.

#### `paladin-cli maneuver visualize`

Generate visual representation of a Maneuver flow expression.

**Syntax:**
```bash
paladin-cli maneuver visualize -c <config> [-f <format>] [-o <output>]
```

**Options:**
- `-c, --config <PATH>` - Path to Maneuver YAML configuration (required)
- `-f, --format <FORMAT>` - Output format (optional, default: ascii)
  - `ascii` - ASCII tree visualization for terminal
  - `mermaid` - Mermaid.js flowchart for documentation
- `-o, --output <PATH>` - Save output to file instead of stdout (optional)

**Examples:**
```bash
# ASCII tree visualization (terminal-friendly)
paladin-cli maneuver visualize -c workflow.yaml

# Output example:
# └─> intake
#     ├─> [PARALLEL]
#     │   ├─> technical
#     │   ├─> business
#     │   └─> security
#     └─> synthesis

# Mermaid flowchart (for documentation)
paladin-cli maneuver visualize -c workflow.yaml --format mermaid

# Save to file
paladin-cli maneuver visualize -c workflow.yaml -f ascii -o flow.txt
```

#### `paladin-cli maneuver validate`

Validate a Maneuver configuration for syntax and structure errors.

**Syntax:**
```bash
paladin-cli maneuver validate -c <config> [-v]
```

**Options:**
- `-c, --config <PATH>` - Path to Maneuver YAML configuration (required)
- `-v, --verbose` - Show detailed validation output (optional)

**Validation Checks:**
- Flow expression syntax correctness
- All agents referenced in flow exist in configuration
- Agent configuration structure validity
- Provider settings correctness

**Examples:**
```bash
# Basic validation
paladin-cli maneuver validate -c workflow.yaml

# Verbose validation with detailed output
paladin-cli maneuver validate -c workflow.yaml --verbose
```

**Output (Success):**
```
✅ Flow syntax valid: intake -> (technical, business, security) -> synthesis
✅ All agents referenced in flow are configured
✅ Configuration structure valid
✅ 5 agents configured: intake, technical, business, security, synthesis
```

**Output (Error):**
```
❌ Flow syntax error at position 23: unexpected character '|'
   Expected: '->' or ',' for flow operators

❌ Agent 'reviewer' referenced in flow but not found in configuration
   Flow agents: [intake, technical, business, reviewer]
   Configured: [intake, technical, business]
```

---

### paladin-cli arsenal

Manage and test external tools (MCP servers).

#### `paladin-cli arsenal list`

List all configured MCP servers and their tools.

**Syntax:**
```bash
paladin-cli arsenal list
```

**Example:**
```bash
paladin-cli arsenal list

# The table it ends with (rulers and padding shortened):
# Tool Name  | Description      | Server     | Type  | Status
# web_search | Search the web   | web_search | stdio | connected
# read_file  | Read a file      | filesystem | stdio | connected
```

#### `paladin-cli arsenal test`

Test connection to an MCP server.

**Syntax:**
```bash
paladin-cli arsenal test --mcp-stdio <command>
paladin-cli arsenal test --mcp-streamable-http <url> [--mcp-auth-token-env <ENV_VAR_NAME>]
```

**Options:**
- `--mcp-stdio <COMMAND>` - Test STDIO MCP server (mutually exclusive with `--mcp-streamable-http`)
- `--mcp-streamable-http <URL>` - Test a Streamable-HTTP MCP server (mutually exclusive with
  `--mcp-stdio`; renamed from the retired `--mcp-sse` flag, which pointed at a mislabeled
  plain-HTTP-POST adapter that was never real SSE or Streamable-HTTP)
- `--mcp-auth-token-env <ENV_VAR_NAME>` - NAMES the environment variable holding the bearer
  token for `--mcp-streamable-http` (optional; requires `--mcp-streamable-http`). The token
  itself is never accepted as a CLI argument and never logged.

**Examples:**
```bash
# Test STDIO server
paladin-cli arsenal test --mcp-stdio "uvx mcp-web-search"

# Test an unauthenticated Streamable-HTTP server
paladin-cli arsenal test --mcp-streamable-http "http://localhost:3000/mcp"

# Test an authenticated Streamable-HTTP server (token sourced from the named env var)
export ETHERSCAN_API_KEY="..."
paladin-cli arsenal test --mcp-streamable-http "https://mcp.etherscan.io/mcp" \
    --mcp-auth-token-env ETHERSCAN_API_KEY

# With full command and args
paladin-cli arsenal test --mcp-stdio "npx -y @modelcontextprotocol/server-filesystem /tmp"
```

---

## Configuration Files

### Paladin Configuration Schema

```yaml
# Identity
name: "PaladinName"

# System prompt (most important!)
system_prompt: |
  Define the Paladin's role, capabilities, and behavior here.

# LLM settings
model: "gpt-4o-mini"
temperature: 0.7
max_loops: 3
timeout_seconds: 300  # accepted, not applied in this release
stop_words: ["STOP"]

# Provider
provider:
  type: openai  # or deepseek, anthropic

# Optional: Memory
garrison:
  type: sqlite          # or in_memory
  config:
    path: ./garrison.db # required for sqlite
    max_entries: 1000

# Optional: Tools
arsenal:
  mcp_servers:
    - name: web_search
      type: stdio
      command: uvx
      args: [mcp-web-search]
```

### Battalion Configuration Schema

A Paladin entry takes one of three forms: `file: PATH` naming a Paladin configuration file (the
path is read from the directory you run the command in), the Paladin's own fields written in the
entry, or those fields under `inline:`. Every entry names `provider.type: openai`: `battalion run`
[supports no other provider](#the-provider-battalion-run-supports) and refuses an entry that names
one.

**Formation (Sequential):**
```yaml
type: formation
name: "FormationName"
pass_output_to_next: true
paladins:
  - inline:
      name: "Researcher"
      system_prompt: "Collect the facts on the topic."
      model: "gpt-4o-mini"
      provider:
        type: openai
  - file: ./agents/summarizer.yaml
```

**Phalanx (Parallel):**
```yaml
type: phalanx
name: "PhalanxName"
paladins:
  - inline:
      name: "SecurityReviewer"
      system_prompt: "Review the input for security problems."
      model: "gpt-4o-mini"
      provider:
        type: openai
  - file: ./agents/performance_reviewer.yaml
```

**Campaign (DAG):**
```yaml
type: campaign
name: "CampaignName"
nodes:
  - id: node1
    paladin:
      inline:
        name: "Triage"
        system_prompt: "Sort the request by urgency."
        model: "gpt-4o-mini"
        provider:
          type: openai
  - id: node2
    paladin:
      file: ./agents/responder.yaml
edges:
  - from: node1
    to: node2
start_node: node1
```

**Chain of Command (Hierarchical):**
```yaml
type: chain-of-command
name: "TeamName"
commander:
  inline:
    name: "Commander"
    system_prompt: "Split the task and assign the parts."
    model: "gpt-4o-mini"
    provider:
      type: openai
delegates:
  - file: ./agents/analyst.yaml
  - file: ./agents/writer.yaml
```

---

## Examples

### Example 1: Simple Q&A Agent

```bash
# 1. Create config
cat > qa-agent.yaml << 'EOF'
name: "QAAgent"
system_prompt: "You are a helpful Q&A assistant."
model: "gpt-4o-mini"
temperature: 0.7
max_loops: 1
provider: { type: openai }
EOF

# 2. Run
export OPENAI_API_KEY="sk-..."
paladin-cli agent run -c qa-agent.yaml -i "What is Rust?"
```

### Example 2: Multi-Stage Analysis

```bash
# 1. Generate formation template
paladin-cli battalion new -n Analysis -t formation -o analysis.yaml

# 2. Edit to add analyzer → summarizer → validator stages

# 3. Run
paladin-cli battalion run -c analysis.yaml -t formation
```

### Example 3: Agent with Web Search

```bash
# 1. Install MCP web search
pip install mcp-web-search

# 2. Create config with arsenal
cat > web-agent.yaml << 'EOF'
name: "WebAgent"
system_prompt: "You can search the web for current information."
model: "gpt-4o-mini"
temperature: 0.7
max_loops: 3
provider: { type: openai }
arsenal:
  mcp_servers:
    - name: web_search
      type: stdio
      command: uvx
      args: [mcp-web-search]
EOF

# 3. Run
paladin-cli agent run -c web-agent.yaml -i "Latest AI news"
```

---

## Troubleshooting

### Common Errors

#### Error: "Missing API key"

**Problem:** Required environment variable not set.

**Solution:**
```bash
export OPENAI_API_KEY="sk-..."
# Or for other providers:
export DEEPSEEK_API_KEY="sk-..."
export ANTHROPIC_API_KEY="sk-..."
```

#### Error: "Config file not found"

**Problem:** Path to configuration file is incorrect.

**Solution:**
- Use absolute paths: `/full/path/to/config.yaml`
- Or relative from current directory: `./config.yaml`
- Check file exists: `ls -l config.yaml`

#### Error: "Invalid YAML"

**Problem:** Syntax error in configuration file.

**Solution:**
- Validate YAML online: https://www.yamllint.com/
- Check indentation (use spaces, not tabs)
- Ensure all strings with special characters are quoted
- Use `yamllint config.yaml` if available

#### Error: "Invalid provider"

**Problem:** Provider type not recognized.

**Solution:**
- Valid providers: `openai`, `deepseek`, `anthropic`
- In a battalion file, only `openai`: see
  [the provider `battalion run` supports](#the-provider-battalion-run-supports)
- Check spelling in config file
- Use `paladin-cli agent new -p <provider>` to generate correct template

#### Error: "MCP server connection failed"

**Problem:** Cannot connect to MCP server.

**Solution:**
- Verify server is installed: `which uvx`, `which npx`
- Test server manually: `uvx mcp-web-search`
- Check command and args in config
- Ensure server supports MCP protocol
- Review server logs in stderr

#### Error: "Timeout"

**Problem:** A Paladin attempt exceeded its time limit.

**Solution:**
- Raise `max_loops`: an attempt is bounded by `max_loops` times 60 seconds, and the
  `timeout_seconds` of a Paladin is not applied in this release
- In a Conclave, raise the top-level `timeout_seconds` of the file (it bounds each expert and
  aggregator attempt)
- Check if LLM API is responding slowly
- Verify network connectivity

#### Error: "Rate limit exceeded"

**Problem:** Too many API requests to LLM provider.

**Solution:**
- Wait and retry
- Consider using cheaper model for testing
- Check provider's rate limits
- Add delays between requests

### Getting Help

- **Documentation:** See `examples/cli_configs/` for working examples
- **Issues:** Report bugs at https://github.com/DF3NDR/paladin-dev-env/issues
- **Verbose Mode:** `--verbose` adds detail on some commands; see
  [Quiet and verbose output](#quiet-and-verbose-output)
- **Logs:** Check stderr output for detailed error messages

### Performance Tips

1. **Model Selection:**
   - Use `gpt-4o-mini` for simple tasks (faster, cheaper)
   - Use `gpt-5.4` for complex reasoning
   - Use `deepseek-chat` for cost-effective alternative

2. **Temperature:**
   - Lower (0.0-0.3) for factual, consistent outputs
   - Medium (0.4-0.7) for balanced responses
   - Higher (0.8-1.0) for creative, varied outputs

3. **Max Loops:**
   - 1-2: Simple single-response tasks
   - 3-5: Default for most tasks
   - 6+: Complex multi-step reasoning

4. **Timeouts:**
   - A Paladin attempt is bounded by `max_loops` times 60 seconds
   - In a Conclave, the top-level `timeout_seconds` also bounds each attempt

5. **Battalions:**
   - Use Phalanx for parallel speedup
   - Use Formation for sequential pipelines
   - Monitor costs with `--verbose`

---

## Advanced Topics

### External Configuration References

Instead of inline Paladin configs, reference external files:

```yaml
paladins:
  - file: ./agents/analyzer.yaml
  - file: ./agents/summarizer.yaml
```

### Environment Variables

`paladin-cli` does not expand environment variables in agent or battalion YAML files, and no
`provider` key names one: the API key is read from the provider's own variable
(`OPENAI_API_KEY`, `DEEPSEEK_API_KEY` or `ANTHROPIC_API_KEY`). The one key that takes a
variable's name is `arsenal.mcp_servers[].auth_token_env`. See
[Environment Variables in YAML](cli-configuration.md#environment-variables-in-yaml).

### Custom MCP Servers

Create your own tools:
- Implement MCP protocol
- Register in arsenal configuration
- See MCP documentation: https://modelcontextprotocol.io/

### Streaming Responses

For real-time output (coming soon):
```bash
paladin-cli agent run -c config.yaml -i "Query" --stream
```

---

## See Also

### Documentation
- [CLI Configuration Guide](cli-configuration.md) - Complete reference for garrison and arsenal configuration
- [CLI Testing Guide](../contributing/testing-guide.md) - Guide for testing CLI commands
- [Main README](../introduction.md)

### Configuration Examples
- [Basic Paladin Example](https://github.com/DF3NDR/paladin-dev-env/tree/main/examples/cli_configs)
- [Advanced Paladin Example](https://github.com/DF3NDR/paladin-dev-env/tree/main/examples/cli_configs)
- [Formation Example](https://github.com/DF3NDR/paladin-dev-env/tree/main/examples/cli_configs)
- [Phalanx Example](https://github.com/DF3NDR/paladin-dev-env/tree/main/examples/cli_configs)
- [Campaign Example](https://github.com/DF3NDR/paladin-dev-env/tree/main/examples/cli_configs)
- [Chain of Command Example](https://github.com/DF3NDR/paladin-dev-env/tree/main/examples/cli_configs)
