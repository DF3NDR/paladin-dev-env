# Paladin CLI Configuration Guide

Comprehensive guide to configuring Paladin agents through YAML configuration files.

## Table of Contents

- [Overview](#overview)
- [Configuration File Structure](#configuration-file-structure)
- [Garrison Configuration (Memory)](#garrison-configuration-memory)
- [Arsenal Configuration (Tools)](#arsenal-configuration-tools)
- [Scheduler Configuration](#scheduler-configuration)
- [Complete Configuration Examples](#complete-configuration-examples)
- [Environment Variables](#environment-variables)
- [Troubleshooting](#troubleshooting)

## Overview

Paladin agents can be configured entirely through YAML files, enabling:

- **Reproducible deployments**: Version-control your agent configurations
- **Complex orchestration**: Configure multi-agent battalions with memory and tools
- **Environment-specific settings**: Use environment variables for sensitive data
- **Testing and CI/CD**: Run agents with mock providers and predictable configurations

## Configuration File Structure

Basic Paladin YAML configuration (`name`, `system_prompt`, `model` and `provider.type` are
required):

```yaml
name: "my-agent"
system_prompt: "You are a helpful AI assistant."
model: "gpt-4o-mini"
temperature: 0.7
provider:
  type: "openai"
max_loops: 3
stop_words:
  - "TERMINATE"
  - "DONE"
```

## Garrison Configuration (Memory)

Garrison provides memory capabilities to Paladins, enabling context retention across interactions.

The `garrison` blocks on this page belong to the agent file that `paladin-cli agent run -c` reads.
The application's `config.yml` uses other keys; see
[Garrison (Short-Term Memory)](../getting-started/configuration.md#garrison-short-term-memory).

### In-Memory Garrison

Fast, non-persistent memory suitable for single-session use:

```yaml
garrison:
  type: "in_memory"
  config:
    max_entries: 1000
```

**Configuration Options:**
- `type`: Must be `"in_memory"`
- `config.max_entries`: Maximum number of memory entries (default: 100)

**Use cases:**
- Development and testing
- Short-lived agent sessions
- When persistence is not required

### SQLite Garrison

Persistent memory backed by SQLite database:

```yaml
garrison:
  type: "sqlite"
  config:
    path: "./data/agent_memory.db"
    max_entries: 10000
```

**Configuration Options:**
- `type`: Must be `"sqlite"`
- `config.path` (`garrison.config.path`): Database file path, required. The file and its parent
  directory are created if they do not exist
- `config.max_entries`: Maximum number of entries before cleanup (default: 100)

**Use cases:**
- Production deployments
- Long-running agents with conversation history
- Multi-session context retention

### Limits an Agent File Cannot Set

`type`, `config.path` and `config.max_entries` are the only garrison settings of an agent file. The
loader fixes the rest: a limit of 4000 tokens and 10 preserved entries. A SQLite garrison that
passes `max_entries` or the token limit is not trimmed back to the limit: it keeps the 10 most
recent entries (fewer if `max_entries` is below 10) and the system messages. An in-memory garrison
removes one entry at a time, the oldest non-system entry first, until it is within the limit. The
token limit counts only entries that carry a token count, and the entries `paladin-cli agent run`
stores carry none.

### Memory Operations

When garrison is configured, Paladins automatically:

1. **Store interactions**: Each LLM call and response is recorded
2. **Retrieve context**: Recent interactions are included in prompts
3. **Semantic search**: Find relevant past interactions (future enhancement)

## Arsenal Configuration (Tools)

Arsenal enables Paladins to access external tools via the Model Context Protocol (MCP).

### MCP STDIO Servers

Connect to command-line MCP servers:

```yaml
arsenal:
  mcp_servers:
    - name: "web_search"
      type: "stdio"
      command: "uvx"
      args:
        - "mcp-web-search"

    - name: "filesystem"
      type: "stdio"
      command: "node"
      args:
        - "/path/to/mcp-server-filesystem"
        - "--root"
        - "/workspace"
```

**Configuration Options:**
- `name`: Unique identifier for the tool server
- `type`: Must be `"stdio"`
- `command`: Executable command (e.g., `uvx`, `node`, `python`)
- `args`: Command-line arguments as a list

### MCP Streamable-HTTP Servers

Connect to remote, optionally authenticated MCP servers over HTTP(S) (the real,
currently-implemented remote transport, D-02/D-03 — supersedes the retired `"sse"` type,
which was never actually SSE and now fails loud with a migration message):

```yaml
arsenal:
  mcp_servers:
    - name: "api_tools"
      type: "streamable_http"
      endpoint: "https://api.example.com/mcp"
      auth_token_env: "MCP_API_TOKEN"
```

**Configuration Options:**
- `name`: Unique identifier for the tool server
- `type`: Must be `"streamable_http"`
- `endpoint`: HTTP(S) endpoint for the MCP server
- `auth_token_env`: NAMES the environment variable holding the bearer token — an env-var
  REFERENCE, never a literal secret in this file. Resolved host-side at connect time and
  never serialized back out. Omit entirely for an unauthenticated server.

### Tool Discovery and Registration

When arsenal is configured:

1. **Auto-discovery**: All MCP servers are queried for available tools
2. **Registration**: Tools are registered in the arsenal registry
3. **LLM integration**: Tool schemas are included in LLM system prompts
4. **Invocation**: Paladins can call tools by name with JSON arguments

### Available MCP Servers

Popular MCP servers you can integrate:

- **mcp-web-search**: Web search capabilities (Brave, Google)
- **mcp-server-filesystem**: File system operations
- **mcp-server-git**: Git repository operations
- **mcp-server-brave-search**: Brave search API
- **mcp-server-slack**: Slack workspace integration
- **mcp-server-github**: GitHub API access

See [MCP Server Directory](https://github.com/modelcontextprotocol/servers) for more.

## Scheduler Configuration

Configure scheduled task execution for async operations:

This is a section of the application's `config.yml`; an agent file has no such section and ignores
one.

```yaml
scheduler:
  enabled: true
  default_cron: "0 0 * * *"  # Daily at midnight
  channel_size: 100
```

**Configuration Options:**
- `enabled`: Enable/disable scheduler (default: `false`)
- `default_cron`: Default cron expression for scheduled tasks
- `channel_size`: Task queue channel size (default: 100)

**Cron Expression Examples:**
```
"0 * * * *"      # Every hour
"0 0 * * *"      # Daily at midnight
"0 0 * * 1"      # Weekly on Monday
"*/15 * * * *"   # Every 15 minutes
"0 9-17 * * *"   # Hourly between 9 AM and 5 PM
```

**Use cases:**
- Scheduled content delivery
- Periodic agent execution
- Batch processing workflows

## Complete Configuration Examples

### Example 1: Basic Paladin with Memory

```yaml
name: "research-assistant"
system_prompt: |
  You are a research assistant that helps users find and analyze information.
  You have access to web search tools and maintain conversation context.

model: "gpt-4o-mini"
temperature: 0.7
provider:
  type: "openai"

max_loops: 5

garrison:
  type: "sqlite"
  config:
    path: "./data/research_memory.db"
    max_entries: 5000
```

### Example 2: Paladin with Tools and Memory

```yaml
name: "developer-assistant"
system_prompt: |
  You are a software development assistant with access to code search,
  file system operations, and Git commands. Use tools to help users
  with coding tasks.

model: "gpt-4o-mini"
temperature: 0.5
provider:
  type: "openai"

max_loops: 10

garrison:
  type: "sqlite"
  config:
    path: "./data/dev_memory.db"
    max_entries: 10000

arsenal:
  mcp_servers:
    - name: "filesystem"
      type: "stdio"
      command: "node"
      args:
        - "/usr/local/lib/mcp-server-filesystem"
        - "--root"
        - "/home/user/workspace"

    - name: "git"
      type: "stdio"
      command: "node"
      args:
        - "/usr/local/lib/mcp-server-git"

    # The server reads BRAVE_API_KEY from the environment it inherits.
    - name: "web_search"
      type: "stdio"
      command: "uvx"
      args:
        - "mcp-web-search"
```

### Example 3: Full-Featured Configuration

```yaml
name: "production-agent"
system_prompt: |
  You are a production AI agent with full capabilities:
  - Persistent memory for conversation context
  - Tool access for external operations

  Always maintain context across sessions and use tools when appropriate.

model: "gpt-4o-mini"
temperature: 0.7
provider:
  type: "openai"

max_loops: 5
stop_words:
  - "TERMINATE"
  - "TASK_COMPLETE"

garrison:
  type: "sqlite"
  config:
    path: "/var/lib/paladin/memory/agent.db"
    max_entries: 50000

arsenal:
  mcp_servers:
    - name: "web_search"
      type: "stdio"
      command: "uvx"
      args:
        - "mcp-web-search"

    # The server reads SLACK_BOT_TOKEN from the environment it inherits, so
    # the token stays out of this file.
    - name: "slack"
      type: "stdio"
      command: "node"
      args:
        - "/opt/mcp-server-slack"
        - "--workspace"
        - "T0000000"

    - name: "api_tools"
      type: "streamable_http"
      endpoint: "https://api.company.com/mcp"
      auth_token_env: "COMPANY_API_TOKEN"
```

## Environment Variables

### LLM Provider Keys

```bash
# OpenAI
export OPENAI_API_KEY="sk-..."

# DeepSeek
export DEEPSEEK_API_KEY="..."

# Anthropic
export ANTHROPIC_API_KEY="..."
```

### Tool Authentication

A tool server started with `type: "stdio"` inherits the environment of `paladin-cli`. Export the
variables the server itself reads in the shell before you run the command; Paladin does not read
them. A remote server's token is different: `auth_token_env` names the variable Paladin reads it
from (`COMPANY_API_TOKEN` in Example 3).

```bash
# Brave Search
export BRAVE_API_KEY="..."

# Slack
export SLACK_BOT_TOKEN="xoxb-..."

# Custom APIs
export COMPANY_API_TOKEN="..."
```

### Environment Variables in YAML

`paladin-cli` does not expand environment variables in agent or battalion YAML files: a value
such as `"${HOME}/data"` is used as that literal text. Write literal paths and values. A variable
reaches the command in three ways:

- a key ending in `_env` takes a variable's **name**, and Paladin reads that variable
  (`arsenal.mcp_servers[].auth_token_env`);
- the LLM API key is read from the provider's own variable (see
  [LLM Provider Keys](#llm-provider-keys)); no key in the YAML holds it;
- a stdio tool server inherits the environment, so it reads its own variables.

```yaml
garrison:
  type: "sqlite"
  config:
    path: "/var/lib/paladin/memory/agent.db"

arsenal:
  mcp_servers:
    - name: "api"
      type: "streamable_http"
      endpoint: "https://api.example.com/mcp"
      # The NAME of a variable, not its value. The bearer token is read from
      # API_TOKEN at connect time and is never written back to this file.
      auth_token_env: "API_TOKEN"
```

## Troubleshooting

### Garrison Issues

#### SQLite Database Locked

**Symptom:** `SqliteError: database is locked`

**Solutions:**
- Ensure only one Paladin instance accesses the database
- Check file permissions on the database file
- Use WAL mode for concurrent reads (automatic in SQLite garrison)

#### Memory Not Persisting

**Symptom:** Agent doesn't remember previous interactions

**Solutions:**
- Verify garrison type is `"sqlite"`, not `"in_memory"`
- Check database file path is correct and writable
- Check that the `agent` command actually built a garrison: it reads the config's `garrison`
  block and passes it to `instantiate_garrison` (`src/application/cli/config/loader.rs`), which
  constructs the `GarrisonPort` implementation (`InMemoryGarrison` or the SQLite-backed adapter)
  and hands it to `PaladinExecutionService::new`. If the whole `garrison:` block is absent from
  the config, `instantiate_garrison` returns `None` and the Paladin runs without memory — add a
  `garrison:` block with a `type` value. If `garrison:` is present but `type` is missing or
  blank, config loading fails before the Paladin ever starts (`garrison.type` is a required
  field with no default) — the symptom is a startup error, not silent memory loss.

### Arsenal Issues

#### Tool Not Found

**Symptom:** `ArsenalError: Tool 'tool_name' not registered`

**Solutions:**
- Verify MCP server configuration is correct
- Check MCP server command is executable: `which <command>`
- Test MCP server independently: run command with `--list-tools` (if supported)
- Check arsenal registry logs for tool discovery errors
- Check that the `agent` command actually built an arsenal: it reads `arsenal.mcp_servers` from
  the paladin config and passes it to `instantiate_arsenal`
  (`src/application/cli/config/loader.rs`), which builds an `ArsenalExecutionService` registered
  against each configured server and hands it to `PaladinExecutionService::new`. An empty or
  missing `arsenal.mcp_servers` list produces an arsenal with no tools registered — verify the
  server's `name` entry appears under `arsenal.mcp_servers` in the config.

#### MCP Server Connection Failed

**Symptom:** `ArsenalError: Failed to connect to MCP server`

**Solutions:**
- For STDIO: Verify command and args are correct
- For STDIO: Check executable is in PATH
- For Streamable-HTTP: Verify the endpoint is reachable: `curl <endpoint>`
- For Streamable-HTTP: Check the `auth_token_env`-named environment variable is set and the
  token is valid (a missing/invalid token surfaces as `ArsenalError::AuthFailed`)
- Review MCP server logs for startup errors

#### Tool Invocation Timeout

**Symptom:** Tool call hangs or times out

**Solutions:**
- Increase timeout in PaladinConfig
- Check MCP server is responding (may be slow external API)
- Verify tool arguments are valid JSON
- Check MCP server logs for errors

### Scheduler Issues

#### Scheduled Tasks Not Executing

**Symptom:** Jobs scheduled but never run

**Solutions:**
- Verify `scheduler.enabled: true` in config
- Check cron expression is valid: use [crontab.guru](https://crontab.guru/)
- Check the schedule's status through the Platform API's `/v1/schedules*` route family (Phase 27)
  — `GET /v1/schedules/{schedule_id}` reports `last_tick`/`next_tick`/`skipped_ticks`, which shows
  whether the tick is firing and whether runs are being skipped because a `fixed_thread` is busy;
  see [Platform API — Schedules](../api-reference/platform-api.md#schedules)
- Review scheduler logs for errors
- Verify `APP_SCHEDULES_ENABLED` and `APP_SCHEDULES_TICK_INTERVAL_MS` are set as expected

#### Invalid Cron Expression

**Symptom:** `SchedulerError: Invalid cron expression`

**Solutions:**
- Use standard cron format: `minute hour day month weekday`
- Test expression at [crontab.guru](https://crontab.guru/)
- Use quotes around cron expressions in YAML
- Common format: `"0 0 * * *"` (daily), `"*/15 * * * *"` (every 15 min)

### Configuration File Errors

#### YAML Parsing Failed

**Symptom:** `ConfigError: Failed to parse YAML`

**Solutions:**
- Validate YAML syntax: `yamllint config.yaml`
- Check indentation (use spaces, not tabs)
- Ensure strings with special characters are quoted
- Verify list syntax uses `- ` prefix

#### Required Field Missing

**Symptom:** `paladin-cli` reports the missing field as a YAML error, for example:

```text
Error: Invalid YAML syntax

Details: The configuration file 'config.yaml' contains invalid YAML:
  missing field `model`
```

**Solutions:**
- Review configuration file structure above
- Ensure all required fields are present:
  - `name`
  - `system_prompt`
  - `model`
  - `provider.type`

#### Environment Variable Not Resolved

**Symptom:** A value written as `"${...}"` in an agent or battalion YAML file is used as that
literal text.

**Solutions:**
- Replace it with the literal value: these files are not expanded (see
  [Environment Variables in YAML](#environment-variables-in-yaml))
- For a remote server's token, give `arsenal.mcp_servers[].auth_token_env` the variable's name as
  a plain string (for example `auth_token_env: "API_TOKEN"`) and export that variable
- For a stdio server, export the variables the server reads before running `paladin-cli`
- For the LLM API key, export the provider's variable (for example `OPENAI_API_KEY`)

### Common Error Messages

| Error | Cause | Solution |
|-------|-------|----------|
| `Invalid field value`: `The field 'garrison.type' has an invalid value: must be one of: in_memory, sqlite` | Invalid garrison type | Use `"in_memory"` or `"sqlite"` |
| `ArsenalConfigError: Missing required field 'command'` | STDIO config incomplete | Add `command` and `args` fields |
| `ArsenalConfigError: Missing required field 'endpoint'` | Streamable-HTTP config incomplete | Add `endpoint` field for `streamable_http` type |
| `ArsenalConfigError: ... 'type' 'sse' is deprecated` | Config still uses the retired `sse` type | Change `type` to `"streamable_http"` and rename `url`/`auth_token` to `endpoint`/`auth_token_env` |
| `SchedulerError: Job not found` | Attempting to cancel non-existent job | Check JobId is valid before cancellation |
| `LlmError: API key not found` | Missing environment variable | Set provider API key: `export OPENAI_API_KEY=...` |

### Getting Help

Still having issues? Check:

1. **Logs**: Run with `-v` flag for verbose output
   ```bash
   paladin-cli agent run -c config.yaml -i "test" -v
   ```

2. **Test Configuration**: Use `paladin-cli setup-check` to verify environment

3. **GitHub Issues**: [github.com/DF3NDR/paladin-dev-env/issues](https://github.com/DF3NDR/paladin-dev-env/issues)

4. **Documentation**:
   - [CLI Usage Guide](cli-usage.md)
   - [Testing Guide](../contributing/testing-guide.md)
   - [Architecture Documentation](../architecture/overview.md)

---

**Last updated:** February 14, 2026  
**Epic:** 23 - CLI, Config & Infrastructure Completion
