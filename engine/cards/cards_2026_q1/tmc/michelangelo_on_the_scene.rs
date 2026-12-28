// Generated from the card store by `just card header`: notes go below the end marker.
//! Michelangelo, On the Scene {4}{G}{G}
//! Legendary Creature — Mutant Ninja Turtle, 2/2
//!
//! Trample (This creature can deal excess combat damage to the player it's attacking.)
//! Michelangelo enters with a +1/+1 counter on him for each land you control.
//! When Michelangelo dies, return this card to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MichelangeloOnTheScene
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        )),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1)
            .says_your_hand()
            .refers(&[(1, Reference::Name)]),
    ])
    .card();
