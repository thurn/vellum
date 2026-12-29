// Generated from the card store by `just card header`: notes go below the end marker.
//! Sutina, Speaker of the Tajuru {2}{G}
//! Legendary Creature — Elf Scout, 2/2
//!
//! When Sutina enters, search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.
//! Whenever Sutina attacks, you may return a land you control to its owner's hand. When you do, put
//! a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SutinaSpeakerOfTheTajuru
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::return_to_hand(Filter::Types(Types::LAND))]),
            ),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
