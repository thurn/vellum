// Generated from the card store by `just card header`: notes go below the end marker.
//! Scour the Desert {3}{W}{W}
//! Sorcery
//!
//! Exile target creature card from your graveyard. Create X 1/1 white Bird creature tokens with
//! flying, where X is the exiled card's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIRD: CardDef = Token::BirdTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ScourTheDesert
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            exile(target()),
            create_tokens_arriving(you(), &BIRD, Amount::Toughness(target()), Arrival::NONE),
        ]))])
    .card()
    .creating(&[&BIRD]);
