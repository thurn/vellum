// Generated from the card store by `just card header`: notes go below the end marker.
//! Paladin of Prahv {4}{W}{W}
//! Creature — Human Knight, 3/4
//!
//! Whenever this creature deals damage, you gain that much life.
//! Forecast — {1}{W}, Reveal this card from your hand: Whenever target creature deals damage this
//! turn, you gain that much life. (Activate only during your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GAIN_THAT_MUCH: Effect = Effect::GainLife {
    player: you(),
    amount: Amount::Carried,
};

pub static CARD: CardDef = Printed::PaladinOfPrahv
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&GAIN_THAT_MUCH),
        Ability::forecast(
            mana("{1}{W}"),
            &TargetSpec::creature(),
            &delay_with(2, target()),
        ),
        // The delayed ability that forecast creates (ability 2).
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
                    vellum_card::Dealing::Any,
                    vellum_card::DealtTo::Anything,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&GAIN_THAT_MUCH),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
