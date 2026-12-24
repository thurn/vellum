// Generated from the card store by `just card header`: notes go below the end marker.
//! Obzedat's Aid {3}{W}{B}
//! Sorcery
//!
//! Return target permanent card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 7b6b2aaaef09, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObzedatsAid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
