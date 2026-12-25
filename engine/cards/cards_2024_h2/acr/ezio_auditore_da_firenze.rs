// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezio Auditore da Firenze {1}{B}
//! Legendary Creature — Human Assassin, 3/2
//!
//! Menace
//! Assassin spells you cast have freerunning {B}{B}. (You may cast a spell for its freerunning cost
//! if you dealt combat damage to a player this turn with an Assassin or commander.)
//! Whenever Ezio deals combat damage to a player, you may pay {W}{U}{B}{R}{G} if that player has 10
//! or less life. When you do, that player loses the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EzioAuditoreDaFirenze
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spells_have(
            Players::You,
            Filter::Subtype(Subtype::Assassin),
            CostKeyword::Freerunning,
            mana("{B}{B}"),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&if_then(
            Condition::Compare(
                Amount::Life(Players::ThatPlayer),
                Comparison::AtMost,
                Amount::Fixed(10),
            ),
            &sequence(&[
                may_pay(you(), mana("{W}{U}{B}{R}{G}")),
                reflexive(Condition::Did, 2),
            ]),
        )),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&lose_game(that_player())),
    ])
    .card();
