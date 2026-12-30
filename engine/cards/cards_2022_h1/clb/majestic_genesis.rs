// Generated from the card store by `just card header`: notes go below the end marker.
//! Majestic Genesis {6}{G}{G}
//! Sorcery
//!
//! Reveal the top X cards of your library, where X is the greatest mana value of a commander you
//! own on the battlefield or in the command zone. You may put any number of permanent cards from
//! among them onto the battlefield. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const X: Amount = Amount::Greatest(Stat::ManaValue, &COMMANDERS_IN_PLAY_OR_COMMAND_ZONE);

static PERMANENTS: Choose = Choose {
    count: u8::MAX,
    up_to: true,
    filter: Filter::Types(Types::PERMANENT),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::MajesticGenesis
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: X,
        take: Taken::ChooseRevealed(&PERMANENTS),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    })])
    .card();
