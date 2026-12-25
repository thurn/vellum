// Generated from the card store by `just card header`: notes go below the end marker.
//! Scroll of Isildur {2}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Gain control of up to one target artifact for as long as you control this Saga. The Ring
//! tempts you.
//! II — Tap up to two target creatures. Put a stun counter on each of them.
//! III — Draw a card for each tapped creature target opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrollOfIsildur
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::Control],
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                ),
                ring_tempts(you()),
            ])),
        Ability::chapter(2)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::chapter(3)
            .target(&TargetSpec::opponent())
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents_controlled_by(
                    &target_player(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
                )),
            }),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
