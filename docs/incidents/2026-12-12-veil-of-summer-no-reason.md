# Incident: agent casts Veil of Summer with nothing to protect

In a game against a human (build `20926fa`, seed 7453566098128002046), the agent
(`pimc72-hidden-30m-anchor`, a Show and Tell and Omniscience deck) cast Veil of
Summer in its own precombat main phase on turn 2. The stack was empty, it had no
other spell to cast, and the human had cast nothing that turn. The human
reported it from the app's bug button ("opponent played veil of summer for
literally no reason").

**Verdict: a blunder.** Veil of Summer has flash. Its effects (a spell cast this
turn can't be countered by blue or black spells, and the caster has hexproof from
blue and black until end of turn) protect only spells cast that turn, and its
draw requires an opponent to have cast a blue or black spell that turn. Cast
into an empty stack on its own turn, with a single land played and nothing else
to cast, it did none of these and spent the card. Held, it could have answered
the human's next counterspell. The human held Force of Will, and the agent
cannot see that, but it can see that a blue deck is across the table.

## What the search knew

Two candidates, 4,096 visits each (8,192 rollouts, 11.5 s):

```
Pass              0.609
Cast Veil of Summer  0.630
```

The gap is 0.021 with equal visits, so the search could not tell the options
apart. Rollouts do not value holding a flash spell for the opponent's turn.

This incident records the observation only. No change was made to the AI.

## Reproduction

```bash
just review docs/incidents/2026-12-12-veil-of-summer-no-reason.replay.json --turn 2
just review docs/incidents/2026-12-12-veil-of-summer-no-reason.replay.json --agent recorded --turn 2
```

## Suite entries

`veil-of-summer-own-turn-empty-stack` (the agent's 5th decision, turn 2) forbids
`cast Veil of Summer`.
