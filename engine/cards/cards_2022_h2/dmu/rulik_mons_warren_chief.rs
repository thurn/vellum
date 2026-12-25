// Generated from the card store by `just card header`: notes go below the end marker.
//! Rulik Mons, Warren Chief {1}{R}{G}{G}
//! Legendary Creature — Goblin, 3/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever Rulik Mons attacks, look at the top card of your library. If it's a land card, you may
//! put it onto the battlefield tapped. If you didn't put a card onto the battlefield this way,
//! create a 1/1 red Goblin creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rulik Mons, Warren Chief
static GOBLIN: CardDef = Token::GoblinToken.card();

static LAND: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Types(Types::LAND),
    to: PutTo::Battlefield { tapped: true },
    different: None,
};

pub static CARD: CardDef = Printed::RulikMonsWarrenChief
    .keywords(Keywords::MENACE)
    .abilities(&[whenever_attacks(&sequence(&[
        dig_choose(you(), 1, &LAND, LibraryRest::Top),
        if_then(
            Condition::Not(&Condition::Did),
            &create_tokens(you(), &GOBLIN, 1),
        ),
    ]))])
    .card()
    .creating(&[&GOBLIN]);
