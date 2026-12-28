// Generated from the card store by `just card header`: notes go below the end marker.
//! Bebop, Skull & Crossbones {1}{B}
//! Legendary Creature — Boar Mutant, 2/1
//!
//! Partner with Rocksteady, Mutant Marauder (When this creature enters, target player may put
//! Rocksteady into their hand from their library, then shuffle.)
//! Deathtouch
//! Whenever Bebop deals combat damage to a player, you may draw X cards, where X is the number of
//! counters on Bebop. If you do, you lose X life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const COUNTERS: Amount = Amount::AllCounters(&Objects::This);

pub static CARD: CardDef = Printed::BebopSkullCrossbones
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Rocksteady, Mutant Marauder")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Rocksteady, Mutant Marauder"),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(
                you(),
                &Effect::Draw {
                    player: you(),
                    count: COUNTERS,
                },
            ),
            if_then(
                Condition::Did,
                &Effect::LoseLife {
                    player: you(),
                    amount: COUNTERS,
                },
            ),
        ])),
    ])
    .card();
