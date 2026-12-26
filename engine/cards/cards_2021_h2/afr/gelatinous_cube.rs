// Generated from the card store by `just card header`: notes go below the end marker.
//! Gelatinous Cube {2}{B}{B}
//! Creature — Ooze, 4/3
//!
//! Engulf — When this creature enters, exile target non-Ooze creature an opponent controls until
//! this creature leaves the battlefield.
//! Dissolve — {X}{B}: Put target creature card with mana value X exiled with this creature into its
//! owner's graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GelatinousCube
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Ooze)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::activated(Cost::mana(mana("{X}{B}")))
            .target(&TargetSpec::exiled_with_this(Filter::All(&[
                Filter::Types(Types::CREATURE),
                mana_value_is_x(),
            ])))
            .effect(&put_into_graveyard(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[
        FlavorWord::new(0, "Engulf"),
        FlavorWord::new(1, "Dissolve"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
