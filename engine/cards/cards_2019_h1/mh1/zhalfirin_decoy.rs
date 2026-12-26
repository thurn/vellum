// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhalfirin Decoy {1}{W}
//! Creature — Human Soldier, 1/3
//!
//! {T}: Tap target creature. Activate only if you had a creature enter the battlefield under your
//! control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhalfirinDecoy
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))])
    .card();
