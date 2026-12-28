// Generated from the card store by `just card header`: notes go below the end marker.
//! The Notary Hobbits {3}{G}{G}
//! Legendary Creature — Halfling Advisor, 1/1
//!
//! When The Notary Hobbits enter, if they're not a token, create two tokens that are copies of
//! them, except the tokens aren't legendary.
//! {T}: Add {C} for each Halfling you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheNotaryHobbits
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Not(&Condition::Token(this())))
            .effect(&create_copies_arriving(
                you(),
                this(),
                Amount::Fixed(2),
                Some(ExceptIx::new(0)),
                &Arrival::NONE,
            )),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Halfling),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        ),
    ])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();
