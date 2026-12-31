// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of the Light {W}{W}
//! Creature — Human Wizard, 1/2
//!
//! {W}, {T}: Choose target opponent who has more life than you do as you activate this ability. You
//! gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Who has more life than you do".
const MORE_LIFE: Condition = Condition::Compare(
    Amount::Life(Players::ThatPlayer),
    Comparison::MoreThan,
    Amount::Life(Players::You),
);

pub static CARD: CardDef = Printed::KeeperOfTheLight
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent().only_as_chosen(&MORE_LIFE))
            .effect(&gain_life(you(), 3))],
    )
    .card();
