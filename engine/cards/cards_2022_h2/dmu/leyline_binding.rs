// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline Binding {5}{W}
//! Enchantment
//!
//! Flash
//! Domain — This spell costs {1} less to cast for each basic land type among lands you control.
//! When this enchantment enters, exile target nonland permanent an opponent controls until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeylineBinding
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            )),
        ))
        .on_the_stack()
        .domain(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
