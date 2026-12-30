// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Dragon {1}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying, haste
//! This creature attacks each combat if able.
//! At the beginning of combat on your turn, each player rolls a d20. If one or more opponents had
//! the highest result, this creature can't attack those players or planeswalkers they control this
//! combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKS_IF_ABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(this()),
    when: When::AsUsual,
};
static CANT_ATTACK_THEM: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackPlayersOrPlaneswalkers(this(), Players::HighestRollers),
    when: When::Never,
};

pub static CARD: CardDef = Printed::ChaosDragon
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::rule_change(&ATTACKS_IF_ABLE),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &Effect::each_rolls_d(
                Players::EachPlayer,
                20,
                &[change_rule(&CANT_ATTACK_THEM, Duration::EndOfCombat)],
            ),
        ),
    ])
    .card();
