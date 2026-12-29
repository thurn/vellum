// Generated from the card store by `just card header`: notes go below the end marker.
//! Arena
//! Land
//!
//! {3}, {T}: Tap target creature you control and target creature of an opponent's choice they
//! control. Those creatures fight each other. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Arena
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::This(CostAction::Tap)]))
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::creature_of_opponents_choice_they_control(),
            ])
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::Tap(nth_target(1)),
                fight(target(), nth_target(1)),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
