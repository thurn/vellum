// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead Before Sunrise {3}{R}
//! Instant
//!
//! Until end of turn, outlaw creatures you control get +1/+0 and gain "{T}: This creature deals
//! damage equal to its power to target creature." (Assassins, Mercenaries, Pirates, Rogues, and
//! Warlocks are outlaws.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadBeforeSunrise
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Assassin),
                Filter::Subtype(Subtype::Mercenary),
                Filter::Subtype(Subtype::Pirate),
                Filter::Subtype(Subtype::Rogue),
                Filter::Subtype(Subtype::Warlock),
            ]),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 0), Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Power(Objects::This),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
