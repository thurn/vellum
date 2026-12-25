// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuan-Ti Malison {1}{U}
//! Creature — Snake Rogue, 2/1
//!
//! This creature can't be blocked as long as it's attacking alone.
//! Whenever this creature deals combat damage to a player, venture into the dungeon. (Enter the
//! first room or advance to the next room.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::YuanTiMalison
    .abilities(&[
        Ability::rule_change(&UNBLOCKABLE).only_if(&Condition::AttackingAlone(this())),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&venture(you())),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
