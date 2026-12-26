// Generated from the card store by `just card header`: notes go below the end marker.
//! Security Detail {3}{W}
//! Enchantment
//!
//! {W}{W}: Create a 1/1 white Soldier creature token. Activate only if you control no creatures and
//! only once each turn.
// End of the generated card header.
// Provisional (unread 30d3f9d35edd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Security Detail
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::SecurityDetail
    .abilities(&[Ability::activated(Cost::mana(mana("{W}{W}")))
        .once_each_turn()
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&create_tokens(you(), &SOLDIER, 1))])
    .card()
    .creating(&[&SOLDIER]);
