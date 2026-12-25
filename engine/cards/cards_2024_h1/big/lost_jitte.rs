// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost Jitte {1}
//! Legendary Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage, put a charge counter on Lost Jitte.
//! Remove a charge counter from Lost Jitte: Choose one —
//! • Untap target land.
//! • Target creature can't block this turn.
//! • Put a +1/+1 counter on equipped creature.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::LostJitte
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Anything,
        ))
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated_modal(
            Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]),
            &Modal::choose_one(&[
                Mode::new(&Effect::Untap(target()), &[TargetSpec::permanent(land())]),
                Mode::new(
                    &change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::Block(target()),
                            when: When::Never,
                        },
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::permanent(creature())],
                ),
                Mode::new(
                    &add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1),
                    &[],
                ),
            ]),
        ),
        Ability::equip(mana("{1}")),
    ])
    .card();
