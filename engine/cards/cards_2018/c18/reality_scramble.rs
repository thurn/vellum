// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Scramble {2}{R}{R}
//! Sorcery
//!
//! Put target permanent you own on the bottom of your library. Reveal cards from the top of your
//! library until you reveal a card that shares a card type with that permanent. Put that card onto
//! the battlefield and the rest on the bottom of your library in a random order.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealityScramble
    .casting(&[CastingOption::Retrace])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Owned(&Players::You)))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Bottom),
            reveal_until_then(
                you(),
                Filter::SharesCardTypeWith(&target()),
                &Revealed::new(
                    PutTo::Battlefield { tapped: false },
                    LibraryRest::Bottom(LibraryOrder::Random),
                ),
            ),
        ]))])
    .card();
