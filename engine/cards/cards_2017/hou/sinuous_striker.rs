// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinuous Striker {2}{U}
//! Creature — Snake Warrior, 2/2
//!
//! {U}: This creature gets +1/-1 until end of turn.
//! Eternalize—{3}{U}{U}, Discard a card. ({3}{U}{U}, Discard a card, Exile this card from your
//! graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Snake Warrior with
//! no mana cost. Eternalize only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ETERNALIZE: [CostPart; 2] = [
    CostPart::discard(Filter::Any),
    CostPart::This(CostAction::Exile),
];

pub static CARD: CardDef = Printed::SinuousStriker
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::eternalize_cost(Cost::of(mana("{3}{U}{U}"), &ETERNALIZE), 0),
    ])
    .excepts(&[ETERNALIZED])
    .card();
