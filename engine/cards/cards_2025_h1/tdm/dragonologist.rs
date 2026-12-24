// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonologist {2}{U}
//! Creature — Human Wizard, 1/3
//!
//! When this creature enters, look at the top six cards of your library. You may reveal an instant,
//! sorcery, or Dragon card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
//! Untapped Dragons you control have hexproof.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dragonologist
    .abilities(&[
        when_enters(&dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                instant_or_sorcery(),
                Filter::Subtype(Subtype::Dragon),
            ]))),
            LibraryOrder::Random,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Not(&Filter::Tapped),
                Filter::Subtype(Subtype::Dragon),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .card();
