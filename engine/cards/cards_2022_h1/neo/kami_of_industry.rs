// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Industry {4}{R}
//! Creature — Spirit, 3/6
//!
//! When this creature enters, return target artifact card with mana value 3 or less from your
//! graveyard to the battlefield. It gains haste. Sacrifice it at the beginning of the next end
//! step.
// End of the generated card header.
// Provisional (unread 0913fde36fc0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfIndustry
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
