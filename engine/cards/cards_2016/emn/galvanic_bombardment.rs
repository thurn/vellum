// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Bombardment {R}
//! Instant
//!
//! Galvanic Bombardment deals X damage to target creature, where X is 2 plus the number of cards
//! named Galvanic Bombardment in your graveyard.
// End of the generated card header.
// Provisional (unread 9c2cbd6df1b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalvanicBombardment
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Plus(
                2,
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Named("Galvanic Bombardment"),
                )),
            ),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
