// Generated from the card store by `just card header`: notes go below the end marker.
//! Staff of Domination {3}
//! Artifact
//!
//! {1}: Untap this artifact.
//! {2}, {T}: You gain 1 life.
//! {3}, {T}: Untap target creature.
//! {4}, {T}: Tap target creature.
//! {5}, {T}: Draw a card.
// End of the generated card header.
// Provisional (unread 1eb0272c429d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaffOfDomination
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&Effect::Untap(this())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
    ])
    .card();
