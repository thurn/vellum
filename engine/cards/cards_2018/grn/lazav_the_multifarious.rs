// Generated from the card store by `just card header`: notes go below the end marker.
//! Lazav, the Multifarious {U}{B}
//! Legendary Creature — Shapeshifter, 1/3
//!
//! When Lazav enters, surveil 1. (Look at the top card of your library. You may put it into your
//! graveyard.)
//! {X}: Lazav becomes a copy of target creature card in your graveyard with mana value X, except
//! its name is Lazav, the Multifarious, it's legendary in addition to its other types, and it has
//! this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LazavTheMultifarious
    .abilities(&[
        when_enters(&surveil(you(), 1)),
        Ability::activated(Cost::mana(mana("{X}")))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_is_x(),
                ]),
            ))
            .effect(&become_copy_except(this(), target(), ExceptIx::new(0))),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::It),
        (4, Reference::It),
        (5, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::Name("Lazav, the Multifarious"),
        CopyChange::WithSupertypes(Supertypes::LEGENDARY),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[Ability::activated(Cost::mana(mana("{X}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_is_x(),
            ]),
        ))
        .effect(&become_copy_except(this(), target(), ExceptIx::new(0)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
