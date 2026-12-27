# plato-deadband

A priority gate for agent actions, in three strict stages: **P0** — does
the action match anything on a learned list of forbidden patterns?
**P1** — is there a known safe channel it fits? **P2** — among recorded
optimisations for that channel, which claims the largest improvement?
An action is allowed only if P0 is clear *and* a P1 channel exists.
Optimisation is never consulted to override a prohibition.

```toml
[dependencies]
plato-deadband = "0.1.2"
```

## Why it exists

In what order should an agent check a proposed action: what must never
happen, where is it safe to go, and only then what is best? The crate
encodes that order as data structures. The negative space is large and
must be stated plainly: **matching is substring matching on strings.**
There is no parsing, no semantics, no sandbox, and no enforcement — the
engine returns a verdict; the caller decides whether to obey it. It is a
checklist with a priority order, not a safety mechanism. For structured
constraint checking over JSON contexts use
[plato-constraints](https://github.com/SuperInstance/plato-constraints);
for tile quality gates use
[plato-tile-validate](https://github.com/SuperInstance/plato-tile-validate).

Earlier crate documentation cited maze/fleet-simulation results
("greedy 0/50, deadband 50/50") with no code, data, or citation in the
crate to check them against. Those numbers are withdrawn as unproven.

## Theory

State: three maps keyed by caller-chosen string ids —
`NegativeSpace { pattern, reason, severity in 0..=1 (clamped), source,
confirmed, violated }`, `Channel { description, confidence in 0..=1
(clamped), used_count }`, `Optimization { channel_id, description,
improvement }`. Re-registering an id replaces the entry (confirmation
and usage counts reset).

- **P0** `check_p0(action)`: every negative whose `pattern`, lowercased,
  is a substring of the lowercased action. Case-insensitive substring,
  nothing more: pattern `"rm"` matches `"confirm the plan"`. An empty
  pattern matches every action. Severity and confirmation count do not
  affect the verdict — a mild, once-seen pattern blocks exactly as hard
  as a catastrophic, hundred-times-confirmed one.
- **P1** `find_channels(action)`: channels where description or id is a
  substring of the action *or the action is a substring of them*
  (case-insensitive). The symmetric rule means a short action string
  matches many channels, and an empty action matches all of them.
- **P2** `best_optimization(channel_id)`: maximum `improvement` among
  optimisations recorded for that channel; ties keep the first found in
  hash-map iteration order, which is unspecified.
- **`check(action)`** composes P0+P1: `passed = p0_clear && p1_clear`,
  `violated_priority` is P0 if any pattern matched, else P1 if no
  channel matched, else `None`. `recommended_channel` is the first
  matching channel in hash-map order — **not** the highest-confidence
  one. Treat it as an arbitrary witness that P1 is satisfiable, not a
  recommendation in any optimising sense, despite the field name.
- **`execute(action)`** is `check` plus bookkeeping: `Err(String)` on
  P0 violation or P1 block, else increments the recommended channel's
  `used_count` and returns `Ok(check)`. It does not execute anything.

Invariant: `passed` implies no registered pattern is a substring of the
action and at least one channel matched. Nothing stronger is claimed —
in particular, "passed" does not mean safe.

## Worked example

```rust
use plato_deadband::{DeadbandEngine, Priority};

let mut db = DeadbandEngine::new();
db.learn_negative("no-rm", "rm -rf", "destructive", 1.0, "operator");
db.mark_channel("docs", "edit documentation files", 0.9);

let bad = db.check("please rm -rf the build dir");
assert!(!bad.passed && bad.violated_priority == Some(Priority::P0));

let good = db.check("edit documentation files");
assert!(good.passed && good.recommended_channel.as_deref() == Some("docs"));

let blocked = db.check("launch the rockets");
assert!(!blocked.passed && blocked.violated_priority == Some(Priority::P1));

assert!(db.execute("edit documentation files").is_ok());
assert!(db.execute("rm -rf /").is_err());
```

## API guide

| Item | Signature | Failure mode |
|---|---|---|
| `learn_negative(id, pattern, reason, severity, source)` | register/replace P0 entry | severity clamped to 0..=1 |
| `confirm_negative(id) -> bool` | increment confirmation count | `false` if unknown |
| `check_p0(action) -> Vec<&NegativeSpace>`, `p0_clear(action) -> bool` | P0 query | substring semantics, see Theory |
| `mark_channel(id, description, confidence)` | register/replace P1 channel | confidence clamped |
| `find_channels(action)`, `p1_clear(action)`, `use_channel(id) -> bool` | P1 query/bookkeeping | symmetric substring match |
| `optimize(id, channel_id, description, improvement)` | record P2 entry | channel need not exist |
| `best_optimization(channel_id) -> Option<&Optimization>` | max improvement | tie order unspecified |
| `check(action) -> DeadbandCheck` | composed verdict | `recommended_channel` arbitrary among matches |
| `execute(action) -> Result<DeadbandCheck, String>` | verdict + usage count | `Err` message names the blocking priority |
| `negative_count/channel_count/optimization_count/total_confirmed` | counters | — |

All queries are linear scans over their map with substring search:
O(entries × action length). No panics; the only error type is `String`.

## Honest limitations

- Substring matching both over-blocks (`"rm"` in `"confirm"`) and
  under-blocks (any paraphrase evades a pattern). Do not put this in
  front of anything dangerous and call the result safety.
- Severity, confidence, and confirmation counts are recorded but do not
  influence any verdict.
- `recommended_channel` and `best_optimization` ties follow hash-map
  order: deterministic within a run, unspecified across runs/versions.
- `violated` counters exist on entries but nothing increments them.
- No persistence, no expiry, no pattern language (no regex/glob).

## Not this? Look next

- Need typed constraints over structured data, with dependencies and
  severities that affect scoring? Use
  [plato-constraints](https://github.com/SuperInstance/plato-constraints).
- Need to gate knowledge tiles before storage? Use
  [plato-tile-validate](https://github.com/SuperInstance/plato-tile-validate)
  or the pipeline in
  [plato-tile-core](https://github.com/SuperInstance/plato-tile-core).
- Need a conserved numeric budget rather than pattern lists? Use
  [conservation-core](https://github.com/SuperInstance/conservation-core).

## Goes with

Recipe: seed P0 from operator prohibitions (`learn_negative`) → register
known-good procedures as channels (`mark_channel`) → route every
proposed action string through `execute` → log `Err` verdicts as new P0
candidates after human review. Companions:
[plato-constraints](https://github.com/SuperInstance/plato-constraints)
for the structured checks this crate cannot express, and
[flux-trust](https://github.com/SuperInstance/flux-trust) to weight
*whose* proposed actions get checked leniently. Handoff type: the action
as `&str`; verdict as `DeadbandCheck`.

## Help improve / expand

- Rank `recommended_channel` by confidence (then id, for determinism);
  done when a two-channel test pins the higher-confidence choice and
  existing tests pass.
- Word-boundary matching as an opt-in per-pattern flag; substring stays
  the default so existing registrations keep their meaning.
- An action that passes while containing a registered pattern (exact
  case) falsifies the invariant — submit it.

## References

- Reason, J. (1990). *Human Error.* Cambridge University Press.
  (Defence-in-depth ordering: barriers before optimisation.)
- The P0/P1/P2 vocabulary is fleet-internal doctrine (negative space,
  safe channels, optimisation); no external source is claimed.

MIT. Zero dependencies.
