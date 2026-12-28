// Generated from the card store by `just card header`: notes go below the end marker.
//! Prehistoric Pet {W}
//! Creature — Dinosaur Ninja, 1/2
//!
//! This creature can't be blocked by creatures with greater power.
//! {1}{W}, {T}: Return another target creature you control to its owner's hand. Activate only
//! during your turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::PrehistoricPet
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::GreaterPower)),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .during_your_turn()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
