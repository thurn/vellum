// Generated from the card store by `just card header`: notes go below the end marker.
//! A Good Day to Die {B}
//! Instant
//!
//! Target creature gets +2/+0 until end of turn. When that creature dies this turn, you draw a
//! card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AGoodDayToDie
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0)
        .says_you()
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
