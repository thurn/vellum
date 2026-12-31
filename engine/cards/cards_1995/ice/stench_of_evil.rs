// Generated from the card store by `just card header`: notes go below the end marker.
//! Stench of Evil {2}{B}{B}
//! Sorcery
//!
//! Destroy all Plains. For each land destroyed this way, Stench of Evil deals 1 damage to that
//! land's controller unless they pay {2}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StenchOfEvil
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Subtype(Subtype::Plains))),
        for_each_object(
            those(),
            &unless(
                &Effect::DealDamage {
                    to: Recipients::Players(controller_of(Objects::Each)),
                    amount: Amount::Fixed(1),
                },
                controller_of(Objects::Each),
                Cost::of(mana("{2}"), &[]),
            ),
        ),
    ]))])
    .card();
