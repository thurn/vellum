// Generated from the card store by `just card header`: notes go below the end marker.
//! Siphon Insight {U}{B}
//! Instant
//!
//! Look at the top two cards of target opponent's library. Exile one of them face down and put the
//! other on the bottom of that library. You may play the exiled card for as long as it remains
//! exiled, and you may spend mana as though it were mana of any color to cast that spell.
//! Flashback {1}{U}{B}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiphonInsight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            dig_face_down(you(), &target_player(), 2, 1),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_color(),
            ),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{U}{B}"),
        parts: &[],
    }])
    .card();
