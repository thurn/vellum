// Generated from the card store by `just card header`: notes go below the end marker.
//! Goro-Goro and Satoru {U}{B}{R}
//! Legendary Creature — Goblin Human, 3/4
//!
//! Whenever one or more creatures you control that entered this turn deal combat damage to a
//! player, create a 5/5 red Dragon Spirit creature token with flying.
//! {1}{R}: Creatures you control gain haste until end of turn.
// End of the generated card header.
// Provisional (unread 79a59baf9fa7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Goro-Goro and Satoru
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::EnteredThisTurn,
    ]),
    Players::EachPlayer,
);
static DRAGON_SPIRIT: CardDef = Token::DragonSpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GoroGoroAndSatoru
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &DRAGON_SPIRIT, 1)),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&DRAGON_SPIRIT]);
