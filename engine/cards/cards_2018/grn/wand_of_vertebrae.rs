// Generated from the card store by `just card header`: notes go below the end marker.
//! Wand of Vertebrae {1}
//! Artifact
//!
//! {T}: Mill a card.
//! {2}, {T}, Exile this artifact: Shuffle up to five target cards from your graveyard into your
//! library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::WandOfVertebrae
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&mill(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::EXILE],
        ))
        .target(&TargetSpec::up_to(
            5,
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&shuffle_into(you(), target())),
    ])
    .card();
