// Generated from the card store by `just card header`: notes go below the end marker.
//! Whipcorder {W}{W}
//! Creature — Human Soldier Rebel, 2/2
//!
//! {W}, {T}: Tap target creature.
//! Morph {W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Provisional (unread 11275dd54ddb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whipcorder
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .casting(&[CastingOption::Morph(Cost::mana(mana("{W}")))])
    .card();
