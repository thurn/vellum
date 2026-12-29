// Generated from the card store by `just card header`: notes go below the end marker.
//! Nogi, Draco-Zealot {1}{R}{R}
//! Legendary Creature — Kobold Shaman, 3/3
//!
//! Dragon spells you cast cost {1} less to cast.
//! Whenever Nogi attacks, if you control three or more Dragons, until end of turn, Nogi becomes a
//! Dragon with base power and toughness 5/5 and gains flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NogiDracoZealot
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Dragon),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Dragon),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Dragon),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
