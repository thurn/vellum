// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphere of Safety {4}{W}
//! Enchantment
//!
//! Creatures can't attack you or planeswalkers you control unless their controller pays {X} for
//! each of those creatures, where X is the number of enchantments you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TAX: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackCostWithPlaneswalkersBy(&Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])))),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::SphereOfSafety
    .abilities(&[Ability::rule_change(&TAX)])
    .card();
