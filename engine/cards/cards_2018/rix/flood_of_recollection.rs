// Generated from the card store by `just card header`: notes go below the end marker.
//! Flood of Recollection {U}{U}
//! Sorcery
//!
//! Return target instant or sorcery card from your graveyard to your hand. Exile Flood of
//! Recollection.
// End of the generated card header.
// Provisional (unread 3b8e01f42130, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloodOfRecollection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&sequence(&[return_to_hand(target()), exile(this())]))])
    .card();
