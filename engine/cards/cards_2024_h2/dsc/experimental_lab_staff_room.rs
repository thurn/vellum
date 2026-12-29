// Generated from the card store by `just card header`: notes go below the end marker.
//! Experimental Lab {3}{G}
//! Enchantment — Room
//!
//! When you unlock this door, manifest dread, then put two +1/+1 counters and a trample counter on
//! that creature.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Staff Room {2}{G}
//! Enchantment — Room
//!
//! Whenever a creature you control deals combat damage to a player, turn that creature face up or
//! put a +1/+1 counter on it.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::ExperimentalLabStaffRoom,
    &halves(
        Printed::ExperimentalLab
            .abilities(&[when_unlocked(&sequence(&[
                manifest_dread(you()),
                add_counter_kinds(
                    those(),
                    &[(CounterKind::PlusOne, 2), (CounterKind::Trample, 1)],
                ),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])]),
        Printed::StaffRoom.abilities(&[Ability::triggered(&Trigger::deals_damage(
            vellum_card::Subject::A(creature_you_control()),
            vellum_card::Dealing::Combat,
            vellum_card::DealtTo::Player,
        ))
        .effect(&Effect::OneOf(&[
            turn_face_up(Objects::TriggeredOn),
            add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
        ]))]),
    ),
));
