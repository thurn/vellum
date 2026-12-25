// Generated from the card store by `just card header`: notes go below the end marker.
//! Warehouse Tabby {B}
//! Creature — Cat, 1/1
//!
//! Whenever an enchantment you control is put into a graveyard from the battlefield, create a 1/1
//! black Rat creature token with "This token can't block."
//! {1}{B}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread fbefb674dd65, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Warehouse Tabby
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::WarehouseTabby
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &RAT, 1)),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&RAT]);
