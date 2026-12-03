# Semantic move ledger

A ledger is a review artifact, not a runtime registry. Store the working copy
under .hermes/tmp, record the baseline commit and keep the final review map with
the migration evidence. Use CSV/JSON for machine comparison, Markdown for
review. Do not use the semantic map as a generated Rust module system.

Required columns:

| Column        | Meaning                                                                    |
| ------------- | -------------------------------------------------------------------------- |
| ID            | Stable baseline identity (crate target + old logical module + item + kind) |
| From          | Exact old physical path and qualified Rust item                            |
| To            | Exact candidate physical path and qualified Rust item                      |
| Key           | Context, operation, relation sequence, subject, kind                       |
| Owner         | Responsible wave and declaration owner                                     |
| Kind          | Definition, indivisible impl, structural index, test or asset              |
| Visibility    | Old and proposed visibility                                                |
| Configuration | Old and proposed cfg/feature/target expression                             |
| Consumers     | Resolved local, sibling and external call sites                            |
| Contract      | ABI, wire, test, macro or published Rust API pins                          |
| State         | Unchanged, proposed, moved, verified, blocked or exception                 |
| Evidence      | Commands, test results, diff or blocker                                    |

Example rows (illustrative, from the inspected pre-migration structure):

| ID                     | From                               | To                          | Key                                | State    |
| ---------------------- | ---------------------------------- | --------------------------- | ---------------------------------- | -------- |
| core-git-record-parse  | Preview/Parse/Git/Record/Fn.rs     | Content/Parse/Record/Git.rs | Content, Parse, Record, Git, Fn    | proposed |
| core-git-record        | Preview/Parse/Git/Record/Struct.rs | Content/Record/Git.rs       | Content, none, Record, Git, Struct | proposed |
| hermes-compress-schema | Schema/Compress/Fn.rs              | Tool/Schema/Compress.rs     | Tool, none, Schema, Compress, Fn   | proposed |

The examples are not move authorizations. Resolve actual content, visibility,
feature gates and destination collisions before approving a wave. A removed
facade is recorded as a structural row with its declarations' new owner. A split
file maps one row per item; a merged definition is not a layout move.

Review invariants: every baseline item accounted for, every candidate item with
one owner, one physical destination per independent definition, no case-folded
collision, no lost tests, no changes to pinned names, and a buildable checkpoint
per transaction. Record blocked commands as blocked, not passing.
