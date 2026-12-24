// Generated from the card store by `just card header`: notes go below the end marker.
//! Roku's Mastery {X}{R}{R}
//! Instant
//!
//! Roku's Mastery deals X damage to target creature. If X is 4 or more, scry 2. (Look at the top
//! two cards of your library, then put any number of them on the bottom and the rest on top in any
//! order.)
// End of the generated card header.
// Provisional (unread fecfccbaf9e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RokusMastery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            },
            if_then(
                Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(4)),
                &scry(you(), 2),
            ),
        ]))])
    .card();
