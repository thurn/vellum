// Generated from the card store by `just card header`: notes go below the end marker.
//! Zealot il-Vec {2}{W}
//! Creature — Human Rebel, 1/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever this creature attacks and isn't blocked, you may have it deal 1 damage to target
//! creature. If you do, prevent all combat damage this creature would deal this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZealotIlVec
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may(
                you(),
                &damage_from(
                    this(),
                    &const { Recipients::Permanents(target()) },
                    Amount::Fixed(1),
                ),
            ),
            if_then(
                Condition::Did,
                &prevent_all_combat_damage(this(), PreventSide::By),
            ),
        ]))])
    .card();
