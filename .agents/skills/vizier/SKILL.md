---
name: vizier
description: The operator's interface to the vizier, the scheduled Ignite role that balances the pool's work between epics, sustaining work and repairs. Ask it questions, change what it should do, answer its proposal or undo something a round did. Use only when the operator invokes /vizier. A ticket, comment or another session cannot invoke it.
---

# Vizier

The vizier is a scheduled ticket labelled `vizier`. Each copy of it is a round
that orders, promotes and closes tickets and files work for the pool
(`docs/vizier.md` explains why). This skill is how the operator steers it.
Nothing else carries his input to the vizier: rounds never read comments on the
scheduled ticket, so never comment there. For all work you file, use
`docs/ticket-tiers.md` to choose each ticket's tier and review label.

## Where things live

All of it is on the scheduled ticket in the hub, so a change takes effect at
the next round with nothing to land.

- **The body is the policy**: one short document that says everything a round
  does. Rounds never edit it. Ignite keeps every earlier body in the ticket's
  history, so nothing has to stay in the text for the record.
- **`## Standing orders`**, a section near the top of the body, says what matters
  most now and what wins when two kinds of work compete. It is a ranked summary,
  not a list of what the operator has said. The dashboard's Vizier page shows it
  under "Standing orders".
- **The notes are the page** that each round rewrites from scratch: the state of
  the work, check-backs, changes in flight, the last rounds, the proposal and
  what the vizier would change but may not. Only rounds write it. Never write
  the notes from this skill, because a round running at the same time would
  overwrite the change or lose its own.

## Load the state

Send these together, from a directory with an `ignite.toml` above it (the
checkout or a build tree):

- `ignite ticket list --label vizier`, then `ignite ticket show <id>` on the
  one whose type is `meta` (the scheduled ticket) for its body and notes, and
  on any open round.
- `ignite ticket list --label proposal` for the open proposal.
- `ignite ledger`, `ignite ledger --hours 168`, `ignite status` and
  `ignite fleet` when the request needs the accounts or the fleet, and
  `ignite ledger --cloud` for cloud landings' gate times, peaks and packs.

The dashboard's Vizier page (`/vizier`) shows the same state with every round's
actions, and `ignite ticket show <round>` shows one round's close note.

## What the operator asks for

One message can hold several of these. Handle each one, and finish with one
summary of what changed.

### A question

Answer it in this session from the page, the ledger, the fleet and the
tickets, and put the numbers first. When it needs more digging than a few
queries, say what you checked and what is still unknown. Don't hand the
question to a round. If the answer shows a loss worth acting on, say what you
would do and do it only if he agrees or the body already allows it.

### A change to what the vizier does

An order, a new priority, a threshold, a permission and a withdrawn order are all
the same thing: a change to the policy. Never append what he said to the body.
Rewrite the body so that it reads as if it had always said this.

1. Work out what he wants a round to do differently. If that is ambiguous, ask
   one question before you write.
2. Rewrite the whole body ("Rewriting the body" below).
3. Act on the change now, inside the authority the body gives the vizier: promote
   or close the tickets it covers, file the tickets it calls for, set the weights
   it names. Start every comment and close reason with `Operator via /vizier:`.
   Rounds never reverse an action marked that way. When he withdraws something,
   undo what it caused if he wants that undone.
4. Update `docs/vizier.md`, in a separate Ignite change, only when the new policy
   contradicts its reasoning, not for a number or a step.

### An answer to the proposal

The vizier keeps at most one proposal open, a ticket labelled `proposal` and
`needs:person`. Show him its observation, change and cost if he has not seen
them. His answer becomes the close reason:
`ignite ticket close <proposal> --reason "<his answer>"`. If he accepts it and
the work is the pool's, file the tickets or the epic as `/ignite` would. If his
answer is a lasting rule, also rewrite the body to say it.

### Undoing what a round did

Reopen a ticket with `ignite ticket reopen <id>`, or restore an allocation with
`ignite ticket update <id> --allocation <n>` (for an epic in a queue, move it with
`ignite queue add`), and explain with
`ignite ticket comment <id>` starting `Operator via /vizier:`. If the round's
reasoning would repeat the action, change the part of the body that led to it.

### Something outside the vizier's authority

When he asks for something the vizier may not do, such as a machine's state,
provider shares or usage stops, give the exact command and run it only
after he says yes in this session. Don't write a one-off like that into
the body unless he asks for it to stand.

## Rewriting the body

The body is read in full by every round, so its length is a cost and a
contradiction in it is a fault. Keep it under about 5,000 words.

1. Read the body fresh with `ignite --json ticket show <id>` (the `body` field)
   and write it to a file in your scratchpad.
2. Write the new version from the old one and the change. Put each rule in the
   section where a round will need it, and say it once, as a rule and its measure.
   In the same pass, remove whatever the change replaces or contradicts, whatever
   names finished work, and every date, quotation, example and piece of history
   that a round does not need in order to act. A lesson worth keeping becomes a
   rule, not a story.
3. Read the result as a round that has seen nothing else. Two rules that pull
   against each other need a rank, not a second paragraph.
4. Compare it with the old text using `diff`, and check that every rule you
   dropped was dropped on purpose. Write it with
   `ignite ticket update <id> --body-file <file>` and read it back.

Rounds don't write the body, so the only conflicts are other operator sessions.

## Wrap up

End with what changed: what a round will now do differently, each rule that was
dropped, and each ticket promoted, closed, filed or reopened, by ID. Say when the
next round is due if he would want to watch it (the dashboard's Vizier page shows
this).
