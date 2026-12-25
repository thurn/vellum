// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight-Errant of Eos {4}{W}
//! Creature — Human Knight, 4/4
//!
//! Convoke
//! When this creature enters, look at the top six cards of your library. You may reveal up to two
//! creature cards with mana value X or less from among them, where X is the number of creatures
//! that convoked this creature. Put the revealed cards into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature cards with mana value X or less", X being the creatures that convoked this.
static REVEALED: Choose = Choose {
    count: 2,
    up_to: true,
    filter: Filter::All(&[
        creature(),
        Filter::stat(
            Stat::ManaValue,
            Comparison::AtMost,
            StatValue::Amount(&Amount::Count(&Objects::Convoked)),
        ),
    ]),
    to: PutTo::Hand { reveal: true },
    different: None,
};

pub static CARD: CardDef = Printed::KnightErrantOfEos
    .keywords(Keywords::CONVOKE)
    .abilities(&[when_enters(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(6),
        take: Taken::Choose(&REVEALED),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Shuffled,
    })])
    .card();
