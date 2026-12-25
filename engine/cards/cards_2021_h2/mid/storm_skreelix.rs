// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Skreelix {3}{U}{R}
//! Creature — Drake Horror, 2/4
//!
//! Flying
//! Instant and sorcery spells you cast cost {1} less to cast.
//! Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 109ad56cdbbc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::StormSkreelix
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                SpellCost::Less(1),
            )),
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            ),
        ])
        .card();
