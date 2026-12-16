# Incident: agent mulligans a keepable seven and ends on four cards

In a game against a human (build `e82a1928df`, seed 9058370182896149556), the
agent (`adaptive-v1`, playing the Dimir Hogaak deck) chose to play first, then
mulliganed its first seven-card hand, its 6-card hand and its 5-card hand, and
kept 4. The human reported it from the app's bug button ("can you double check
the mulligan decision by the AI here, this is pretty questionable").

**Verdict: the first mulligan was a blunder, a judgment call rather than a rules
error. The 6 and 5 card mulligans were reasonable.**

## The hands

Each keep-or-mulligan decision shows seven cards, and the player who keeps puts
the extra cards on the bottom afterwards. All three hands are what the agent
could see.

1. Moonshadow, Moonshadow, Thoughtseize, Brainstorm, Hogaak, Verdant Catacombs,
   Wasteland. The agent was on the play, so it would not draw on turn 1. The
   deck has 19 lands in 60 cards. This hand has two lands, and Verdant Catacombs
   fetches Underground Sea, which makes both black and blue. Four of the five
   spells cost one mana (Moonshadow, Moonshadow, Thoughtseize, Brainstorm), and
   Brainstorm digs for the third land. A strong Legacy player keeps this. The
   agent mulliganed.
2. Kaito, Bane of Nightmares, Misty Rainforest, Dryad Arbor, Thoughtseize, Daze,
   Brainstorm, Brainstorm. One land that makes blue and black (Misty Rainforest)
   and Dryad Arbor, which makes only green. Marginal either way. The search had
   Keep ahead by a hair, but chose Mulligan by visits.
3. Wasteland x3, Misty Rainforest x2, Swamp, Daze. Six lands and one spell
   leaves four lands and one spell to keep five. Mulligan is right.

The final four was Verdant Catacombs, Misty Rainforest, Moonshadow and Dark
Matter Manipulator.

## What the search knew

Mean reward of Keep against Mulligan (higher is better for the agent), from
`searches.json`:

```
Keep 7   0.437   Mulligan 0.492
Keep 6   0.446   Mulligan 0.443
Keep 5   0.296   Mulligan 0.358
Keep 4   0.437   Mulligan 0.266
```

Every mulligan decision on hands of five or more cards is valued as if a fresh
hand were better than the hand in front of it. The same pattern shows in
`2026-12-12-mulligan-to-zero`, where Mulligan led at every size down to one
card. The valuation of Mulligan is probably too high, and a keepable seven is
where it costs the most.

This incident records the observation only. No change was made to the AI.

## Reproduction

```bash
just review docs/incidents/2026-12-16-mulligan-two-lander-to-four.replay.json --turn 2
just review docs/incidents/2026-12-16-mulligan-two-lander-to-four.replay.json --agent recorded --turn 0
```

## Suite entries

`mulligan-two-lander-seven` (the agent's second decision of turn 0, Keep 7 or
Mulligan) forbids `mulligan`.
