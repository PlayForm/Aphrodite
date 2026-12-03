# ISSUE-11 AUDIT - unwrap_hermes_result: full bug-class + history

**Repo:** PlayForm/Aphrodite, branch `Development`, engine+bridge 1.4.5

**Date:** 2026-09-17

**Scope:** deep audit of `unwrap_hermes_result`
(crates/aphrodite-hermes/src/tools.rs:68-177), its git history, the hook path,
detect_type/build_preview, dead config levers. No code changed, nothing
committed.

**Companions:** ISSUE-11-ROOT-CAUSE.md (mechanism + minimal fix),
ISSUE-11-VERIFY-1.4.5.md (empirical repro on the 1.4.5 dylib).

---

## (a) Branch table of `unwrap_hermes_result` (tools.rs:68-177)

Gate: content trimmed starts with `{` **and** parses as a JSON object, else
`None` (lines 70-74). There is NO "known Hermes envelope" check - any JSON
object is eligible.

| #   | Branch (lines)                      | Envelope shape detected                                                                                        | Returns (content, type)                                                                                                                                                                                                                        | False-positive risk - legitimate user JSON that trips it                                                                                                                                                | User-visible symptom                                                                                                                            |
| --- | ----------------------------------- | -------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| 0   | Gate (70-74)                        | any JSON object                                                                                                | -                                                                                                                                                                                                                                              | everything below                                                                                                                                                                                        | -                                                                                                                                               |
| 1   | Terminal (81-107)                   | `output` string + `exit_code` key present, non-empty output                                                    | ``(output, `terminal` if contains "exit code:"/"Error:"; `build_error` if contains "error["/"error: could not"; `build_output` if contains Compiling/Finished/Running/test result:/Building/Installing/warning:; else `detect_type(output)`)`` | `{"output":"hello","exit_code":0}`; `{"output":"Compiling x","exit_code":0}`; `{"output":"boom\nexit code: 1","exit_code":1}` - any API response that happens to use an "output"+"exit_code" field pair | type flips to terminal/build_output/build_error/text; preview shows only the inner fragment                                                     |
| 2   | Diff (110-114)                      | non-empty `diff` string                                                                                        | `(diff, detect_type(diff))`                                                                                                                                                                                                                    | `{"diff":"-a\n+b\n","status":"x"}` - a data object with a "diff" field                                                                                                                                  | type/preview of the diff fragment, rest of object hidden                                                                                        |
| 3   | Error (115-122)                     | `error` string; "Found...matches" prefix → text; else non-empty and not starting `{`/`[`                       | ``(msg, `text`)``                                                                                                                                                                                                                              | `{"error":"rate limit exceeded","code":429,"retry_after":5}` - a real API error envelope                                                                                                                | marker shows only the message; `code`/`retry_after` invisible in type/preview; hint dropped                                                     |
| 4   | **Success-bool collapse (123-126)** | `success` == `true` AND `obj.len() <= 2`                                                                       | **hardcoded (`"ok"`, `"text"`)**                                                                                                                                                                                                               | `{"success":true}`; `{"success":true,"data":{...}}`; `{"success":true,"status":"ok"}` - **the ISSUE-11 repro shape**                                                                                    | **`[text:1L 2B \| ok]`**, type text, caller hint discarded (reported bug)                                                                       |
| 5   | Success-string (127-131)            | `success` is non-empty string not starting `{`                                                                 | ``(msg, `text`)``                                                                                                                                                                                                                              | `{"success":"ok","request_id":"r-1"}`; `{"success":"wrote 3 files"}`                                                                                                                                    | same `[text:1L 2B \| ok]`-style collapse to the string, type text                                                                               |
| 6   | Search (134-156)                    | `total_count` as u64 (matches[] optional)                                                                      | fabricated grep lines `path:line:content` (≤20) or `"N total"`/`"N total (truncated)"`; type `search`                                                                                                                                          | `{"total_count":42,"items":[...]}`; `{"total_count":3,"matches":[{"path":"x","line":1,"content":"y"}]}` - any data object with a total_count key                                                        | type `search`; preview is fabricated grep text or bare "42 total"; search previews only count `file:line:` lines so result can be `[search:1L]` |
| 7   | File-read content (158-162)         | `content` string                                                                                               | `(text, detect_type(text))`                                                                                                                                                                                                                    | `{"content":"hi","id":42,"role":"assistant"}` - the acknowledged 01-F2 test case (tools.rs:636)                                                                                                         | type text, preview `[text:1L 2B \| hi]`; round-trip intact but marker type/preview collapse (pinned as "acceptable" by test)                    |
| 8   | Priority keys (167-174)             | first of `description`/`summary`/`result`/`message`/`preview`/`found` as non-empty string not starting `{`/`[` | ``(s, `text`)`` - **no size guard**                                                                                                                                                                                                            | `{"result":"ok","data":{...},"meta":"m"}` (any size); `{"message":"hello","code":200}`                                                                                                                  | collapses to that one string, type text - same "ok" symptom at any object size                                                                  |
| 9   | None (176)                          | no shape matched                                                                                               | `None` → detect_type + caller hint honored (tools.rs:196-198)                                                                                                                                                                                  | -                                                                                                                                                                                                       | correct path (only safe route)                                                                                                                  |

Ordering matters: 1→9 is checked sequentially; an object matching multiple
shapes is captured by the first. All branches run before the caller's `type`
hint is consulted - `Some(...)` unconditionally overrides the hint
(tools.rs:193-199).

---

## (b) History timeline

All work happened in a single day (2026-07-14), five commits, in
`crates/aphrodite` then `crates/aphrodite-hermes`:

| When       | Commit                                      | What                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | Bug state                                       |
| ---------- | ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------- |
| -          | tags `Aphrodite/v1.2.0`, `v1.2.1`, `v1.2.2` | no extract/unwrap anywhere (grep 0/0/0)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | clean                                           |
| 2026-07-14 | **bf181d7** ("Version: 1.2.8")              | introduced `extract_hermes_result(content, classified_type)` in core `crates/aphrodite/src/hooks.rs` (75 lines). Gated on `classified_type.starts_with("json")` - only ran when the classifier already said JSON. Branches: output/exit_code, diff, error\|success-string (`"result: {msg}"`), total_count (`"{N} results found"`), content. **Lossy: hashed AND stored the extracted fragment** (`compute_key(eff_content)`, `inline_store_put(hash, eff_content)`) - retrieval returned the fragment, not the original wrapper. No success-bool branch. Hook path only. | lossy round-trip + json-gated misclassification |
| 2026-07-14 | **9e52762** ("v1.2.9")                      | wired extract into bridge `compress_into` (tools.rs) - the explicit `aphrodite_compress` tool path now unwraps too. Still lossy store.                                                                                                                                                                                                                                                                                                                                                                                                                                    | explicit path now affected                      |
| 2026-07-14 | **e25aa85**                                 | "Preserve original content in CCR store while improving preview": hash/store ORIGINAL content; extraction used only for type/preview. Damage narrows to type/preview-only - the current bug shape.                                                                                                                                                                                                                                                                                                                                                                        | preview-only false positives                    |
| 2026-07-14 | **8f138c1**                                 | moved function from core hooks.rs to bridge tools.rs as `unwrap_hermes_result` (Option<(String,String)>); **dropped the `starts_with("json")` gate** (any `{` object now unwraps); **ADDED the success-bool `"ok"` collapse (123-126) and success-string branch (127-131)** - the ISSUE-11 branch was born here (`git log -S '"ok".to_string()'` → only 8f138c1).                                                                                                                                                                                                         | **ISSUE-11 branch introduced**                  |
| 2026-07-14 | **26218a5**                                 | empty-terminal handling (F12): output-empty falls through to error; added terminal/build heuristics, "Found...matches" error branch, search matches-content builder, priority-keys fallback (167-174).                                                                                                                                                                                                                                                                                                                                                                    | branch table reaches its current 9-shape form   |

**Released versions containing it** (verified by grepping each tag):

| Version / artifact | `unwrap_hermes_result`                                                                                                                                                                | success-bool `"ok"` branch                                                           |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| v1.2.0 - v1.2.2    | `extract_hermes_result`/`unwrap_hermes_result`: NOT present (grep 0/0/0)                                                                                                              | -                                                                                    |
| v1.3.1 onward      | present (tools.rs, 6 hits)                                                                                                                                                            | present in **v1.3.1, v1.3.5, v1.3.7, v1.4.2, v1.4.3, v1.4.4, v1.4.5** (count 1 each) |
| Reporter's v1.3.7  | `unwrap_hermes_result` at tools.rs:66, unwrap applied in `compress_into` (tools.rs:191), original content stored (tools.rs:203) - the v1.3.7 shape is functionally identical to 1.4.5 | **bug fully present**                                                                |
| 1.4.5              | present (code + empirical dylib repro in ISSUE-11-VERIFY-1.4.5.md)                                                                                                                    | present - **NOT fixed across the whole 1.3.x/1.4.x line**                            |

---

## (c) Hook path reality check

- **Call sites:** `transform_tool_result` (lib.rs:414) and
  `transform_terminal_output` (lib.rs:435) both call
  `crate::tools::unwrap_hermes_result`; the result feeds the
  `classify: Option<(&str,&str)>` param of core
  `transform_tool_result_inner`/`transform_terminal_output_inner`
  (hooks.rs:172-197, 375-400). Core hashes/stores the ORIGINAL `content`
  (hooks.rs:193-195) and uses classify only for `type_str` + `build_preview`
  (hooks.rs:197). Storage lossless on the hook path too.
- **Real Hermes envelopes** (verified live this session + pinned by
  lib.rs:852-890 test): terminal → `{"output":...,"exit_code":N,"error":null}`;
  search_files → `{"total_count":N,"matches":[...],...}`; read_file →
  `{"content":...,"total_lines":N,...}`; patch/write_file →
  `{"success":...,"diff":...,"error":...}`. **The unwrap IS genuinely needed on
  the hook path** - without it, every automatic compression of a
  terminal/search/read result would preview as `[json:...]` (design pinned by
  `test_call_hook_transform_tool_result_unwraps_hermes_wrapper`, lib.rs:847-890,
  and tools.rs:654-667 terminal type test).
- **What would happen if explicit `aphrodite_compress` did NOT unwrap:** the
  caller's hint would be honored (tools.rs:197), JSON payloads would classify as
  json-family with a full-content preview (`[json:2keys 1L | success, data]`
  with hint → `[tool_result:1L 47B | {"success":true,...}]`), and the hook path
  would be untouched (separate call sites). The only loss: storing a literal
  Hermes wrapper string via `aphrodite_compress` would get a plain JSON preview
  instead of a terminal one - an acceptable trade, and the `type` hint covers
  it. **Conclusion: unwrap on the explicit path is unnecessary and is the bug;
  the heuristic belongs to the hook path only.**
- **Hook path has the same false-positive class** (ROOT-CAUSE §5.1): any tool
  result that happens to match a wrapper shape - `{"result":"ok",...}`,
  `{"content":"..."}`, `{"success":true}`, `{"total_count":N}` - gets its
  type/preview rewritten with no hint to disambiguate. Same 9-shape table
  applies; damage is type/preview-only there too.

---

## (d) detect_type / build_preview / dead-config findings

- **detect_type** (preview.rs:14-19) is a thin wrapper over the vendored
  Headroom classifier (`transforms::content_detector::detect_content_type`).
  JSON content classifies as a json-family type (`json`/`json_array`; proxy test
  proxy.rs:2977 pins `[{"a":1},...]` → `"json"`). **There is NO distinct
  `json_object` type in the taxonomy** - build_preview's json arm
  (preview.rs:273) covers `json_array | json | json_list` and
  `build_json_preview` (preview.rs:574-607) renders objects as
  `[json:Nkeys NL | k1, k2, ...]` via its `Object` arm. So a JSON payload, if it
  ever reached the classifier, would get an honest
  `[json:2keys 1L | success, data]` preview.
- **Why the reported payload classifies as `text`:** the classifier never sees
  it. `unwrap_hermes_result` collapses `{"success":true,...}` (≤2 keys) to the
  fragment `"ok"` with type `"text"` (tools.rs:123-126); `compress_into` then
  uses that type verbatim (tools.rs:193-194), silently discarding the caller's
  `tool_result` hint (hint is only consulted in the else-branch,
  tools.rs:196-198).
- **How `1L 2B` is computed:** `build_preview("text", "ok")`
  (preview.rs:169-307): `lines = content.lines().count()` = 1;
  `bytes = content.len()` = 2; `effective` stays `text`
  (`detect_semantic_type("ok")` → None, preview.rs:178-181); generic `_` arm
  (preview.rs:294-304) renders `[text:1L 2B | ok]`. The line/byte counts and
  hint are computed from the FRAGMENT, not the stored payload - the marker's
  `size` field (original content) stays honest while the preview lies.
- **Dead config levers - CONFIRMED:** `model_family` (config.rs:256) and
  `preview_max_chars` (config.rs:258) are declared in `PreviewsConfig`, and
  those two lines are the ONLY occurrences in the whole crates tree - nothing
  reads them, and `PreviewsConfig` itself is never referenced outside config.rs.
  There is no preview-template/model-aware system; every preview funnels through
  `build_preview`. No config can change the outcome; both knobs are inert (also
  confirmed by the reporter's experience - issue #11 mentions trying config
  knobs to no effect).

---

## (e) Full bug class - every false-positive shape and its symptom

The heuristic cannot distinguish a Hermes envelope from a user JSON payload. On
BOTH the explicit compress path and the hook path, any object matching a wrapper
shape gets its type/preview rewritten:

| #   | false-positive input shape                                                                     | resulting type / preview (symptom)                                                                                                                       | source                                                                       |
| --- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| 1   | **`success:true` + ≤2 keys**                                                                   | literal `"ok"`, type `text`, preview `[text:1L 2B \| ok]` - **the reported ISSUE-11 symptom**                                                            | tools.rs:123-126; test tools.rs:570 pins it                                  |
| 2   | **`success` string** (`"ok"`, `"wrote 3 files"`, ...)                                          | collapses to that string, type `text`                                                                                                                    | tools.rs:127-131                                                             |
| 3   | **`result`/`message`/`description`/`summary`/`preview`/`found` string field, ANY object size** | collapses to that one string, type `text` - same "ok" symptom at any size                                                                                | tools.rs:167-174; no len guard                                               |
| 4   | **`content` string field**                                                                     | collapses to inner string, type = detect of fragment (usually `text`), e.g. `{"content":"hi","id":42}` → `[text:1L 2B \| hi]`                            | tools.rs:158-162; the 01-F2 test knowingly accepts the type/preview collapse |
| 5   | **`output` + `exit_code` pair**                                                                | inner fragment classified `terminal`/`build_output`/`build_error`/`text`; a legit API response with these keys is mislabeled and its extra fields hidden | tools.rs:81-107                                                              |
| 6   | **`total_count` (+`matches`) key**                                                             | type `search`, preview is fabricated grep lines (`path:line:content`) or bare "N total"; a data object with a `total_count` field becomes type `search`  | tools.rs:134-156                                                             |
| 7   | **`diff` string field**                                                                        | type from diff fragment, rest of object hidden                                                                                                           | tools.rs:110-114                                                             |
| 8   | **`error` string field** (non-JSON-starting)                                                   | only the message survives in type/preview, `code`/`retry_after`/other fields invisible                                                                   | tools.rs:115-122                                                             |

Common consequences across ALL shapes:

- **Caller hint discarded** on the explicit path (type flips to
  `text`/`search`/`terminal`/`build_*` even when the caller passed e.g.
  `type: "tool_result"`).
- **Preview lies about size/shape**: L/B counts and the hint come from the
  fragment, so `1L 2B` can be printed for a 737-byte payload; the model's
  retrieval decisions (catalog/search/`[preview]` glance) are fed wrong signals.
- **Storage/retrieval always lossless** (since e25aa85): hash/store use the
  original content on both paths; the marker's `size` field is honest - only
  `type` + `preview` are corrupted. This is why the issue manifests as "preview
  broken, content fine".
- **Type corruption also breaks `aphrodite_search` type filters and any
  type-based downstream logic** (search matches `mk.ccr_type`, tools.rs:345).
- Same class fires on the hook path for ANY tool whose result matches a shape,
  with no hint to disambiguate (no fix that only touches compress_into closes
  the hook-path variants; ROOT-CAUSE §5.1).

**Fix direction (from ISSUE-11-ROOT-CAUSE, not applied here):** on the explicit
path, a caller hint must win over the heuristic and JSON previews must build
from the full content; optionally drop/guard the `"ok"` collapse so it requires
a known envelope key (`exit_code`/`total_count`/`matches`/`diff`) - since
`output`/`exit_code`, `diff`, `error`, `total_count`/`matches`, `content` are
all handled by branches above it, the success-bool branch only ever
false-positives.
