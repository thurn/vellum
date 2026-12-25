// Generated from the card store by `just card header`: notes go below the end marker.
//! Scholar of the Ages {5}{U}{U}
//! Creature — Human Wizard, 3/3
//!
//! When this creature enters, return up to two target instant and/or sorcery cards from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread c0df98523f31, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScholarOfTheAges
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
