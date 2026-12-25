// Generated from the card store by `just card header`: notes go below the end marker.
//! Minas Tirith
//! Legendary Land
//!
//! Minas Tirith enters tapped unless you control a legendary creature.
//! {T}: Add {W}.
//! {1}{W}, {T}: Draw a card. Activate only if you attacked with two or more creatures this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::MinasTirith
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
