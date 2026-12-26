// Generated from the card store by `just card header`: notes go below the end marker.
//! Lullmage's Familiar {1}{G}{U}
//! Creature — Beast, 2/4
//!
//! {T}: Add {G} or {U}.
//! Whenever you cast a kicked spell, you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LullmagesFamiliar
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: ManaSet::one(ManaColor::Green).colors | ManaSet::one(ManaColor::Blue).colors,
            amount: 1,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked))
            .effect(&gain_life(you(), 2)),
    ])
    .card();
