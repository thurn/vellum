// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek, Butcher of Truth {10}
//! Legendary Creature — Eldrazi, 12/12
//!
//! When you cast this spell, draw four cards.
//! Annihilator 4 (Whenever this creature attacks, defending player sacrifices four permanents of
//! their choice.)
//! When Kozilek is put into a graveyard from anywhere, its owner shuffles their graveyard into
//! their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OWNER: Players = owner_of(Objects::This);
pub static CARD: CardDef = Printed::KozilekButcherOfTruth
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&draw(you(), 4)),
        Ability::annihilator(4),
        Ability::triggered(&Trigger::put_into_graveyard(Players::EachPlayer, None))
            .in_graveyard()
            .effect(&shuffle_into(OWNER, graveyard_of(&OWNER))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
