// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Grasp {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack you or planeswalkers you control.
//! Enchanted creature can't block creatures you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CANT_ATTACK_YOU: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackYouOrYourPlaneswalkers(Objects::AttachedTo),
    when: When::Never,
};
static CANT_BLOCK_YOURS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksOnly {
        blockers: Objects::AttachedTo,
        attackers: &Filter::Not(&Filter::Whose(&Players::You)),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::SpectralGrasp
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&CANT_ATTACK_YOU),
        Ability::rule_change(&CANT_BLOCK_YOURS),
    ])
    .card();
