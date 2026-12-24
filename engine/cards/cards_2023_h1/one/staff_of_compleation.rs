// Generated from the card store by `just card header`: notes go below the end marker.
//! Staff of Compleation {3}
//! Artifact
//!
//! {T}, Pay 1 life: Destroy target permanent you own.
//! {T}, Pay 2 life: Add one mana of any color.
//! {T}, Pay 3 life: Proliferate.
//! {T}, Pay 4 life: Draw a card.
//! {5}: Untap this artifact.
// End of the generated card header.
// Provisional (unread 7438b8c5fccd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaffOfCompleation
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Owned(&Players::You),
            ))
            .effect(&destroy(target())),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(2)]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(3)]))
            .effect(&Effect::Proliferate),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(4)]))
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{5}"))).effect(&Effect::Untap(this())),
    ])
    .card();
