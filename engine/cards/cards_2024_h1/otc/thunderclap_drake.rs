// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderclap Drake {1}{U}
//! Creature — Drake, 2/1
//!
//! Flying
//! Instant and sorcery spells you cast cost {1} less to cast.
//! {2}{U}, Sacrifice this creature: When you next cast an instant or sorcery spell this turn, copy
//! it for each time you've cast your commander from the command zone this game. You may choose new
//! targets for the copies.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NEXT_SPELL: Trigger = Trigger::casts(you(), instant_or_sorcery()).next_this_turn();

pub static CARD: CardDef = Printed::ThunderclapDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::SACRIFICE])).effect(&delay(2)),
        Ability::triggered(&NEXT_SPELL).effect(&copy_spell_times(
            Objects::TriggeredOn,
            Amount::CommanderCasts(you()),
        )),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
