// Generated from the card store by `just card header`: notes go below the end marker.
//! Genesis Wave {X}{G}{G}{G}
//! Sorcery
//!
//! Reveal the top X cards of your library. You may put any number of permanent cards with mana
//! value X or less from among them onto the battlefield. Then put all cards revealed this way that
//! weren't put onto the battlefield into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PERMANENTS: Choose = Choose {
    count: u8::MAX,
    up_to: true,
    filter: Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most_x()]),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::GenesisWave
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::X,
        take: Taken::ChooseRevealed(&PERMANENTS),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();
