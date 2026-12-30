// Generated from the card store by `just card header`: notes go below the end marker.
//! Thromok the Insatiable {3}{R}{G}
//! Legendary Creature — Hellion, 0/0
//!
//! Devour X, where X is the number of creatures devoured this way (As this creature enters, you may
//! sacrifice any number of creatures. It enters with X +1/+1 counters on it for each of those
//! creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThromokTheInsatiable
    .abilities(&[Ability::replacing(&Replacement::devour_that_many(
        &creature(),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THROMOK: &str = Card::ThromokTheInsatiable;

    const fn with(title: &'static str, creatures: &'static [&'static str]) -> Scenario {
        Scenario::new(title)
            .hand(P0, &[THROMOK])
            .battlefield(P0, creatures)
            .battlefield(P1, &[Prop::GreenCreature])
    }

    pub const SCENARIOS: &[Scenario] = &[
        with(
            "Thromok devours three creatures and enters with nine counters",
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Forest,
                Prop::Flier,
                Prop::Vanilla,
                Prop::GreenCreature,
            ],
        )
        .actions(&[
            ME.casts(THROMOK),
            Resolve,
            ME.picks_up_to(Prop::Flier),
            ME.picks_up_to(Prop::Vanilla),
            ME.picks_up_to(Prop::GreenCreature),
            ME.counters(THROMOK, CounterKind::PlusOne, 9),
            ME.pt(THROMOK, 9, 9),
            ME.has_cards(Zone::Graveyard, 3),
            THEM.controls(Prop::GreenCreature, 1),
        ]),
        with(
            "Thromok devours two of three creatures and enters with four counters",
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Forest,
                Prop::Flier,
                Prop::Vanilla,
                Prop::GreenCreature,
            ],
        )
        .actions(&[
            ME.casts(THROMOK),
            Resolve,
            ME.picks_up_to(Prop::Flier),
            ME.picks_up_to(Prop::Vanilla),
            ME.done_picking(),
            ME.pt(THROMOK, 4, 4),
            ME.controls(Prop::GreenCreature, 1),
        ]),
        with(
            "Thromok devours nothing and dies",
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Forest,
                Prop::Flier,
            ],
        )
        .actions(&[
            ME.casts(THROMOK),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Graveyard, THROMOK, 1),
            ME.controls(Prop::Flier, 1),
        ]),
    ];
}
