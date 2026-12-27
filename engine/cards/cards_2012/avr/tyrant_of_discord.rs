// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrant of Discord {4}{R}{R}{R}
//! Creature — Elemental, 7/7
//!
//! When this creature enters, target opponent chooses a permanent they control at random and
//! sacrifices it. If a nonland permanent is sacrificed this way, repeat this process.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE_AT_RANDOM: Effect = sequence(&[
    choose_at_random(permanents_controlled_by(&target_player(), Filter::Any)),
    sacrifice(those()),
]);

pub static CARD: CardDef = Printed::TyrantOfDiscord
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&repeat_while(
            target_player(),
            &SACRIFICE_AT_RANDOM,
            &Condition::All(&[
                Condition::Did,
                Condition::Is(Objects::Sacrificed, nonland()),
            ]),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TYRANT: &str = Card::TyrantOfDiscord;
    const MANA: &[&str] = &[Card::Mountain; 7];

    pub const SCENARIOS: &[Scenario] = &[
        // Each nonland permanent repeats the process, and it ends when none is left.
        Scenario::new("Tyrant of Discord takes every nonland permanent")
            .battlefield(P0, MANA)
            .hand(P0, &[TYRANT])
            .battlefield(P1, &[Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                ME.casts(TYRANT),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 2),
            ]),
        // The first land ends the process.
        Scenario::new("Tyrant of Discord stops at a land")
            .battlefield(P0, MANA)
            .hand(P0, &[TYRANT])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(TYRANT),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, Card::Island, 1),
                THEM.has(Zone::Battlefield, Card::Island, 2),
            ]),
    ];
}
