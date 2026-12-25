// Generated from the card store by `just card header`: notes go below the end marker.
//! Apprentice Necromancer {1}{B}
//! Creature — Zombie Wizard, 1/1
//!
//! {B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the
//! battlefield. That creature gains haste. At the beginning of the next end step, sacrifice it.
// End of the generated card header.
// Provisional (unread 4bd99c9366ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApprenticeNecromancer
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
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
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
