// Generated from the card store by `just card header`: notes go below the end marker.
//! The Nipton Lottery {2}{B}{R}
//! Sorcery
//!
//! Choose a creature at random. You gain control of that creature until end of turn. Untap it. It
//! gains haste until end of turn. Then destroy all other creatures.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES: Objects = permanents(creature());

pub static CARD: CardDef = Printed::TheNiptonLottery
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_at_random(CREATURES),
        modify(those(), &[Modification::Control], Duration::EndOfTurn),
        Effect::Untap(those()),
        modify(
            those(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
        destroy(except_those(&CREATURES)),
    ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])
        .joined(&[Join::Stop, Join::Stop, Join::Stop, Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LOTTERY: &str = Card::TheNiptonLottery;
    const LANDS: &[&str] = &[Card::Swamp, Card::Swamp, Card::Mountain, Card::Mountain];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Nipton Lottery takes, untaps and attacks with the only creature")
            .hand(P0, &[LOTTERY])
            .battlefield(P0, LANDS)
            .permanents(P1, &[Permanent::new(Prop::Vanilla).tapped()])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(LOTTERY),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.tapped(Prop::Vanilla, 0),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                // The next question is the other player's, on their own turn.
                THEM.life(18),
                ME.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // The creatures are alike, so the outcome is the same whichever is chosen.
        Scenario::new("The Nipton Lottery leaves one creature of three, under your control")
            .hand(P0, &[LOTTERY])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Prop::Vanilla; 3])
            .actions(&[
                ME.casts(LOTTERY),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Vanilla, 0),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 2),
            ]),
        Scenario::new("The Nipton Lottery does nothing with no creature to choose")
            .hand(P0, &[LOTTERY])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(LOTTERY),
                Resolve,
                stack(0),
                ME.controls(Card::Swamp, 2),
                ME.controls(Card::Mountain, 2),
                ME.has(Zone::Graveyard, LOTTERY, 1),
            ]),
    ];
}
