// Generated from the card store by `just card header`: notes go below the end marker.
//! Once and Future {3}{G}
//! Instant
//!
//! Return target card from your graveyard to your hand. Put up to one other target card from your
//! graveyard on top of your library. Exile Once and Future.
//! Adamant — If at least three green mana was spent to cast this spell, instead return those cards
//! to your hand and exile Once and Future.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OnceAndFuture
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::GraveyardCard, yours()),
            TargetSpec::up_to_one(TargetKind::GraveyardCard, yours()).distinct(),
        ])
        .effect(&if_else(
            Condition::SpentMana(mana("{G}{G}{G}")),
            &sequence(&[
                return_to_hand(target()),
                return_to_hand(nth_target(1)),
                exile(this()),
            ]),
            &sequence(&[
                return_to_hand(target()),
                put_into_library(nth_target(1), LibraryPosition::Top),
                exile(this()),
            ]),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
