// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigiled Contender {3}{W}
//! Creature — Human Warrior, 3/3
//!
//! This creature has lifelink as long as it has a +1/+1 counter on it. (Damage dealt by this
//! creature also causes you to gain that much life.)
// End of the generated card header.
// Provisional (unread a45710a712db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigiledContender
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(
            Objects::This,
            with_counter(CounterKind::PlusOne),
        )),
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();
