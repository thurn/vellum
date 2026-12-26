// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunscourge Champion {2}{W}
//! Creature — Human Wizard, 2/3
//!
//! When this creature enters, you gain life equal to its power.
//! Eternalize—{2}{W}{W}, Discard a card. ({2}{W}{W}, Discard a card, Exile this card from your
//! graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Human Wizard with
//! no mana cost. Eternalize only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ETERNALIZE: [CostPart; 2] = [
    CostPart::discard(Filter::Any),
    CostPart::This(CostAction::Exile),
];

pub static CARD: CardDef = Printed::SunscourgeChampion
    .abilities(&[
        when_enters(&Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::This),
        }),
        Ability::eternalize_cost(Cost::of(mana("{2}{W}{W}"), &ETERNALIZE), 0),
    ])
    .excepts(&[ETERNALIZED])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
