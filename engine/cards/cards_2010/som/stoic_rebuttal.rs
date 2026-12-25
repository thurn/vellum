// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoic Rebuttal {1}{U}{U}
//! Instant
//!
//! Metalcraft — This spell costs {1} less to cast if you control three or more artifacts.
//! Counter target spell.
// End of the generated card header.
// Provisional (unread 2a0a20dae6e3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoicRebuttal
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
