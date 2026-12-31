// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounce Chamber
//! Artifact — Attraction
//!
//! Visit — Return a creature you don't control with the lowest toughness among creatures you don't
//! control to its owner's hand. (If multiple creatures are tied, choose any one of them.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Filter = Filter::All(&[creature(), Filter::Not(&yours())]);

const LOWEST: Filter = Filter::All(&[
    THEIRS,
    Filter::stat(
        Stat::Toughness,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Least(Stat::Toughness, &permanents(THEIRS))),
    ),
]);

pub static CARD: CardDef = Printed::BounceChamber
    .abilities(&[visit(&sequence(&[
        choose(
            you(),
            permanents(LOWEST),
            Prompt::new(Purpose::Choose).most(1),
        ),
        return_to_hand(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAMBER: &str = Card::BounceChamber;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Bounce Chamber returns one of the tied lowest toughness creatures you don't control",
        )
        .battlefield(P0, &[CHAMBER, Prop::Vanilla])
        .battlefield(P1, &[Prop::Vanilla, Prop::Flier, Prop::GreenWhiteCreature])
        .visits(P0, 6)
        .actions(&[
            Resolve,
            ME.picks(Prop::Flier),
            THEM.has(Zone::Hand, Prop::Flier, 1),
            THEM.controls(Prop::Vanilla, 1),
            THEM.controls(Prop::GreenWhiteCreature, 1),
            ME.controls(Prop::Vanilla, 1),
        ]),
        Scenario::new("Bounce Chamber does nothing with no creature of an opponent")
            .battlefield(P0, &[CHAMBER, Prop::Vanilla])
            .visits(P0, 6)
            .actions(&[Resolve, ME.controls(Prop::Vanilla, 1)]),
    ];
}
