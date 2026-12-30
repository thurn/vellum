// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Hunter {3}{B}
//! Creature — Human Assassin, 1/1
//!
//! {B}, {T}: Tap target creature. This creature deals damage equal to its power to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbyssalHunter
    .abilities(
        &[Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::DealDamageFrom {
                    from: this(),
                    to: &Recipients::Permanents(target()),
                    amount: Amount::Power(this()),
                },
            ]))],
    )
    .card();
