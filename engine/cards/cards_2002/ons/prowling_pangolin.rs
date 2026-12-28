// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowling Pangolin {3}{B}{B}
//! Creature — Pangolin Beast, 6/5
//!
//! When this creature enters, any player may sacrifice two creatures of their choice. If a player
//! does, sacrifice this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Only a player who controls two creatures can choose to sacrifice two (CR 608.2d).
const ABLE: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(2),
    ),
);

pub static CARD: CardDef = Printed::ProwlingPangolin
    .abilities(&[when_enters(&first_willing(
        ABLE,
        &sequence(&[
            sacrifice_chosen(that_player(), creature(), 2),
            // A player whom something stops from sacrificing them didn't (CR 101.2).
            if_then(
                Condition::Compare(Amount::ThatMany, Comparison::AtLeast, Amount::Fixed(2)),
                &sacrifice(this()),
            ),
        ]),
        &sequence(&[]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PANGOLIN: &str = Card::ProwlingPangolin;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Prowling Pangolin is sacrificed when a player sacrifices two creatures")
            .battlefield(P0, &[Card::Swamp; 5])
            .battlefield(P1, &[Prop::Vanilla, Prop::Vanilla])
            .hand(P0, &[PANGOLIN])
            .actions(&[
                ME.casts(PANGOLIN),
                Resolve,
                Resolve,
                THEM.yes(),
                ME.controls(PANGOLIN, 0),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("Prowling Pangolin stays when Tajuru Preserver stops the sacrifice")
            .interaction(&[Card::TajuruPreserver])
            .battlefield(P0, &[Card::Swamp; 5])
            .battlefield(P1, &[Card::TajuruPreserver, Prop::Vanilla])
            .hand(P0, &[PANGOLIN])
            .actions(&[
                ME.casts(PANGOLIN),
                Resolve,
                Resolve,
                THEM.yes(),
                ME.controls(PANGOLIN, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
