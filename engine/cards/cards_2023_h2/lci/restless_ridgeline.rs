// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Ridgeline
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {G}.
//! {2}{R}{G}: This land becomes a 3/4 red and green Dinosaur creature until end of turn. It's still
//! a land.
//! Whenever this land attacks, another target attacking creature gets +2/+0 until end of turn.
//! Untap that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessRidgeline
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{2}{R}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(4)),
                Modification::SetColors(Colors::RED.union(Colors::GREEN)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Dinosaur),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                )
                .other(),
            )
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(target()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
