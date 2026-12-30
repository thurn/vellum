// Generated from the card store by `just card header`: notes go below the end marker.
//! Durnan of the Yawning Portal {3}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Whenever Durnan attacks, look at the top four cards of your library. You may exile a creature
//! card from among them. Put the rest on the bottom of your library in any order. For as long as
//! that card remains exiled, you may cast it. That spell has undaunted. (It costs {1} less to cast
//! for each opponent.)
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_A_CREATURE: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Types(Types::CREATURE),
    to: PutTo::Exile,
    different: None,
};

pub static CARD: CardDef = Printed::DurnanOfTheYawningPortal
    .abilities(&[
        whenever_attacks(&sequence(&[
            dig(
                you(),
                4,
                Taken::Choose(&EXILE_A_CREATURE),
                LibraryOrder::Any,
            ),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.with_undaunted(),
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
