// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounty Board {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {1}, {T}: Put a bounty counter on target creature. Activate only as a sorcery.
//! Whenever a creature with a bounty counter on it dies, each of its controller's opponents draws a
//! card and gains 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOUNTY_CREATURE: Filter = Filter::All(&[creature(), with_counter(CounterKind::Bounty)]);

pub static CARD: CardDef = Printed::BountyBoard
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::Bounty, 1)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::A(BOUNTY_CREATURE),
        ))
        .effect(&sequence(&[
            draw(opponents_of_controller(Objects::TriggeredOn), 1),
            gain_life(opponents_of_controller(Objects::TriggeredOn), 2),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card();
