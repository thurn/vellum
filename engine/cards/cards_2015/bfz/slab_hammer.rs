// Generated from the card store by `just card header`: notes go below the end marker.
//! Slab Hammer {2}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, you may return a land you control to its owner's hand. If
//! you do, the creature gets +2/+2 until end of turn.
//! Equip {2}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPPED_ATTACKS: Trigger =
    Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::AttachedTo);

pub static CARD: CardDef = Printed::SlabHammer
    .abilities(&[
        Ability::triggered(&EQUIPPED_ATTACKS).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::return_to_hand(Filter::Types(Types::LAND))]),
            ),
            if_then(
                Condition::Did,
                &modify(
                    Objects::TriggeredOn,
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
