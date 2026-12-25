// Generated from the card store by `just card header`: notes go below the end marker.
//! Identity Echo {2}{R}
//! Enchantment
//!
//! {3}{R}: Exile target creature or planeswalker you control. Reveal cards from the top of your
//! library until you reveal a creature or planeswalker card. Put that card onto the battlefield and
//! the rest on the bottom of your library in a random order. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread ed72589cdba8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdentityEcho
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}")))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            reveal_until_then(
                you(),
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
                &Revealed {
                    found: PutTo::Battlefield { tapped: false },
                    rest: LibraryRest::Bottom(LibraryOrder::Random),
                    matches: 1,
                },
            ),
        ]))])
    .card();
