// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorious Protector {2}{W}{W}
//! Creature — Angel Cleric, 3/4
//!
//! Flash
//! Flying
//! When this creature enters, you may exile any number of non-Angel creatures you control until
//! this creature leaves the battlefield.
//! Foretell {2}{W}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloriousProtector
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&sequence(&[
            choose_any_number(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Angel)),
                    ]),
                ),
                Prompt::new(Purpose::Choose),
            ),
            exile_until_this_leaves(those()),
        ])),
        Ability::foretell(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .casting(&[CastingOption::Foretell(mana("{2}{W}"))])
    .card();
