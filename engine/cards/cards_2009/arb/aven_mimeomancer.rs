// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Mimeomancer {1}{W}{U}
//! Creature — Bird Wizard, 3/1
//!
//! Flying
//! At the beginning of your upkeep, you may put a feather counter on target creature. If you do,
//! that creature has base power and toughness 3/1 and has flying for as long as it has a feather
//! counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenMimeomancer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                may(you(), &add_counters(target(), CounterKind::Feather, 1)),
                if_then(
                    Condition::Did,
                    &modify(
                        target(),
                        &[
                            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(1)),
                            Modification::AddKeywords(Keywords::FLYING),
                        ],
                        Duration::WhileAffectedHas(CounterKind::Feather),
                    ),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
