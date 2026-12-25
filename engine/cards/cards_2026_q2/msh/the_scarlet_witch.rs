// Generated from the card store by `just card header`: notes go below the end marker.
//! The Scarlet Witch {2}{R}
//! Legendary Creature — Mutant Warlock Hero, 2/3
//!
//! Instant and sorcery spells you cast with mana value 4 or greater cost {X} less to cast, where X
//! is The Scarlet Witch's power.
// End of the generated card header.
// Provisional (unread 06df8dc1aae0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheScarletWitch
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::All(&[
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            mana_value_at_least(4),
        ]),
        SpellCost::LessBy(&Amount::Power(Objects::This)),
    ))
    .where_x()])
    .card();
