// Generated from the card store by `just card header`: notes go below the end marker.
//! Moorland Haunt
//! Land
//!
//! {T}: Add {C}.
//! {W}{U}, {T}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature token
//! with flying.
// End of the generated card header.
// Provisional (unread 9e4a0c87181f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Moorland Haunt
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MoorlandHaunt
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{W}{U}"),
            &[
                CostPart::TAP,
                CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
            ],
        ))
        .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
