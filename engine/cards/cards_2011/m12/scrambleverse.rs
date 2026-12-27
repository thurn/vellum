// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrambleverse {6}{R}{R}
//! Sorcery
//!
//! For each nonland permanent, choose a player at random. Then each player gains control of each
//! permanent for which they were chosen. Untap those permanents.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::Scrambleverse
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::ControlAtRandom(permanents(NONLAND))),
        Effect::Untap(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCRAMBLE: &str = Card::Scrambleverse;

    const MOUNTAINS_AND_BEARS: [&str; 9] = {
        let mut cards = [Card::Mountain; 9];
        cards[8] = Card::GrizzlyBears;
        cards
    };

    /// Eight Mountains and 36 creatures.
    const CROWD: [&str; 44] = {
        let mut cards = [Card::GrizzlyBears; 44];
        let mut at = 0;
        while at < 8 {
            cards[at] = Card::Mountain;
            at += 1;
        }
        cards
    };

    pub const SCENARIOS: &[Scenario] = &[
        // These two dice give both permanents to the second player: the Bears change hands, and
        // the tapped Giant stays with its controller, untapped.
        Scenario::new("Scrambleverse hands out each nonland permanent and untaps it")
            .rolls(&[1, 1])
            .battlefield(P0, &MOUNTAINS_AND_BEARS)
            .hand(P0, &[SCRAMBLE])
            .permanents(P1, &[Permanent::new(Card::HillGiant).tapped()])
            .actions(&[
                ME.casts(SCRAMBLE),
                Resolve,
                THEM.controls(Card::GrizzlyBears, 1),
                THEM.controls(Card::HillGiant, 1),
                THEM.tapped(Card::HillGiant, 0),
                ME.controls(Card::Mountain, 8),
            ]),
        // More permanents than a resolution can record random outcomes for.
        Scenario::new("Scrambleverse resolves over a crowded battlefield")
            .battlefield(P0, &CROWD)
            .hand(P0, &[SCRAMBLE])
            .actions(&[
                ME.casts(SCRAMBLE),
                Resolve,
                ME.has(Zone::Graveyard, SCRAMBLE, 1),
            ]),
    ];
}
