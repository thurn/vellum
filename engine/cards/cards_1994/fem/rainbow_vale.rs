// Generated from the card store by `just card header`: notes go below the end marker.
//! Rainbow Vale
//! Land
//!
//! {T}: Add one mana of any color. An opponent gains control of this land at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainbowVale
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::any_color(1)),
                delay_with(1, this()),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                choose_value(you(), ChosenKind::Opponent),
                modify(
                    carried_object(),
                    &[Modification::ControlBy(&Players::Chosen)],
                    Duration::Indefinite,
                ),
            ]),
        ),
    ])
    .card();
