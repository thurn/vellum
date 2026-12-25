// Generated from the card store by `just card header`: notes go below the end marker.
//! Valiant Veteran {1}{W}
//! Creature — Kor Soldier, 2/2
//!
//! Other Soldiers you control get +1/+1.
//! {3}{W}{W}, Exile this card from your graveyard: Put a +1/+1 counter on each Soldier you control.
// End of the generated card header.
// Provisional (unread 402bf86a39b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValiantVeteran
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Soldier),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(
            mana("{3}{W}{W}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Soldier),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
