# Build one to three mechanics

The design is in your ticket. The bar: a player who has never seen the card
knows what happened, what they can do and why, without reading. Read
`client/AGENTS.md` and the `client` and `specs` skills.

Make each of these choices, in this order.

1. **Which object does the player act on?** A card, a player or a pile, by
   clicking it. Only what ends the decision (Pass, Submit, Cancel) stands above
   Pass.
2. **What does each word on screen replace?** Try position, motion, light or
   outline, sound, icon, number, a word on the object, a sentence, and stop at
   the first that works. For each word you add, say in the landing note why the
   earlier ones failed. Card names, rules text and Arena's wording are exempt.
3. **Which existing effect and sound do you vary?** Start from a file of
   `data/client/effects/` and base sounds of `data/audio/manifest.json`, changed
   by color, pitch, gain and delay. A rare, important event may be large; one
   that happens each turn is subtle. No effect delays input or hides a card
   being chosen.
4. **Where does the cause show?** Each change starts visibly at what caused it,
   and each refusal points at what forbids it.
5. **What is silent?** Only a choice where every other option is the same or
   worse and nothing is revealed. Full Control takes it back. Otherwise show a
   prompt with the best option selected. Offer the last answer first, and let
   one answer cover identical repeats.
6. **Does it work everywhere?** Every seat sees who did what, and to whom. On a
   phone each target is at least 40 by 40 points and no text is cut. It reads in
   Baseline graphics without sound.

## Make it play

A record alone shows and sounds nothing: wire each of its events.

- **A new effect** starts with `just client new effect <name>`. Edit the layers,
  remove `preview`, and check `just client png story/kit_fx/<name> --at 200ms`
  and `just client test story/kit_fx/<name>`.
- **An effect plays** from a timing entry. In `data/ui-conventions.json`, add a
  new effect's entry to the top `effects` list, and add
  `{"effect": "<name>", "when": "start", "case": "<case>"}` to the `effects` of
  the verb under `verbs` that moves at this event. Run `just conventions`.
  `client/crates/game_play/src/play/compile.rs` turns these entries into runs.
- **A sound plays** when the event's script step, built in that same directory,
  asks for it by the mechanic's name and the event's `on`, a short name such as
  `open`. Follow the two mechanics that already have a record.

Show each moment with a spec moment of a real card or a story. Look from both
seats, on desktop and phone, with effects (`enhanced`) and in Baseline:

```sh
just client spec <card> --layout both
for seat in you opponent; do
  for layout in desktop phone; do
    for tier in baseline enhanced; do
      just client film <recording> --from <moment> --to <moment> \
        --seat $seat --layout $layout --tier $tier
    done
  done
done
just client corpus --update <card>/   # <card> is its file name with hyphens
ignite test client-source client-validation
```

End with the record, `data/client/mechanics/<name>.json` (the mechanic's name in
lower case, hyphens for spaces), and delete every name in its `covers` from
`data/client/mechanics-missing.txt`:

```json
{
  "name": "open an attraction",
  "covers": ["open an attraction", "visit"],
  "level": "signature",
  "family": null,
  "icon": {"mark": "attraction", "when": "always, on the card"},
  "act": {"on": "card", "click": "visits the Attraction"},
  "prompt": {"shape": "a name from screens.json", "default": "the die"},
  "events": [{"on": "open", "effect": "attraction-open",
    "sound": [{"base": "bell-ring", "pitch": 3, "gain": -4, "at_ms": 0}]}],
  "refused": {"points_at": "what forbids it"},
  "silent": [{"choice": "which die to roll", "why": "all are the same"}],
  "interactions": [{"name": "visit the Attraction", "verdict": "match",
    "exception": null, "convention": null,
    "arena": [{"recording": "0f6xcsv1cA8", "from": "43:00", "to": "43:03",
      "seat": "you", "shows": "the die rolls"}],
    "vellum": [{"recording": "attractions-open", "at": "end", "seat": "you"}],
    "unknown": null, "searched": null, "adapted": ["phone"]}],
  "shown": [{"recording": "attractions-open", "from": "start", "to": "end"}]
}
```

- `level` is `signature`, `family` or `quiet`. `family` names the record whose
  animation this one shares, and is null when signature.
- `covers` lists the names in the card data that the record answers for, its own
  included. No name is covered twice.
- `effect` names a file of `data/client/effects/`. `base` is a sound under
  `sounds` in `data/audio/manifest.json`, `pitch` is in semitones and `gain` in
  decibels.
- `prompt`, `refused` and `icon` may be null and `silent` empty. `act.on` is
  `card`, `player`, `pile` or `none`. `events`, `interactions`, `shown` and
  `act` are never empty.
- Each interaction gets one verdict (`data/client/AGENTS.md` describes the
  fields). Where no recording shows it, or shows enough of it, the verdict is
  `evidence-missing`, with what is unknown and the searches made. A `mismatch`
  never lands.

Then `ignite land`.
