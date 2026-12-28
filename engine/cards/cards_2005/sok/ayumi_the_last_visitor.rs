// Generated from the card store by `just card header`: notes go below the end marker.
//! Ayumi, the Last Visitor {3}{G}{G}
//! Legendary Creature — Spirit, 7/3
//!
//! Legendary landwalk (This creature can't be blocked as long as defending player controls a
//! legendary land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Legendary landwalk.
const LEGENDARY_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::LEGENDARY),
]);

pub static CARD: CardDef = Printed::AyumiTheLastVisitor
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::DefendingPlayerControls(&LEGENDARY_LAND),
    ))])
    .card();
