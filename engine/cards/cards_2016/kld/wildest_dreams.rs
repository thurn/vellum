// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildest Dreams {X}{X}{G}
//! Sorcery
//!
//! Return X target cards from your graveyard to your hand. Exile Wildest Dreams.
// End of the generated card header.
// Provisional (unread f855cfc535d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildestDreams
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[return_to_hand(target()), exile(this())]))])
    .card();
