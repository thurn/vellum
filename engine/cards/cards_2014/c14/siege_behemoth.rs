// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege Behemoth {5}{G}{G}
//! Creature — Beast, 7/4
//!
//! Hexproof
//! As long as this creature is attacking, for each creature you control, you may have that creature
//! assign its combat damage as though it weren't blocked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "For each creature you control, you may have that creature assign its combat damage as though
/// it weren't blocked."
static AS_THOUGH_UNBLOCKED: RuleChange = assigns_combat_damage(
    permanents(creature_you_control()),
    Assigns::AsThoughUnblocked,
);

pub static CARD: CardDef = Printed::SiegeBehemoth
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::rule_change(&AS_THOUGH_UNBLOCKED)
        .only_if(&Condition::Is(this(), Filter::Attacking))])
    .card();
