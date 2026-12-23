// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider Manifestation {1}{R/G}
//! Creature — Spider Avatar, 2/2
//!
//! Reach
//! {T}: Add {R} or {G}.
//! Whenever you cast a spell with mana value 4 or greater, untap this creature.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderManifestation
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
        Ability::triggered(&Trigger::casts(Players::You, mana_value_at_least(4)))
            .effect(&Effect::Untap(Objects::This)),
    ])
    .card();
