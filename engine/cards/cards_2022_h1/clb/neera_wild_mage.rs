// Generated from the card store by `just card header`: notes go below the end marker.
//! Neera, Wild Mage {4}{U}{R}
//! Legendary Creature — Human Elf Shaman, 2/7
//!
//! Whenever you cast a spell, you may put it on the bottom of its owner's library. If you do,
//! reveal cards from the top of your library until you reveal a nonland card. You may cast that
//! card without paying its mana cost. Then put all revealed cards not cast this way on the bottom
//! of your library in a random order. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeeraWildMage
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_once_each_turn()
            .effect(&sequence(&[
                may(
                    you(),
                    &put_into_library(Objects::TriggeredOn, LibraryPosition::Bottom),
                ),
                if_then(
                    if_you_do(),
                    &reveal_until_then(
                        you(),
                        nonland(),
                        &Revealed::new(
                            PutTo::CastFreeOrBottom,
                            LibraryRest::Bottom(LibraryOrder::Random),
                        ),
                    ),
                ),
            ])),
    ])
    .card();
