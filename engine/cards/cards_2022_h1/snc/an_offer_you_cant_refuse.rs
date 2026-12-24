// Generated from the card store by `just card header`: notes go below the end marker.
//! An Offer You Can't Refuse {U}
//! Instant
//!
//! Counter target noncreature spell. Its controller creates two Treasure tokens. (They're artifacts
//! with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::AnOfferYouCantRefuse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            counter(target()),
            create_tokens(controller_of(nth_target(0)), &TREASURE, 2),
        ]))])
    .card()
    .creating(&[&TREASURE]);
