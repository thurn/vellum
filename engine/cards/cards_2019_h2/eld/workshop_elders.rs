// Generated from the card store by `just card header`: notes go below the end marker.
//! Workshop Elders {6}{U}
//! Creature — Human Artificer, 4/4
//!
//! Artifact creatures you control have flying.
//! At the beginning of combat on your turn, you may have target noncreature artifact you control
//! become a 0/0 artifact creature. If you do, put four +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread ec2fab494379, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorkshopElders
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                may(
                    you(),
                    &modify(
                        target(),
                        &[
                            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                        ],
                        Duration::Indefinite,
                    ),
                ),
                if_then(
                    Condition::Did,
                    &add_counters(target(), CounterKind::PlusOne, 4),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
