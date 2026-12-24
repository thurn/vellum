// Generated from the card store by `just card header`: notes go below the end marker.
//! Kellan, Planar Trailblazer {R}
//! Legendary Creature — Human Faerie Scout, 2/1
//!
//! {1}{R}: If Kellan is a Scout, it becomes a Human Faerie Detective and gains "Whenever Kellan
//! deals combat damage to a player, exile the top card of your library. You may play that card this
//! turn."
//! {2}{R}: If Kellan is a Detective, it becomes a 3/2 Human Faerie Rogue and gains double strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KellanPlanarTrailblazer
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&if_then(
            Condition::Is(Objects::This, Filter::Subtype(Subtype::Scout)),
            &modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Human),
                    Modification::AddSubtype(Subtype::Faerie),
                    Modification::AddSubtype(Subtype::Detective),
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            ),
        )),
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&if_then(
            Condition::Is(Objects::This, Filter::Subtype(Subtype::Detective)),
            &modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Human),
                    Modification::AddSubtype(Subtype::Faerie),
                    Modification::AddSubtype(Subtype::Rogue),
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
                    Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                ],
                Duration::Indefinite,
            ),
        )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
