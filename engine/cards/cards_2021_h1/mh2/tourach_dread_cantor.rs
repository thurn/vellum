// Generated from the card store by `just card header`: notes go below the end marker.
//! Tourach, Dread Cantor {1}{B}
//! Legendary Creature — Human Cleric, 2/1
//!
//! Kicker {B}{B} (You may pay an additional {B}{B} as you cast this spell.)
//! Protection from white
//! Whenever an opponent discards a card, put a +1/+1 counter on Tourach.
//! When Tourach enters, if it was kicked, target opponent discards two cards at random.
// End of the generated card header.
// Provisional (unread 3d260ece97f9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TourachDreadCantor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        Ability::triggered(&Trigger::discards(each_opponent())).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .target(&TargetSpec::opponent())
            .effect(&discard_at_random(target_player(), Amount::Fixed(2))),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{B}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
