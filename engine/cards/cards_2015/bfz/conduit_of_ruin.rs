// Generated from the card store by `just card header`: notes go below the end marker.
//! Conduit of Ruin {6}
//! Creature — Eldrazi, 5/5
//!
//! When you cast this spell, you may search your library for a colorless creature card with mana
//! value 7 or greater, reveal it, then shuffle and put that card on top.
//! The first creature spell you cast each turn costs {2} less to cast.
// End of the generated card header.
// Provisional (unread 93c1856f8eac, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConduitOfRuin
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&may(
                you(),
                &search(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colorless,
                        mana_value_at_least(7),
                    ]),
                    Found::RevealOnTopAfterShuffle,
                ),
            )),
        Ability::rule_change(&RuleChange::nth_spell_costs(
            1,
            Players::You,
            Filter::Types(Types::CREATURE),
            SpellCost::Less(2),
        )),
    ])
    .card();
