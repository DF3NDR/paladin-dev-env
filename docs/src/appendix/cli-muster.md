# paladin-cli muster - Battalion Generation

Write a Battalion configuration file from a task description.

## Table of Contents

- [Overview](#overview)
- [Quick Start](#quick-start)
- [Command Syntax](#command-syntax)
- [Generation Workflow](#generation-workflow)
- [Configuration Options](#configuration-options)
- [Best Practices](#best-practices)
- [Examples](#examples)
- [Troubleshooting](#troubleshooting)

## Overview

The `muster` command:
- **Picks** an orchestration pattern from keywords in the task text
- **Writes** a YAML configuration that `paladin-cli battalion run` loads
- **Shows** the configuration before saving it, unless `--no-review` skips the step

### What this release does

- The pattern comes from keywords in the task text. `muster` calls no LLM provider and needs no
  API key. Every run prints `LLM analysis failed: ... Using template fallback.`
- Formation, Phalanx and Conclave are the possible results. Campaign, Chain of Command and
  Maneuver are never recommended.
- `--provider` and `--model` are accepted and change nothing. Every agent in the file uses the
  provider `openai` and the model `gpt-4o-mini`. When either is given, one warning line on
  standard error says so, also with `--quiet`.
- `--execute` saves the file and then stops with an error (exit code 2).
- Answering `n` to "Accept this configuration?" and `y` to "Edit configuration?" keeps the
  generated text. No editor opens.

### When to Use Muster

✅ **Use muster when:**
- You want a starting file for a Formation, Phalanx or Conclave that you then edit

❌ **Don't use muster when:**
- You have a configuration already (run it with `paladin-cli battalion run`)
- You need a Campaign, a Chain of Command or a Maneuver (start from
  `paladin-cli battalion new`)

## Quick Start

### Basic Usage

```bash
# Words such as "then" give a Formation
paladin-cli muster --task "Extract the key facts, then write a report"

# Words such as "compare" give a Phalanx
paladin-cli muster --task "Compare the customer reviews from multiple angles"

# Words such as "debate" give a Conclave. Save to a chosen path and skip the review
paladin-cli muster --task "Debate whether to adopt the proposal" --output panel.yaml --no-review

# Run the saved file. The input is one line on standard input
echo "The proposal: move the weekly release to Tuesday" | paladin-cli battalion run -c panel.yaml -t conclave
```

## Command Syntax

The `muster` subcommand takes no positional argument; the task description is passed with
`--task` (or supplied interactively if omitted). Build the binary with the `cli` feature before
capturing this output yourself: `cargo build --release --features cli --bin paladin-cli` (the
binary carries `required-features = ["cli"]` and is not produced by a default `cargo build`).

```text
$ paladin-cli muster --help
Generate battalion configuration from task description

Usage: paladin-cli muster [OPTIONS]

Options:
      --task <TASK>          Task description
  -o, --output <OUTPUT>      Output file path
      --execute              Execute immediately after generation
      --provider <PROVIDER>  Has no effect: muster does not call a model
      --model <MODEL>        Has no effect: muster does not call a model
      --no-review            Skip review step
      --quiet                Enable quiet mode (minimal output)
      --verbose              Enable verbose mode (detailed output)
  -h, --help                 Print help
```

`--quiet` and `--verbose` are global flags shared by every subcommand. With `--quiet`, standard
output holds the configuration under review, which is shown unless `--no-review` is given, and,
without `--output`, the path of the file it wrote, alone on the last line. Prompts, warnings and
errors go to standard error, and the saved-to line is not printed. So
`file=$(paladin-cli muster --task "..." --no-review --quiet)` gives the name of the new file.
`--verbose` adds nothing to this command.

The orchestration pattern comes from keywords in the task text rather than from a flag, and output
is always YAML. The interactive steps are the task prompt (when `--task` is omitted) and the review
prompts (skipped with `--no-review`). There is no flag to force a pattern, pick an output format,
auto-confirm, tune generation temperature, toggle schema validation, or enter a conversational
refinement mode.

## Generation Workflow

The samples in this section come from one run.

### 1. Analysis Phase

```bash
paladin-cli muster --task "First analyze the text, then summarize the key points"
```

```text
┌═══════════════════════════════════════════════════┐
│ 🏰 Muster - Battalion Configuration Generator │
└═══════════════════════════════════════════════════┘
ℹ Analyzing task requirements with AI...
⚠ LLM analysis failed: Paladin execution error: LLM integration in muster - using template fallback. Using template fallback.

━━ 📋 Analysis Results ━━
ℹ Pattern: formation
ℹ Battalion: sequential_workflow
ℹ Reasoning: Detected sequential steps in task description
ℹ Agents: 2 recommended
```

### 2. Configuration Generation

```text
ℹ Generating battalion configuration...
```

### 3. Review Phase (skipped with `--no-review`)

The command prints the configuration under this heading:

```text
━━ 📄 Generated Configuration ━━
```

```yaml
# Battalion Configuration: sequential_workflow
# Pattern: formation
# Reasoning: Detected sequential steps in task description
# Generated by: paladin-cli muster at 2026-12-31 16:08:13.547665052 UTC

type: formation
name: "sequential_workflow"

paladins:
  - inline:
      name: "Analyzer"
      system_prompt: |
        Analyze the input and identify key points.
      model: "gpt-4o-mini"
      temperature: 0.7
      max_loops: 3
      stop_words: []
      provider:
        type: openai

  - inline:
      name: "Processor"
      system_prompt: |
        Process the analysis and generate output.
      model: "gpt-4o-mini"
      temperature: 0.7
      max_loops: 3
      stop_words: []
      provider:
        type: openai

# Pass output from each agent to the next
pass_output_to_next: true
```

Then it asks:

```text
Accept this configuration? [Y/n]
```

### 4. Save (and optional Execute)

The configuration is written to `--output`, or to
`muster_<battalion_name>_<timestamp>.yaml` if `--output` is omitted. The command then prints how
to run the file:

```text
To run this battalion: paladin-cli battalion run -c <path> -t formation
```

The input is one line on standard input:

```bash
echo "The text to analyze" | paladin-cli battalion run -c <path> -t formation
```

With `--execute`, the command saves the file, prints
`Immediate battalion execution - use 'paladin-cli battalion run' manually` as an error, and exits
with code 2.

## Configuration Options

### Orchestration Patterns

There is no flag to force a pattern. The command looks for these words in the task text, in this
order, and the first row that matches wins. The match ignores case and also finds a word inside a
longer one: "authentication" holds "then".

| Order | The task text holds | Pattern | Agents in the file |
|-------|---------------------|---------|--------------------|
| 1 | `then`, `after`, `followed by`, or both `analyze` and `summarize` | **Formation** (sequential) | `Analyzer`, `Processor` |
| 2 | `multiple`, `different perspectives`, `various`, `compare` | **Phalanx** (parallel) | `Analyst1`, `Analyst2` |
| 3 | `discuss`, `debate`, `consensus`, `decide` | **Conclave** (experts and an aggregator) | experts `Advocate`, `Critic`; aggregator `Moderator` |
| 4 | none of these | **Formation** | `Processor` |

Only row 4 puts the task text into the file, in the system prompt of its one agent. The other
rows write fixed system prompts: edit them, and give your material as input when you run the
battalion.

```bash
paladin-cli muster --task "Data processing pipeline: extract, then transform, then load"

paladin-cli muster --task "Analyze documents from multiple independent perspectives in parallel"

paladin-cli muster --task "Discuss the release plan and decide on a date"
```

For the other patterns, start from a template:

```bash
paladin-cli battalion new -n review -t maneuver -o review.yaml
```

### Provider Selection

`--provider` and `--model` are accepted and change nothing in this release. `muster` says so on
standard error, also with `--quiet`, and goes on:

```text
Warning: --provider and --model have no effect: muster does not call a model
```

To use another OpenAI model, edit `model` of each agent in the saved file. Leave `provider.type` as
`openai`:
`battalion run`
[supports no other provider](cli-usage.md#the-provider-battalion-run-supports) and refuses a file
in which an agent names one.

There is no `--temperature` flag on `muster` — generation temperature is not user-configurable
for this subcommand.

## Best Practices

### 1. Name the Shape You Want

✅ **Good:**
```bash
paladin-cli muster --task "Extract the key facts from the article, then summarize them"
```

❌ **Avoid** (no word of the table, so one agent):
```bash
paladin-cli muster --task "do content stuff"
```

### 2. Set the Details in the File

The number of agents, their names, prompts, models, loops and timeouts are fixed by the pattern.
Requirements written into the task text do not change them. Edit the saved file.

### 3. Use the Review Step to Confirm or Cancel

The review prompt (skipped with `--no-review`) lets you accept the configuration. To cancel before
anything is saved, answer `n` to "Accept this configuration?" and `n` to "Edit configuration?".

```bash
paladin-cli muster --task "Customer onboarding workflow"
```

### 4. Review Before Production

```bash
# Generate, then review the saved file
paladin-cli muster --task "Workflow" --output config.yaml

# Test before relying on it
echo "A sample input" | paladin-cli battalion run -c config.yaml -t formation
```

### 5. Use Version Control

```bash
# Save with descriptive names
paladin-cli muster --task "Draft the answer, then check it" --output workflow_v2.yaml

# Track changes
git add workflow_v2.yaml
git commit -m "feat: add the draft-and-check workflow"
```

## Examples

### Example 1: Data Analysis Pipeline (Formation)

```bash
paladin-cli muster --output data_pipeline.yaml --task "Clean the data, then analyze it, then write a report"
echo "Sales by week: 10, 12, 15" | paladin-cli battalion run -c data_pipeline.yaml -t formation
```

### Example 2: Parallel Content Processing (Phalanx)

```bash
paladin-cli muster --output content_processor.yaml --task "Compare multiple summaries of a blog post"
echo "The text of the post" | paladin-cli battalion run -c content_processor.yaml -t phalanx
```

### Example 3: Review Panel (Conclave)

```bash
paladin-cli muster --output design_review.yaml --task "Discuss the approval of the design document"
echo "The design in one paragraph" | paladin-cli battalion run -c design_review.yaml -t conclave
```

### Example 4: One Agent That Holds the Task

```bash
paladin-cli muster --output translate.yaml --task "Translate the release notes into French"
echo "The release notes" | paladin-cli battalion run -c translate.yaml -t formation
```

## Troubleshooting

### Common Issues

#### Issue: "LLM analysis failed"

This warning appears on every run. `muster` then picks the pattern from the table above. It is not
a sign of a missing API key.

#### Issue: Generated config is too simple

No word of the table matched, so the file holds one agent. Use a word of the table, or edit the
file.

#### Issue: Wrong orchestration pattern recommended

The rows of the table are checked in order, and a word inside a longer word counts. Reword the
task, or start from `paladin-cli battalion new`.

#### Issue: `--execute` stops with an error

The file is saved. Run it with `paladin-cli battalion run` and the command the page shows under
"Save".

#### Issue: LLM provider errors

`muster` calls no provider, so these come from `battalion run`. For "Missing API key", set
`OPENAI_API_KEY`; `battalion run` supports no other provider. Then check the setup:

```bash
paladin-cli setup-check
```

### Getting Help

```bash
# View all muster options
paladin-cli muster --help

# Check provider status
paladin-cli setup-check
```

## See Also

- [CLI Usage Guide](cli-usage.md) - Overview of all CLI commands
- [Battalion Documentation](../user-guides/battalion-patterns.md) - Understanding orchestration patterns
- [Paladin Configuration](../getting-started/quickstart.md) - Manual configuration guide
- [Council Command](cli-council.md) - Quick group discussions
- [Examples Directory](https://github.com/DF3NDR/paladin-dev-env/tree/main/examples) - Sample configurations

## Support

- **Issues**: Report bugs at https://github.com/DF3NDR/paladin-dev-env/issues
- **Discussions**: Ask questions in GitHub Discussions
- **Documentation**: Full docs at https://paladin-ai.dev

---

*Generated configurations should be reviewed before production use. Always test with sample inputs first.*
