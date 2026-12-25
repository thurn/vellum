// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtue of Courage {3}{R}{R}
//! Enchantment
//!
//! Whenever a source you control deals noncombat damage to an opponent, you may exile that many
//! cards from the top of your library. You may play those cards this turn.
//!
//! Embereth Blaze {1}{R}
//! Instant — Adventure
//!
//! Embereth Blaze deals 2 damage to any target. (Then exile this card. You may cast the enchantment
//! later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = card_with_shape(
    Card::VirtueOfCourage,
    PrintedShape::VirtueOfCourage,
    &[
        Printed::VirtueOfCourage.abilities(&[Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::Whose(&Players::You)),
                Dealing::Noncombat,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&sequence(&[
            may(
                you(),
                &exile(top_of_library_amount(&you(), &Amount::Carried)),
            ),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ]))]),
        Printed::EmberethBlaze.abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
