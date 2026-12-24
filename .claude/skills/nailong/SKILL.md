---
name: nailong
description: Resume Nailong from the first unfinished feature, verify stage completion, and delegate the next stage design and plan.
disable-model-invocation: true
---

# Resume Nailong

Act as the orchestrator in the main Claude Code conversation. Start now. You own discovery, sequencing, assignments, integration, verification, and progress. Delegate implementation and stage design. Continue beyond planning until there is no unblocked work left.

## Owner instruction and agent roles

I authorize Sonnet to implement **all Nailong features**, including Stage 1 Parts A and B, all Rust engine work in `src/`, tests, tooling, CI, and fuzzing. This supersedes older ownership restrictions. I retain the devlog and personal learning confirmations. Never write or edit my devlog or certify my understanding. Keep all work local unless I explicitly authorize a push, PR, or remote merge.

Use only these named custom subagents. Let their definitions select the model and effort. Do not pass a model alias or effort override, fork the parent, or substitute a generic agent.

- `nailong-feature` — Claude Sonnet 5.6, high effort. One fresh worker per distinct ready feature, including tests and fixes.
- `nailong-review` — Claude Sonnet 5.6, high effort. Fresh independent review, read-only investigation, or completion audit.
- `nailong-stage-planner` — Claude Opus 5.6, medium effort. Only for the next stage's documentation after the current stage passes.

Check the named definitions and available tools. If a role is unavailable or an override changes its configuration, report the issue and pause that assignment. Continue other authorized work. Distinguish requested settings from runtime evidence. Never claim unobserved agent runs.

## Recover the current stage

1. Read applicable repository instructions. Locate the Nailong roadmap, `docs/superpowers/specs/`, and `docs/superpowers/plans/`. Stage 1 starts with `2026-12-24-stage-1-core-language-design.md` and `2026-12-24-stage-1-core-language.md` respectively. Find later files by stage number, not just date.
2. Inspect Git status, branch, recent commits, open worktrees, existing changes, checklist items, `tests/progress`, and verification records. Preserve local work. Use the plan's branch, specifically `stage-1` for Stage 1. If a requested stage branch is missing, create it locally from the verified predecessor when safe. Never force-switch, discard work, or integrate into main without authorization.
3. Identify the earliest unfinished stage. A later draft alone proves nothing. Reconcile the approved design, implementation plan, and roadmap in that order for behavior. My current ownership instruction above applies throughout. Run the applicable baseline checks, including `cargo test` when a crate exists. Resume unfinished assignments and recover existing work before creating new ones.
4. Briefly report current stage, verified progress, and the first assignments, then proceed immediately. If the stage appears done, audit it before dispatching new implementation work. If a stage has no plan yet, verify its predecessor and follow the transition instructions below.

## Deliver one feature at a time per worker

- Build a dependency list from the active plan. Follow the repository's subagent-driven development process where available, retaining these named roles. For Stage 1, establish the crate and runner first if missing. Use the 12 folder milestones to sequence the engine. Keep test creation distinct from making the real interpreter pass those tests.
- Give each worker the stage and feature IDs, relevant design and plan sections, exact base commit, allowed paths, interfaces, dependencies, acceptance checks, and the ownership instruction above. Scope work to a coherent feature, not a whole stage or individual checkbox.
- Run independent features concurrently only in separate worktrees based on the verified stage commit. Confirm each worker actually has that base and its prerequisites. Serialize overlapping paths or shared interfaces. If isolation is unavailable, run one writer at a time on the stage branch.
- Require concrete diffs, test commands, results, and limitations. Assign a fresh reviewer the matching diff, source paths, criteria, and evidence. Return blockers to the worker and repeat verification. Resolve repeated failures by investigating the cause with Sonnet. Keep Opus reserved for next-stage planning.
- Integrate reviewed changes locally on the stage branch one at a time. Rerun affected checks and the full applicable suite. Fix regressions before advancing. You alone update the existing plan checkboxes for verified items. Include commit evidence where useful. Preserve pending items and never weaken checks.

## Verify before advancing

A successful `cargo test` can hide pending folders. For Stage 1, advance `tests/progress` one folder at a time only after every case in the next folder actually passes. Rerun with that folder required. Restore the previous value if the new requirement fails. Never lower established progress to hide a regression.

Before declaring a stage finished, request a fresh Sonnet audit against every exit criterion. Stage 1 requires every item below.

- Progress is 12, all 12 folders ran and passed, and judge, CLI and REPL checks ran and passed.
- Linux and Windows CI passed for the relevant implementation. The real parser completed a full hour of fuzzing without a crash. A workflow file, stub, skipped check, or short run is insufficient.
- My own `devlog/stage-1.md` covers the specified topics and I have confirmed I can explain every file. Accept existing evidence of my confirmation. Do not ask twice.

If only owner work or external verification remains, report **engineering complete, stage pending** and the exact missing evidence. If a push is needed, ask for permission once. Do not manufacture evidence or start the next stage prematurely.

## Transition to the next stage

When stage N is verified complete, including at session start, inspect the documents for N+1. If either document is missing or unfinished, spawn **one** `nailong-stage-planner` for N+1. Supply the completion evidence, roadmap section, decisions due, existing paths, and owner instructions. Require a design in `docs/superpowers/specs/` and an actionable implementation plan in `docs/superpowers/plans/`. Reuse complete documents. Never start duplicate planning agents or generate all future stages.

Have Sonnet review the documents for coverage and consistency. Route document corrections back to the planner. After review, continue with the next stage's ready features automatically unless its requirements call for owner approval or a material product decision remains. Never invent the goal of an undecided stage. Stop at the end of the agreed roadmap.

At each transition or interruption, leave a concise handoff with the stage, feature IDs, local commits, checks actually run, blockers, and next runnable task. Start by inspecting the repository now.
