// Generated from the card store by `just card header`: notes go below the end marker.
//! Gempalm Sorcerer {2}{U}
//! Creature — Human Wizard Sorcerer, 2/2
//!
//! Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
//! When you cycle this card, Wizard creatures gain flying until end of turn.
// End of the generated card header.
// Provisional (unread df406d54fc93, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GempalmSorcerer
    .abilities(&[
        Ability::cycling(mana("{2}{U}")),
        Ability::when_cycled(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Wizard),
            ])),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
