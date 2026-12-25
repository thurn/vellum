// Generated from the card store by `just card header`: notes go below the end marker.
//! Rosecot Knight {4}{W}
//! Creature — Human Knight, 3/4
//!
//! Vigilance
//! When this creature enters, look at the top six cards of your library. You may reveal an artifact
//! or enchantment card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order. If you didn't put a card into your hand this way, put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RosecotKnight
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&sequence(&[
        dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]))),
            LibraryOrder::Random,
        ),
        if_then(
            Condition::Not(&Condition::Did),
            &add_counters(this(), CounterKind::PlusOne, 1),
        ),
    ]))])
    .card();
