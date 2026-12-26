// Generated from the card store by `just card header`: notes go below the end marker.
//! Plumb the Forbidden {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, you may sacrifice one or more creatures. When you do,
//! copy this spell for each creature sacrificed this way.
//! You draw a card and lose 1 life.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlumbTheForbidden
    .abilities(&[
        Ability::replicate(),
        Ability::spell().effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .casting(&[CastingOption::OptionalSacrificeMany { filter: creature() }])
    .wordings(&[Wording::of(1).says_you_at(&[0]).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLUMB: &str = Card::PlumbTheForbidden;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Plumb the Forbidden is copied for each creature sacrificed")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::Flier, Prop::Vanilla])
            .hand(P0, &[PLUMB])
            .library(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                ME.casts(PLUMB),
                ME.picks_up_to(Prop::Flier),
                ME.picks_up_to(Prop::Vanilla),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::Island, 3),
                ME.life(17),
                ME.has(Zone::Graveyard, PLUMB, 1),
            ]),
        Scenario::new("Plumb the Forbidden with no creature sacrificed is not copied")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::Flier])
            .hand(P0, &[PLUMB])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(PLUMB),
                ME.done_picking(),
                Resolve,
                ME.controls(Prop::Flier, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.life(19),
            ]),
    ];
}
