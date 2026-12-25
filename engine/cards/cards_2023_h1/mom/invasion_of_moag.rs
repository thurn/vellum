// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Moag {2}{G}{W}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, put a +1/+1 counter on each creature you control.
//!
//! Bloomwielder Dryads
//! Creature — Dryad, 3/3
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! At the beginning of your end step, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread 30e37bdcc79b, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfMoag,
    PrintedShape::InvasionOfMoag,
    &[
        Printed::InvasionOfMoag.abilities(&[
            Ability::siege(),
            when_enters(&add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            )),
        ]),
        Printed::BloomwielderDryads.abilities(&[
            Ability::ward(Cost::mana(mana("{2}"))),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ))
                .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        ]),
    ],
);
