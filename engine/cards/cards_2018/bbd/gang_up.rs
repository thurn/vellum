// Generated from the card store by `just card header`: notes go below the end marker.
//! Gang Up {X}{B}
//! Instant
//!
//! Assist (Another player can pay up to {X} of this spell's cost. You choose the value of X.)
//! Destroy target creature with power X or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GangUp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(Stat::Power, Comparison::AtMost, StatValue::X),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GANG: &str = Card::GangUp;
    const SWAMP: &str = Card::Swamp;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("another player pays all of the X of Gang Up, which its caster chose")
                .hand(P0, &[GANG])
                .battlefield(P0, &[SWAMP])
                .battlefield(P1, &[ISLAND, ISLAND, Prop::Vanilla, Prop::GreenCreature])
                .actions(&[
                    ME.casts(GANG),
                    ME.targets(Prop::Vanilla),
                    THEM.chooses_number(2),
                    Resolve,
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    THEM.tapped(ISLAND, 2),
                ]),
        ];
}
