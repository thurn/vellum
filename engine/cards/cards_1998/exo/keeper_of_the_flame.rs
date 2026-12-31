// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of the Flame {R}{R}
//! Creature — Human Wizard, 1/2
//!
//! {R}, {T}: Choose target opponent who has more life than you do as you activate this ability.
//! This creature deals 2 damage to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Who has more life than you do".
const MORE_LIFE: Condition = Condition::Compare(
    Amount::Life(Players::ThatPlayer),
    Comparison::MoreThan,
    Amount::Life(Players::You),
);

pub static CARD: CardDef = Printed::KeeperOfTheFlame
    .abilities(
        &[Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent().only_as_chosen(&MORE_LIFE))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Fixed(2),
            })],
    )
    .card();
