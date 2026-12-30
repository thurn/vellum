# Choosing a ticket tier

Start with `tier:light`. Use `tier:high` only when the user explicitly requested
that tier for this work or the ticket meets one of the criteria below. This is
the only guide for that choice. Apply it when creating a ticket, assigning a
tier to a report, releasing a follower as independent work or changing a tier.

## Before filing

1. Read the acceptance criteria and the relevant code or design. Identify what
   the worker must change or decide. For a bug, trace the failing case far
   enough to distinguish a local omission from a fault in shared behavior.
2. For each high ticket, put one sentence in its body naming the user's request
   or the qualifying change and what could go wrong. For example, “Rejoining and
   cancelling can finish together, so the client must prevent a late connection
   from replacing the player's new room.” If you cannot give a specific reason,
   use light. An explicit request covers only the work the user named. Approval
   of a feature or a long run gives no tier preference.
3. Separate independent work. A new rule can land with its first card and
   scenario. Classify the other cards that use it separately. When a single
   acceptance test requires both changes together, judge the combined work.
   Judge each follow-up on its own, even when the original ticket was high.
4. Give every work ticket its own tier. Leave epics, including child epics,
   without one because Ignite inherits a missing tier from the nearest ancestor.
   Aim for at least half of the tickets filed to be light. Never use the
   remaining share as a quota for high tickets.

Size, priority, past failures, a `design:` label and unfamiliar code never
qualify a ticket on their own. If evidence is missing, file the bounded work of
reproducing or measuring the problem at light. Classify the repair when the
evidence identifies what it must do.

## When the user asks for a tier

Add the label `operator-tier` to a ticket when the user explicitly asks for its
tier, and quote the request in its body. When the request covers a whole epic,
label the epic too: there it covers every `tier:high` ticket inside, including
those filed later. Only the user's own words count. An agent never adds the
label for its own choice of tier, and nobody changes a tier that the label
covers without asking the user.

## Set verification and repairs

File routine verification at `tier:light`. This covers checking what a set still
owes, adding a missing scenario from an existing pattern, comparing recordings
with Arena, testing window sizes and reporting what remains. Apply this to every
round, including the last one. A previous round leaving work unfinished does not
change its tier.

Give complex repairs their own tickets. Judge each repair by the criteria below.
For example, a recording check can reproduce and report an overlap on a phone.
The ticket that repairs it is light too when the overlap is a reproduced layout
bug, as "Shared player interactions" explains. A missing wording in an existing
prompt can use light with inline review. Do not give the whole verification pass
the tier of a repair it might uncover.

## When high is justified

Meeting any one of these criteria is enough. The examples describe the part that
qualifies. They do not confer a tier on a project, directory or role.

### Rules and simulated games

- **Complex new rules behavior.** The interpreter needs a new way to represent
  or resolve a decision, cost, effect or interaction, and the new rule is
  complex as "How complex a new rule is" defines it. Say what the existing
  vocabulary cannot express, which sign of complexity applies and which game
  outcome depends on it. For example, remember which group of phased objects
  belongs to each return condition when several players can create overlapping
  groups. That a rule is new is not a reason by itself.
- **Kernel or rollout behavior.** Change how `engine/crates/vellum_kernel/`
  stores or advances game state, or change work done repeatedly while the AI
  simulates games. Identify the state invariant or the repeated operation.
  Examples include tracking object identity across zone changes, changing which
  actions a rollout considers and tracking down a measured instruction increase
  in games that never use the new rule. Reading kernel code, adding a test,
  running a benchmark or adding a simple new rule's arm to a kernel filter or
  `match` does not qualify.

#### How complex a new rule is

A new rule is complex when at least one of these is true:

- It must remember something that no store records yet, and that record has to
  stay correct while objects change zones, controllers or faces, are copied, or
  exist in overlapping groups.
- Several players decide or act in one event, and the result depends on the
  order, on simultaneity or on what each player may know.
- It adds or reorders a step of casting, paying, combat, the turn or resolution.
- It changes how continuous effects apply in layers, or how replacement and
  prevention effects are chosen and ordered.
- The epic's design leaves open how the rule should be represented.

Otherwise the new rule is simple, and its ticket is `tier:light` with
`review:inline`. Usually it adds one entry to a family that already works: a
filter, a condition, an amount, a duration, a trigger on an event the game
already reports, or a permission or restriction checked where similar ones are.
For example, "for the first time each turn" said of discarding a nonland card
extends a count that the game already keeps for all discards.

A ticket with several clauses takes the tier of its hardest one, so file simple
clauses apart from complex ones when each part is still worth a session. A long
list of cards or files, a `design:` label and rulings that need care are not
signs of complexity.

#### Other rules work

A new spelling of an existing effect can follow an established implementation
even when several exhaustive matches need an arm. Use the review rule below.
Writing cards with existing vocabulary, checking rejected drafts and recording
benchmark results are light. So is cataloguing one bad AI move. Identify any
missing mechanic separately.

### Shared player interactions

The worker must change how shared code positions, draws or animates objects, or
how a player makes a decision across views. Name the interaction and the cases
that have to work together. Examples include fitting an extra zone on both
tables, routing arrows around a changing row, and keeping a card's position
continuous as it moves between a hand and a prompt.

A reproducible fault can qualify before the exact cause is known if the ticket
identifies conflicting shared behaviors the worker must reconcile, such as two
views both animating the same object. A screenshot with no diagnosis, a shared
file path or an instruction to compare with Arena is insufficient. Inspecting
recordings, running the window matrix and filing findings are light. Evaluate
any required fixes on their actual scope.

**A reproduced layout bug is light.** This covers a card or control that a
generic UI check (overlap, off-screen, reachability or duplicate objects)
reports, or that a named board and window size show, even when the fix is in
layout code that every board uses. The process is settled: add the broken board
as a fixture or spec moment, fix the layout, and let those checks run over every
window. For example, a land with two attachments that cannot be clicked in a
crowded row is light. Use high only when the ticket names a conflict that those
checks cannot judge, such as two views animating the same object.

### State shared across components or over time

- **Ownership and compatibility.** Change a contract that multiple components
  must enforce together. Name the participants and the failure a local check
  would miss. Examples include keeping each seat's sideboard private on the host
  and on reconnect, or changing how saved matches restore turn ownership.
  Declaring types from a settled specification or porting another caller to an
  existing contract is light.
- **Ordering and reuse.** Correctness depends on the order of competing
  operations, recovery after interruption, or deciding when stored results are
  safe to reuse. Name the competing operations or the inputs that can make a
  result stale. Examples include cancelling a connection during a retry and
  changing which dependency changes invalidate a cached check. Adding a cache
  metric or calling an existing retry helper is light.

The epic author still settles the design. For a planning ticket that produces a
later epic, name the specific contract it must settle and the competing
requirements. For example, planning how isolated modules can reuse checks
without hiding a dependency change qualifies. Dividing a settled design into
tasks is light. A review must name the property at risk and the cases to check.

### Operational decisions and recovery

The worker must choose how to intervene in shared verification, delivery or
worker scheduling. A wrong choice could lose work, ship an unverified change or
keep the pool blocked. Name the evidence, the decision and how the worker can
tell that normal operation has resumed. Examples are commanding a declared
incident, isolating failures on a blocked release train, reconciling a repair
with staging, and deciding which work to stop or release when the pool cannot
make progress.

A postmortem qualifies when it must reconstruct how multiple safeguards failed
and establish a way to prevent the failure across the system. Writing the
timeline, rerunning a check, applying a known fix or filing a report is light.
Priority, an automated alert and the word “investigate” confer no tier.

## When light needs a review

Add `review:inline` to `tier:light` in any case below. The worker gets a fresh
review of the change before landing. Name the cases the reviewer must try in the
body or the linked design section.

- A routine engine change extends existing vocabulary or renderer wording in a
  specified form. Name the implementation to follow, a case that should match
  and a nearby case that should not. Include the affected players in a
  multiplayer example when the wording selects a player. For a clause group,
  check every clause against the criteria above before assigning the group.
- A simple new rule, as "How complex a new rule is" defines it. Name the entry
  it sits beside, and the cases from its design section that the reviewer must
  try, including one with several opponents when the rule names a player.
- A small interface fix has a known cause and file and corrects a missing case,
  condition or wording in an existing pattern. Name the broken state and a
  neighboring state that must stay unchanged.

Use light alone for other routine work, including tools, fixtures, tests, check
repairs, card definitions and mechanical refactors. The extra review targets
mistakes that existing checks can miss.

A blind trial on real tickets found that light cost about half as much as high
and matched it overall, but listed more defects in the light changes. It
compared an earlier generation of both models, so its numbers say little about
the models that run now. Judge the current light tier by how its own landed
tickets hold up.

## Changing the tier of a filed ticket

Anyone who triages a ticket may correct its tier while nobody has claimed it,
unless `operator-tier` covers it. When in doubt, leave the tier as it is. Update the sentence in the body that gives the reason for high, add
or remove `review:inline` to match, and say in a comment which criterion decided
it. When a worker releases a light ticket because the work met a criterion for
high, name that criterion and raise the ticket. A release for any other reason,
such as a conflict or a failed check, does not change the tier.

## Generated tickets and model trials

Ignite files some tickets itself. Examples include release repairs, incident
postmortems and alerts for missing verification. Scheduled rounds such as the
vizier's review of pool priorities can also carry a tier from their template.
These labels describe existing automation. They give no permission to use high
for similar work. Apply the same criteria when writing a new template or
reviewing draft commands such as those from `just set plan --tickets`. If a
template cannot establish a qualifying condition, default to light and classify
any follow-up separately.

A model trial can require a specific model. Use the model's own tier from
`[pool.models.<provider>]` in `ignite.toml` for that arm so a remapped alias
does not change the experiment. Use a model-specific tier only when the work
requires that model. Never use `tier:fable` without the user's explicit request.
Apply the ordinary criteria to repairs discovered during a trial.
