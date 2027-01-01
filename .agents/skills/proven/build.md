# Build one to three mechanics

The design is in your ticket. The bar: a player who has never seen the card
knows what happened, what they can do and why, without reading. Read
`client/AGENTS.md` and the `client` and `specs` skills.

The order is: build and write the record, commit, film, judge, then land.
Where the design is silent, "Arena comes first" and then "Principles" in
[the plan](../../../docs/proven-sprint.md) decide. Vellum answers a question
that Arena asks only in a case of exception 17 (`data/ui-conventions.json`);
a new case is added there with the moment that shows Arena asking and a test
that the other answers are no better.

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

Show each interaction with a spec moment of a real card or a story:

```sh
just client spec <card> --layout both
just client corpus --update <card>/   # <card> is its file name with hyphens
just client test <recording>          # the frame checks over every window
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

## Judge before you land

1. Commit without landing. Film each interaction from that commit: both seats,
   `desktop` and `phone`, `baseline` and `enhanced`.

   ```sh
   just client info <recording> --seat you
   just client film <recording> --from <moment> --to <moment> --seat you \
     --layout phone --tier enhanced --rate <n> --frame-width 760
   just client png <recording> --at prompt:1 --seat you --layout phone \
     --tier enhanced --scale 2
   just video film <id> <mm:ss> --span <s> --fps <n> --width 480   # Arena's clip
   ```

   Outside the repository, copy Vellum's PNGs to
   `<packet>/m1/<seat>-<layout>-<tier>-<n>.png` (`m2` for the next mechanic, no
   names) and Arena's clips of the same moments to `<arena>/m1/<seat>-<n>.jpg`.
   `<n>` is the recording's frame rate. A film holds 24 frames, so cut a longer
   span into several. Film both games from the same state of the table, with a
   third seat where it isn't clear who is meant.
2. **First message.** Start a new critic with the Agent tool (`model: "opus"`,
   `run_in_background: false`). Its prompt is the whole text of
   [critic.md](critic.md) and the line `Packet: <packet>`, nothing else. It
   returns its account of Vellum's films. Keep that text as it is.
3. **Second message.** To the same critic, with `SendMessage`, send only
   `Arena: <arena>`, or `Arena: none`. It lists each difference and scores the
   eight lines. Then start `ignite run -- sleep 600` in the background, so that
   Ignite doesn't release an idle ticket, and end your turn.
4. Explain each difference with Arena's evidence, a numbered exception or "no
   equivalent", or fix it. Fix each **fail** too. A fix means a new commit, new
   films and a new critic: never send a third message.
5. **Two rounds at most** for the ticket (one critic a round takes all its
   mechanics), then land the better version. A `fail` that is left becomes a repair
   ([SKILL.md](SKILL.md)), except these four, which never land, whatever the
   round: a mismatch with Arena, hidden information that shows, a lost choice,
   a control out of reach. Take out the change that has the fault, keep the last
   version without it, and file the change as a repair. A mismatch is a
   difference that step 4 could not explain.

A `match` needs all of this, compared in order: the same things appear, in the
same order and words; position and size agree within 3% of the table's width;
the route is the same; and each time is within two frames of the recording (or
the samples' spread, if wider; with one sample the time is `evidence-missing`).
Phone and three-player behavior is an adaptation, never a match.

End the `ignite land -m` note with one line for each mechanic and round, then
one for each interaction, in exactly this form, with
the frame check results above them:

```text
critic: <mechanic> round 1: 1 pass, 2 note, 3 fail, 4 pass, 5 pass, 6 pass, 7 note, 8 pass
parity: <mechanic> / <interaction>: <verdict> at <short commit>
```

`<verdict>` is `match`, `exception`, `no-equivalent` or `evidence-missing`.
Sound is `not assessed`: the critic can't hear. Say so in the note.
