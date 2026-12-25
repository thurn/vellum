// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Retrieval {3}{U}
//! Sorcery
//!
//! Return target instant or sorcery card from your graveyard to your hand.
//! Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 209d5a2a3760, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticRetrieval
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card();
