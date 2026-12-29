// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroic Sacrifice {1}{W}
//! Instant
//!
//! Choose target creature you control. Until end of turn, all damage that would be dealt to you and
//! creatures you control is dealt to the chosen creature instead (if it's still on the
//! battlefield). When that creature dies this turn, put its counters on up to one target creature
//! you control and draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_YOU_AND_CREATURES: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Both(
        Players::You,
        permanents(creature_you_control()),
    )),
    combat: None,
};

pub static CARD: CardDef = Printed::HeroicSacrifice
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&sequence(&[
                Effect::ReplaceDamage {
                    matching: &TO_YOU_AND_CREATURES,
                    rewrite: Rewrite::DealtTo(target()),
                    duration: Duration::EndOfTurn,
                },
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Any),
            )
            .until(Duration::EndOfTurn),
        )
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&sequence(&[
            put_counters_of(Objects::TriggeredOn, target()),
            draw(you(), 1),
        ])),
    ])
    .card();
