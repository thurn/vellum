// Generated from the card store by `just card header`: notes go below the end marker.
//! Petradon {6}{R}{R}
//! Creature — Nightmare Beast, 5/6
//!
//! When this creature enters, exile two target lands.
//! When this creature leaves the battlefield, return the exiled cards to the battlefield under
//! their owners' control.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Petradon
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
