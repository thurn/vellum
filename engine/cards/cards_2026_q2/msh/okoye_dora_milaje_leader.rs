// Generated from the card store by `just card header`: notes go below the end marker.
//! Okoye, Dora Milaje Leader {3}{W}
//! Legendary Creature — Human Warrior Hero, 3/2
//!
//! When Okoye enters, create two 1/1 white Soldier creature tokens.
//! Attacking creature tokens you control have first strike.
// End of the generated card header.
// Provisional (unread 2f98a09d48a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Okoye, Dora Milaje Leader
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::OkoyeDoraMilajeLeader
    .abilities(&[
        when_enters(&create_tokens(you(), &SOLDIER, 2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .card()
    .creating(&[&SOLDIER]);
