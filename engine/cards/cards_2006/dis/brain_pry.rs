// Generated from the card store by `just card header`: notes go below the end marker.
//! Brain Pry {1}{B}
//! Sorcery
//!
//! Choose a nonland card name. Target player reveals their hand. That player discards a card with
//! that name. If they can't, you draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND: Filter = nonland();

pub static CARD: CardDef = Printed::BrainPry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_name_among(you(), &NONLAND),
            reveal(hand_of(&target_player())),
            choose_cards_among(
                target_player(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Chosen(ChosenKind::CardName),
                ),
                1,
            ),
            discard_cards(those()),
            if_then(Condition::Not(&Condition::Did), &draw(you(), 1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRY: &str = Card::BrainPry;
    const SWAMP: &str = Card::Swamp;
    const ISLAND: &str = Card::Island;
    const NAMED: &str = Prop::Vanilla;

    /// P0 casts Brain Pry at P1 and names a card.
    const fn pry(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[SWAMP, SWAMP])
            .hand(P0, &[PRY])
            // The named card is in the game, under the one the caster draws.
            .library(P0, &[ISLAND, NAMED])
    }

    pub const SCENARIOS: &[Scenario] = &[
        pry("a hand with no card of the name discards nothing and the caster draws")
            .hand(P1, &[ISLAND])
            .actions(&[
                ME.casts(PRY),
                ME.targets_player(THEM),
                Resolve,
                ME.names(NAMED),
                THEM.has(Zone::Hand, ISLAND, 1),
                ME.has(Zone::Hand, ISLAND, 1),
            ]),
        pry("one of two cards with the name is discarded and nobody draws")
            .hand(P1, &[NAMED, NAMED])
            .actions(&[
                ME.casts(PRY),
                ME.targets_player(THEM),
                Resolve,
                ME.names(NAMED),
                THEM.has(Zone::Graveyard, NAMED, 1),
                THEM.has(Zone::Hand, NAMED, 1),
                ME.has(Zone::Hand, ISLAND, 0),
            ]),
    ];
}
