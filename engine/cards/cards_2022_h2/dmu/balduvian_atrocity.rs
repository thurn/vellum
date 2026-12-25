// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Atrocity {2}{B}
//! Creature — Phyrexian Berserker, 2/3
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! Menace
//! When this creature enters, if it was kicked, return target creature card with mana value 3 or
//! less from your graveyard to the battlefield. It gains haste. Sacrifice it at the beginning of
//! the next end step.
// End of the generated card header.
// Provisional (unread c4dee33534f9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalduvianAtrocity
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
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
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
