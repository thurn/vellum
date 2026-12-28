// Generated from the card store by `just card header`: notes go below the end marker.
//! Nostalgic Dreams {G}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard X cards.
//! Return X target cards from your graveyard to your hand. Exile Nostalgic Dreams.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NostalgicDreams
    .additional_cost(&[CostPart::discard_x()])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[return_to_hand(target()), exile(this())]))])
    .card();
