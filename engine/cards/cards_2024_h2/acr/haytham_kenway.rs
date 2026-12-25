// Generated from the card store by `just card header`: notes go below the end marker.
//! Haytham Kenway {2}{W}{U}
//! Legendary Creature — Human Knight, 3/3
//!
//! Protection from Assassins
//! Other Knights you control get +2/+2 and have protection from Assassins.
//! When Haytham Kenway enters, for each opponent, exile up to one target creature that player
//! controls until Haytham Kenway leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaythamKenway
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Subtype(Subtype::Assassin),
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Knight),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Assassin))),
            ],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .for_each_opponent(),
            )
            .effect(&exile_until_this_leaves(target())),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
