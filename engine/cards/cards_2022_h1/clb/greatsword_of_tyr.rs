// Generated from the card store by `just card header`: notes go below the end marker.
//! Greatsword of Tyr {1}{W}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, put a +1/+1 counter on it and tap up to one target creature
//! defending player controls.
//! Equip {W} ({W}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 078f57f6db68, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatswordOfTyr
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&sequence(&[
            add_counters(that_card(), CounterKind::PlusOne, 1),
            Effect::Tap(target()),
        ])),
        Ability::equip(mana("{W}")),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
