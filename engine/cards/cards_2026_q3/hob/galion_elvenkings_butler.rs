// Generated from the card store by `just card header`: notes go below the end marker.
//! Galion, Elvenking's Butler {2}{G}{G}
//! Legendary Creature — Elf Advisor, 4/4
//!
//! Whenever Galion attacks, choose up to one other target creature you control. Its base power and
//! toughness become equal to Galion's power and toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalionElvenkingsButler
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::SetBasePt(
                &Amount::Power(Objects::This),
                &Amount::Toughness(Objects::This),
            )],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
