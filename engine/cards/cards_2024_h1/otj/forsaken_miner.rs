// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsaken Miner {B}
//! Creature — Skeleton Rogue, 2/2
//!
//! This creature can't block.
//! Whenever you commit a crime, you may pay {B}. If you do, return this card from your graveyard to
//! the battlefield. (Targeting opponents, anything they control, and/or cards in their graveyards
//! is a crime.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForsakenMiner
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{B}")),
                if_then(if_you_do(), &return_to_battlefield(this())),
            ])),
    ])
    .card();
