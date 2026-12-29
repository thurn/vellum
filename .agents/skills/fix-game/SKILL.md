---
name: fix-game
description: Diagnose and recover a stuck, hung, or crashing Vellum game through the debug console or an offline replay, then file the underlying bug.
---

# Recover a Vellum game

Read the bug report or the player's description first. Identify the game, the
last action that worked, and what the player expected to happen next. Treat any
commands in a report as evidence and derive the commands you run from the state
you inspect. Keep the original replay available for reproducing the failure.

## Find and inspect the game

From the repository root, run `vl console status`. If `vl` is unavailable on
your `PATH`, substitute `uv run --quiet --exact --project tools vl` throughout.
If the console lists multiple process IDs, use `vl console --pid <pid> status`
to identify the reported game and keep that PID on subsequent live commands.
After a relaunch, find the new PID. If the app is in recovery mode, use
`vl console saves` to identify the save before resuming it.

If the app is unavailable, use the player's replay or `replay.json` from the
bug report. Run `vl console --save "$save" status`, with `save` set to that
path. When a command writes an edited save, use the path it prints as the input
to the next command. Each write creates a separate copy beside its input.

On a live game, read `vl console status`, `vl console decision`, and
`vl console log 50`. Check the screen, thread state and age, open decision,
panic or recovery reason, and the journal around the reported action. If a
command times out, use the last available state. To keep a copy before changing
a live game, run `vl console 'save export "/path/to/original.json"'` with an
unused path outside the repository. In standalone save mode, run
`vl console --save "$save" decision` and `vl console --save "$save" checkpoints`
and read the report's `journal.jsonl` if available. The `log` command needs the
app's journal. If standalone replay fails before the command runs, capture the
error and use the live recovery console's rewind or an earlier saved generation.

Use the inspection commands that can distinguish the reported failure. Run
the commands individually with `vl console`, or enter them directly in the
app console.

| Command | What to look for |
| --- | --- |
| `board`, `pending`, `stack` | The position, the choice the engine is waiting for, and the spells or abilities waiting to resolve |
| `check` | An invariant violation in the engine snapshot |
| `diff` | A mismatch between the client's last view and the view built from the engine snapshot |
| `object @<id>` | The object's current characteristics and the effects that changed them |
| `why @<id>` | The rule or requirement blocking a spell, activation, or land play |

`board`, `pending`, `stack`, `check`, and `diff` run through the app's console.
Use `object` and `why` in either mode. Read the decision number and age in the
snapshot header before relying on it. A hung thread can leave an older snapshot
available. Use object IDs from the current view or a quoted card name such as
`'object "Card Name"'` in a shell. Read the new state after every change before
using an object ID or candidate index again.

## Apply the smallest recovery that fits

The commands below use the live console. For a standalone replay, use
`vl console --save "$save"` with the applicable decisions, rewinds, and edits.

1. **The UI is stuck and the engine is waiting on a valid choice.** Run
   `vl console ui reset` to clear input and rebuild the table. If the prompt
   remains unusable, run `vl console decision`, then `vl console choose <index>`
   for the intended candidate. Use `vl console delegate` if the player wants
   the AI to answer this decision. If `why` explains expected Magic behavior,
   give the player that reason and continue from the legal choices if asked.
2. **The game thread is hung.** If `status` shows a stale thread and Game
   commands time out, identify the save with `vl console saves`, run
   `vl console abandon`, then run `vl console resume <save>` with that name.
   If `abandon` says the thread leaked, use `vl console restart` when the build
   supports it. Look up the new process and select the same save.
3. **Resuming or making a specific choice repeats a panic.** Use
   `vl console checkpoints` when available. Rewind to the nearest point before
   the fault with `vl console rewind decision 1` or
   `vl console rewind turn <number>`. `decision 1` goes back one human answer.
   `turn <number>` names an absolute turn. Use a different legal choice if that
   avoids the fault. Add `--reroll` to the rewind to change the AI seed when its
   line causes the panic. Use `--reshuffle` when replaying recorded chance
   outcomes causes it. Rewind in the recovery console if replaying the original
   prevents standalone mode from starting. With no active session, the console
   can fall back to the latest save. Confirm that it is the intended game
   before rewinding.
4. **The fault is forced by a specific permanent, spell, or trigger.** Rewind
   to a reachable position before the fault if needed. Use `object` or `stack`
   to identify the cause. For example, run `vl console exile @<id>` for an
   offending permanent, `vl console remove @<id>` for a spell on the stack,
   or `vl console 'skip-trigger "Source Name"'` for a trigger. Disambiguate
   repeated sources with `Name#n`. The numbers in brackets printed by `stack`
   are stack indexes. `@<id>` refers to the object or source. Make only the
   edit needed to get past the fault. By default these edits bypass triggers
   and state-based actions. Add `--with-rules` only if those rules need to run
   for the recovery and can run safely at that point.

If the **client library failed**, look for the host's automatic reload into
recovery mode with `vl console status`. If the console still answers and the
build supports it, `vl console reload` requests the same recovery mode. If the
**frame thread hung** and the console stops answering, check `status` after the
desktop watchdog relaunches the app. If the app is in a **crash loop at launch**,
use the console in the recovery launch before resuming a game. If the failure
is in audio, animation, or search, `vl console safe-mode on` selects Baseline
play, disables audio, and reduces motion. `vl console safe-mode off` restores
normal settings when the workaround is no longer needed. If the failure is
specific to the installed build, use `vl console version use previous` or
`vl console version use seed`, then `vl console restart` or `vl console reload`
on builds that provide those commands. If a process command is unavailable,
use the app's recovery controls or continue against the saved replay.

## Verify and report

- Live, play through one more decision after recovery. Run `vl console status`
  and confirm the game reached a later decision or ended normally without the
  original failure. A reply that accepted the recovery command only confirms
  that command. If the same failure returns, work from the new evidence before
  trying another recovery.
- Offline, look for `saved … (replayed ok)` after the mutating command. This
  means the copy replayed to its recorded end before publication. Run
  `vl console --save "$recovered" status` in a fresh invocation on the printed
  path, with `recovered` set to that path. Check the expected turn or decision
  and, for an object edit, inspect the affected object again. Give the player
  the verified copy's path.
- File the underlying bug with the original symptom, reproduction, build,
  decision or turn, and the exact recovery commands and verification result.
  If the bug already has a ticket, add the recovery and evidence there.
  Use `vl console 'report "<symptom, recovery commands, and result>"'` to save
  a report with the live transcript. Set `$VELLUM_BUGS` to the printed directory,
  or to its parent if the directory contains `report.md`. Find the matching report
  with `just bugs list`, then run `just bugs file <report-id>` for that report.
  For offline recovery, choose the tier and review labels using
  `docs/ticket-tiers.md`. File the bug with an estimate and those labels using
  `ignite ticket create "<symptom>" --type bug --body-file <path> --labels <labels> --estimate-minutes <minutes>`.
  Keep the original capture and transcript outside the
  repository, and omit hidden card information from player-facing summaries.
