// Generated from the card store by `just card header`: notes go below the end marker.
//! Spoils of War {X}{B}
//! Sorcery
//!
//! X is the number of artifact and/or creature cards in an opponent's graveyard as you cast this
//! spell.
//! Distribute X +1/+1 counters among any number of target creatures.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{DividedTotal, SpecIx};

/// "The number of artifact and/or creature cards in an opponent's graveyard."
const CARDS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::ChosenForCost,
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
));

pub static CARD: CardDef = Printed::SpoilsOfWar
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_x_is(&CARDS)).on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::up_to_x(TargetKind::Permanent, creature()))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::X,
                },
            }),
    ])
    .card();
