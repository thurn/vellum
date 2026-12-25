// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Cry Goblin {1}{R}
//! Creature — Goblin, 2/2
//!
//! {1}{R}: Goblins you control get +1/+0 and gain haste until end of turn.
//! Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6
//! or greater this combat, create a 1/1 red Goblin creature token that's tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::BattleCryGoblin
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            permanents(Filter::All(&[Filter::Subtype(Subtype::Goblin), yours()])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
        pack_tactics(&create_attacking_tokens(you(), &GOBLIN, 1, each_opponent())),
    ])
    .card()
    .creating(&[&GOBLIN]);
