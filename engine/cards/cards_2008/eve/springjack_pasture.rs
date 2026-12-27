// Generated from the card store by `just card header`: notes go below the end marker.
//! Springjack Pasture
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}: Create a 0/1 white Goat creature token.
//! {T}, Sacrifice X Goats: Add X mana of any one color. You gain X life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOAT: CardDef = Token::GoatToken.card();

pub static CARD: CardDef = Printed::SpringjackPasture
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &GOAT,
            1,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_x(Filter::Subtype(Subtype::Goat)),
        ]))
        .effect(&sequence(&[
            add_mana_of_one_color(you(), Amount::X),
            Effect::GainLife {
                player: you(),
                amount: Amount::X,
            },
        ])),
    ])
    .card()
    .creating(&[&GOAT]);
