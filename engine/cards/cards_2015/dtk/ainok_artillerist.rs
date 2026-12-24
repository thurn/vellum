// Generated from the card store by `just card header`: notes go below the end marker.
//! Ainok Artillerist {2}{G}
//! Creature — Dog Archer, 4/1
//!
//! This creature has reach as long as it has a +1/+1 counter on it. (It can block creatures with
//! flying.)
// End of the generated card header.
// Provisional (unread 166f42ac0bfe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AinokArtillerist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(
            Objects::This,
            with_counter(CounterKind::PlusOne),
        )),
        modifications: &[Modification::AddKeywords(Keywords::REACH)],
    })])
    .card();
