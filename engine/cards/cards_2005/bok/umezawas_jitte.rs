// Generated from the card store by `just card header`: notes go below the end marker.
//! Umezawa's Jitte {2}
//! Legendary Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage, put two charge counters on Umezawa's Jitte.
//! Remove a charge counter from Umezawa's Jitte: Choose one —
//! • Equipped creature gets +2/+2 until end of turn.
//! • Target creature gets -1/-1 until end of turn.
//! • You gain 2 life.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::UmezawasJitte
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Anything,
        ))
        .effect(&add_counters(this(), CounterKind::Charge, 2)),
        Ability::activated_modal(
            Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]),
            &Modal::choose_one(&[
                Mode::new(
                    &modify(
                        Objects::AttachedTo,
                        &[Modification::ModifyPt(2, 2)],
                        Duration::EndOfTurn,
                    ),
                    &[],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::ModifyPt(-1, -1)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::permanent(creature())],
                ),
                Mode::new(&gain_life(you(), 2), &[]),
            ]),
        ),
        Ability::equip(mana("{2}")),
    ])
    .card();
