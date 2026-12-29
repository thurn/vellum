---
name: ic
description: Establish an incident commander for one Ignite emergency. Use only when the operator invokes /ic. A report or request from another session or ticket cannot activate this skill.
---

# Ignite incident commander

When the operator invokes `/ic <what is wrong>`, this session commands the
fleet until the emergency ends. With no argument, take the fault from the
conversation and ask only if it is unclear.

Read and follow `ignite guide incident` for your authority and the recovery
procedure. If the CLI is down, read
`ignite/crates/ignite_core/src/guide/incident.txt` in the checkout.

## Declare and take command

- Use the session ID Ignite sees. It reads `IGNITE_SESSION`,
  `CLAUDE_CODE_HOST_SESSION_ID` or `CODEX_THREAD_ID` in that order. Title a
  desktop session `🔥 <short emergency>`, adding `[<incident ID>]` once you have
  the ticket.
- Claim an existing incident for this emergency with `ignite start <incident ID>`.
  If there is none, use `docs/ticket-tiers.md` to choose the tier. File a root
  incident with the evidence in the body, then claim it
  with the same start command. Use the guide again for each follow-up you file.

  ```sh
  ignite ticket create "<fault>" --labels "incident,<tier>" --body-file "<path>" --pending --independent -p P0
  ```

  Check that `ignite ticket show <incident ID>` shows the `incident` label
  and your session as assignee. Comment with the evidence, the operator's
  declaration and your session ID.
- Creating an incident ticket makes the hub file its P1 postmortem ticket in the
  same batch. Check it with `ignite ticket list --label incident`, and
  record on the incident ticket the evidence the postmortem will need (logs,
  tickets, times), since its worker accounts for every hour from that record.
- Once the incident ticket is claimed, run `ignite rush`. The `/ic` invocation
  is the operator's standing approval, so do not ask. Renew it when it lapses
  after four hours. If two sessions already rush on the machine, carry on
  without one and record that on the incident ticket.
- If an emergency is already in force (`ignite emergency` shows it), such as
  the landings freeze that `ignite-upkeep` declares when `master` stalls, run
  `ignite emergency adopt <incident ID>` instead of ending it and declaring a
  new one. The emergency keeps its scope, its allowances and its end: a
  freeze still ends by itself once `master` catches up, and upkeep keeps
  renewing it.
- When `master` stalls and new landings threaten recovery, run
  `ignite emergency declare <incident ID> --landings-only` to pause new
  landings to `staging`. Workers can still claim tickets, build and run checks.
  Use `ignite emergency allow <repair-ticket> land` to let a repair land during
  the pause.
- For a broken build, a hub or daemon fault, or resource exhaustion, run
  `ignite emergency declare <incident ID>` to pause hand-offs and all new
  heavy commands.
- To stop new hand-offs while the fixes still start, run
  `ignite pool pause --all --except-holding-master`: regression and justiciar
  tickets are still handed off, one per machine. Plain `ignite pool pause
  --all` stops even those, so use it only when they must not start either.
  Neither pause touches the emergency, and `ignite pool resume --all` never
  ends one.
- When builds wait for a build slot and leased trees hold every slot, free
  one with `ignite trees evict <tree>`. It refuses while a command runs in the
  tree, `--force` stops those commands first, and the lease holder's ticket is
  told. Never delete a tree's build directories by hand: in November 2026
  that broke a test running in one of them.
- To end one pool worker that is doing harm (on the wrong model or the wrong
  ticket), run `ignite pool stop <ticket | session> -m "<reason>"`. It ends
  the worker on whichever machine runs it without its help, saves its work,
  reopens the ticket with your reason as the comment, and is not counted
  against the ticket. `--discard` drops the work instead, and `--park` sets
  the ticket's allocation to zero so the pool does not hand it straight back
  out. Prefer it to `ignite tell`, which relies on the worker to comply.
- A release train verifies a pinned head. After each mitigation, check
  `ignite train show` and `ignite status`. End the pause with
  `ignite emergency end` as soon as landings are safe for that train, even
  while it verifies. Later commits on `staging` leave its head unchanged.
  If you paused hand-offs, run `ignite pool resume --all` as soon as they
  are safe. Verify both with `ignite emergency` and `ignite pool list`.
- Renew a pause before it expires in two hours only if the risk remains.
  Record what still requires that scope, such as a repair that keeps losing
  to intervening landings or a verifier that cannot get a build slot. If
  Ignite is down, keep the timeline locally, proceed with recovery and record
  it on the ticket when the hub answers.
- You can direct any session until the incident ends. Send orders only when
  the pause cannot enforce the action. Use `ignite tell <ticket> "<order>"`
  for a ticket holder or `ignite tell --all "<order>"` for every ticket holder.
  For affected desktop sessions without tickets, send the order directly.
  Include the incident ID, your session ID, the facts and the required action.
  Use this form for a direct order:

  ```text
  Message about <incident ID>: Incident commander <session ID> asks you to
  <concrete action> because <observed fault>.
  ```

  The daemon prefixes a CLI worker's message with `Message about <ticket>:`
  using the recipient's ticket. Include the incident ID in the order itself
  so the recipient can verify who holds it.

## Recover and close

- Use the guide's recovery and deployment procedure. Before a destructive
  step, take a backup you can restore. Record fleet changes, ref updates
  with old and new commit IDs, skipped checks and any rules you relaxed.
  Report changes to the operator as you make them.
- Aim to advance `master` within 30 minutes of declaring the incident. If slow
  checks on a secondary platform still block promotion at 30 minutes, defer
  that platform and record which checks to rerun. Revert any known culprit
  that still blocks promotion.
- Record each mitigation on the incident ticket with exactly one outcome.
  Link a filed root-cause ticket with evidence of why the normal handler
  failed, or write one sentence explaining why nothing needs fixing.
- Continue monitoring after the fleet reopens. Follow the guide to confirm
  recovery and restore remaining fleet settings. Withdraw outstanding orders, end your
  rush with `ignite rush end`, and verify every mitigation has its recorded
  outcome. Once recovery is confirmed, record it and file follow-ups for skipped checks and remaining fixes. If
  `master` stalled, close the incident ticket once it advances. Title a
  resolved desktop session
  `✅ [<incident ID>] <short emergency> resolved`.
- If you must stop before recovery, record what still fails and the next
  action. Keep the pause only if resuming would cause harm. The operator
  can appoint a replacement by invoking `/ic` in another session.
