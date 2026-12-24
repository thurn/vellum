// Generated from the card store by `just card header`: notes go below the end marker.
//! Officious Interrogation {W}{U}
//! Instant
//!
//! This spell costs {W}{U} more to cast for each target beyond the first.
//! Choose any number of target players. Investigate X times, where X is the total number of
//! creatures those players control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate_times};

/// "The total number of creatures those players control". With no targets it is zero.
static THEIR_CREATURES: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &target_player(),
    filter: creature(),
});

static INVESTIGATE: KeywordEffect = investigate_times(&THEIR_CREATURES);

pub static CARD: CardDef = Printed::OfficiousInterrogation
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{W}{U}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::up_to(u8::MAX, TargetKind::Player, Filter::Any))
            .effect(&Effect::Keyword(&INVESTIGATE)),
    ])
    .card()
    .creating(&[&CLUE]);
