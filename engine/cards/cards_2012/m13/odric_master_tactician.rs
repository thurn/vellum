// Generated from the card store by `just card header`: notes go below the end marker.
//! Odric, Master Tactician {2}{W}{W}
//! Legendary Creature — Human Soldier, 3/4
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Whenever Odric and at least three other creatures attack, you choose which creatures block this
//! combat and how those creatures block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOU_CHOOSE: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::ChooseBlocks(Players::You),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::OdricMasterTactician
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::attacks_with(
        vellum_card::Subject::This,
        Declared::at_least(4),
        Players::You,
    ))
    .effect(&change_rule(&YOU_CHOOSE, Duration::EndOfCombat))])
    .card();
