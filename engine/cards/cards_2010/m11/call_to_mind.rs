// Generated from the card store by `just card header`: notes go below the end marker.
//! Call to Mind {2}{U}
//! Sorcery
//!
//! Return target instant or sorcery card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d0c5280ccb7d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallToMind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
