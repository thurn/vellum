//! Walking Ballista with lifelink, under Heliod, Sun-Crowned: removing a counter pings the
//! opponent, the damage gains its controller life, and Heliod's trigger puts a counter back on
//! Ballista, so each iteration costs the opponent 1 life and nothing else. The player gives
//! Ballista lifelink by hand first (Heliod's `{1}{W}` ability), which lasts the turn.

use super::prelude::*;

pub static SHORTCUT: ShortcutDef = ShortcutDef {
    card: Card::WalkingBallista,
    summary: "Walking Ballista pings an opponent for 1, lifelink gains you 1, and Heliod puts the counter back. Each iteration costs the opponent 1 life, until they lose.",
    pieces: &[
        (Card::HeliodSunCrowned, Zone::Battlefield),
        (Card::WalkingBallista, Zone::Battlefield),
    ],
    needs_one: &[],
    iteration: &[
        // Ballista's third ability: "Remove a +1/+1 counter from this creature: It deals 1
        // damage to any target."
        ShortcutStep::Activate {
            card: Card::WalkingBallista,
            ability: ObjectAbility::own(2),
        },
        // The damage resolves, then Heliod's life gain trigger.
        ShortcutStep::Pass,
        ShortcutStep::Pass,
    ],
    answers: &[ShortcutAnswer {
        purpose: Purpose::Target,
        pick: ShortcutPick::Named(Card::WalkingBallista),
    }],
    options: &[ShortcutOption {
        label: "Target",
        alternatives: &[
            ShortcutAlternative {
                label: "Opponent",
                answers: &[ShortcutAnswer {
                    purpose: Purpose::Target,
                    pick: ShortcutPick::Opponent,
                }],
            },
            ShortcutAlternative {
                label: "Yourself",
                answers: &[ShortcutAnswer {
                    purpose: Purpose::Target,
                    pick: ShortcutPick::You,
                }],
            },
        ],
    }],
    outcome: ShortcutOutcome::Win,
};
