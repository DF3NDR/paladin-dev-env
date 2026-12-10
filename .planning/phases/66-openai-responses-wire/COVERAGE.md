# API Coverage — OpenAI Responses API (`POST /v1/responses`)

> Full coverage by default. Opt-outs are explicit, reasoned decisions.

Phase 66 adds the Responses wire inside `OpenAIAdapter` (plans 66-05 to 66-11). The surface below
is the request and response capability list from the vendor OpenAPI `master` spec as recorded in
`66-RESEARCH.md` (ledger R-01 to R-17, fetched 2026-12-10). Opt-out reasons cite the locked scope
in `66-CONTEXT.md` (`<domain>` out-of-scope list, Deferred Ideas) and REQUIREMENTS v2 (RESP-11,
RESP-12).

| capability | decision | reason |
|---|---|---|
| create response, buffered (`stream: false`) | INTEGRATE | |
| create response, streamed (typed SSE events to one terminal event) | INTEGRATE | |
| `input` messages with `system`, `user` and `assistant` roles | INTEGRATE | |
| `developer` role | OPT-OUT | not needed: `LlmRequest` has no developer role; the system prompt travels as a `system` input message |
| `instructions` field | OPT-OUT | not needed: the system prompt is sent as an `input` message, which is equivalent |
| `max_output_tokens` | INTEGRATE | |
| `temperature` and `top_p` | INTEGRATE | |
| `reasoning.effort` | INTEGRATE | |
| `reasoning.summary` (opt-in per model) | INTEGRATE | |
| `reasoning.mode` and `reasoning.context` | OPT-OUT | not needed: no `LlmRequest` or `ModelProfile` field and no requirement; unmeasured |
| `text.format` JSON schema (flat) and JSON object | INTEGRATE | |
| `store` (always `false`) | INTEGRATE | |
| `stream_options.include_obfuscation` | OPT-OUT | not needed: the vendor default is kept and the parser ignores the field |
| `include` (for example `reasoning.encrypted_content`) | OPT-OUT | explicitly out of scope: only serves response chaining, which RESP-03 forbids |
| `previous_response_id` chaining | OPT-OUT | explicitly out of scope (RESP-03, ROADMAP "not in this phase") |
| `conversation` (server-side conversation state) | OPT-OUT | explicitly out of scope: requests are never stored or chained (RESP-03) |
| `background` mode | OPT-OUT | deferred to RESP-11 (v2), reconsidered only if the probe shows streaming cannot hold a pro call |
| function tools (`tools`, `tool_choice`, `parallel_tool_calls`) | OPT-OUT | deferred to RESP-12 (v2); Arsenal tools reach the model as prompt text (D-18) |
| hosted tools (web and file search, code interpreter, computer use, MCP) | OPT-OUT | explicitly out of scope (ROADMAP "hosted tools") |
| `truncation` | OPT-OUT | not needed: the vendor default applies; context limits are the caller's |
| `service_tier` | OPT-OUT | not needed yet: only the default tier is priced by the owner (R-17, D-08) |
| `moderation` | OPT-OUT | not needed: no requirement asks for it |
| `metadata` | OPT-OUT | not needed: nothing is stored server-side (`store: false`) |
| `user` and `safety_identifier` | OPT-OUT | not needed yet: no `LlmRequest` field carries an end-user identifier |
| `prompt_cache_key` and prompt-cache retention | OPT-OUT | not needed yet: cached-token usage is still mapped from the response |
| `Idempotency-Key` header | OPT-OUT | not needed: the endpoint declares none (R-01) and D-03 never re-sends after send; probe P-17 may measure it |
| image input (`input_image` with `detail`) on the vision surface | INTEGRATE | |
| file input (`input_file`) and audio input | OPT-OUT | not needed: neither `LlmRequest` nor `VisionPort` carries files or audio |
| response `usage` (input, cached, output, reasoning, total; a reported cache-write count is surfaced as an unplaced `paladin.usage_unreconciled` finding until probe P-04 rules where it sits) | INTEGRATE | |
| response `status` and `incomplete_details` | INTEGRATE | |
| response `error` on `failed` | INTEGRATE | |
| `refusal` content parts | INTEGRATE | |
| `reasoning` output items: summary text | INTEGRATE | |
| `reasoning` output items: `encrypted_content` | OPT-OUT | explicitly out of scope: only useful for chaining; never read or logged |
| message `phase` (`commentary`, `final_answer`): every phase's text returned; a `final_answer` filter only on probe P-12 evidence and the owner's ruling | INTEGRATE | |
| retrieve, cancel, delete and list-input-items endpoints for a stored response | OPT-OUT | explicitly out of scope: nothing is stored and background mode is RESP-11 |
