// Generated from the card store by `just card header`: notes go below the end marker.
//! Wardscale Dragon {4}{W}{W}
//! Creature — Dragon, 4/4
//!
//! Flying
//! As long as this creature is attacking, defending player can't cast spells.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DEFENDER_CANT_CAST: RuleChange = RuleChange {
    players: Players::DefendingPlayer,
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

pub static CARD: CardDef = Printed::WardscaleDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&DEFENDER_CANT_CAST)
        .only_if(&Condition::Is(Objects::This, Filter::Attacking))])
    .card();
