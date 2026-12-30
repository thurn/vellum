// Generated from the card store by `just card header`: notes go below the end marker.
//! The Tenth Doctor {3}{U}{R}
//! Legendary Creature — Time Lord Doctor, 3/5
//!
//! Allons-y! — Whenever you attack, exile cards from the top of your library until you exile a
//! nonland card. Put three time counters on it. If it doesn't have suspend, it gains suspend.
//! Timey-Wimey — {7}: Time travel three times. Activate only as a sorcery. (For each suspended card
//! you own and each permanent you control with a time counter on it, you may add or remove a time
//! counter. Then do it two more times.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Put three time counters on it. If it doesn't have suspend, it gains suspend."
static SUSPENDED_FOR_THREE: Effect = sequence(&[
    add_counters(those(), CounterKind::Time, 3),
    Effect::Keyword(&KeywordEffect::GainSuspend(those())),
]);

pub static CARD: CardDef = Printed::TheTenthDoctor
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&Effect::ExileUntil {
            player: you(),
            matching: ExileMatch::Card {
                filter: nonland(),
                below: None,
            },
            when_found: &SUSPENDED_FOR_THREE,
        }),
        Ability::activated(Cost::mana(mana("{7}")))
            .as_a_sorcery()
            .effect(&do_times(&Amount::Fixed(3), &time_travel())),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Allons-y!"),
        FlavorWord::new(1, "Timey-Wimey"),
    ])
    .card();
