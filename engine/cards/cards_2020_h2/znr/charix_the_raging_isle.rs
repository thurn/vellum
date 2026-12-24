// Generated from the card store by `just card header`: notes go below the end marker.
//! Charix, the Raging Isle {2}{U}{U}
//! Legendary Creature — Leviathan Crab, 0/17
//!
//! Spells your opponents cast that target Charix cost {2} more to cast.
//! {3}: Charix gets +X/-X until end of turn, where X is the number of Islands you control.
// End of the generated card header.
// Provisional (unread a8cfabdc4359, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharixTheRagingIsle
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            targets_this(),
            SpellCost::More(2),
        )),
        Ability::activated(Cost::mana(mana("{3}")))
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::You),
                    ]))),
                    PtSigns::PlusMinus,
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
