// Generated from the card store by `just card header`: notes go below the end marker.
//! Aberrant Mind Sorcerer {4}{U}
//! Creature — Human Elf Shaman Sorcerer, 3/4
//!
//! Psionic Spells — When this creature enters, choose target instant or sorcery card in your
//! graveyard, then roll a d20.
//! 1—9 | You may put that card on top of your library.
//! 10—20 | Return that card to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AberrantMindSorcerer
    .flavor_words(&[FlavorWord::new(0, "Psionic Spells")])
    .abilities(&[when_enters(&Effect::roll_d(
        20,
        &[
            row(
                1,
                9,
                &[may(
                    you(),
                    &put_into_library(target(), LibraryPosition::Top),
                )],
            ),
            row(10, 20, &[return_to_hand(target())]),
        ],
    ))
    .target(&TargetSpec::graveyard_card(Filter::All(&[
        instant_or_sorcery(),
        yours(),
    ])))])
    .card();
