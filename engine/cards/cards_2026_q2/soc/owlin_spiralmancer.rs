// Generated from the card store by `just card header`: notes go below the end marker.
//! Owlin Spiralmancer {3}{U}
//! Creature — Bird Wizard, 3/4
//!
//! Flying, vigilance
//! Whenever you cast your first spell with {X} in its mana cost each turn, you may copy it. You may
//! choose new targets for the copy. (A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OwlinSpiralmancer
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(
        &const {
            Trigger::casts(Players::You, Filter::ManaCostHasX)
                .numbered(CastNumber::ByCasterMatching(1))
        },
    )
    .effect(&may(you(), &copy_spell(Objects::TriggeredOn)))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
