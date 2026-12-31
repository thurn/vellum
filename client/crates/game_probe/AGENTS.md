# Working in `game_probe`

This crate reads protocol recordings for replay, game-specific interface checks,
corpus grouping and standalone stories. Start in `driver` for replay data and
`agent` for script-aware checks. `kit_probe` owns generic frame checks.

`game_probe_tests` tests signatures, stories, playback and effects. A signature
change can change which recordings the interface gate sees. Inspect the corpus
when changing what a signature keeps.

## Recording signatures

`signature::Signature` is the ordered sequence of updates and click replies for
one seat. The corpus compares all seats in seat order, keeps the first name of
each group and includes every fixture separately.

- An update includes the turn step, active side, opening and undo flags, status,
  public handling, pending attack count, mulligan state, emblem and counter
  counts, floating mana colors and the incoming damage badge's presence, digit
  count and lethal glow.
- Zone cards contribute visibility, facing, tap and other visible statuses, stat
  and tag presence, counter and keyword counts and combat state. Battlefield
  cards use the same rows and pile order as placement, with tucked cards on the
  correct side. Stack items add ability state, target and paid-cost counts and
  the presence of X.
- Scripts contribute resets, beat boundaries, verbs, cause kinds, details
  controlling visible geometry, step timing and phases, and effects in order
  with their timing and subjects.
- Prompts contribute shape, body, part, state, counts, marks, payment previews
  and ordered buttons. The special purposes are `act`, `mana`, `mulligan`,
  `play-or-draw`, `priority` and `put-on-bottom`. A decision counts candidates
  by kind. A click contributes its open prompt or answer kind.
- `kit_text` measures line counts for inspectors, prompts and logs across their
  desktop and phone widths. Equal widths count once. Empty strings contribute
  zero lines.

Names contribute their effects on piling and wrapping. Rules text and object,
ability, decision and session IDs are left out.

## Which cards the corpus guards

`data/client/corpus.txt` alone decides, whatever a card's `// Provisional` line
says. A card that the file names is recorded and compared. Every other card is
sampled: the nightly sweep takes one in eight, a fault still fails, and a
signature that the corpus lacks is not reported. No new card needs an entry. A
change that brings a new kind of prompt, state or effect adds its recording with
`just client corpus --update <prefix>`. Without a prefix, the command refreshes
only the cards that the file already names.

## Table and feature stories

Use a card scenario to check legal game actions. Use a story beside the
exercised crate or feature for a client state supplied directly.

```text
story table 1600x900 desktop
life yours 14
card "Island" #8 battlefield.yours.lands tapped
card "Forest {n}" battlefield.theirs.lands x40
```

A `safe <top> <right> <bottom> <left>` line after the header insets every test
window, as a notch does. Paste `tree` card lines (see `src/story/table.rs`).
`x40` repeats a card, `{n}` counts copies, `{id:03}` pads the slot, `on(#7)`
attaches to #7. Zones keep line order. `playable` is for `hand.theirs`.

`just client story from <recording> --at <moment>` writes a portable example
with the selected window, seat, time and protocol messages. Use
`--feature settings` for an editable story of the Settings card. A feature story
with `replay` can drive the full client when it depends on another feature.
