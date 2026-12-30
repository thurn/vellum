// Generated from the card store by `just card header`: notes go below the end marker.
//! Viconia, Drow Apostate {2}{B}
//! Legendary Creature — Elf Cleric, 2/3
//!
//! At the beginning of your upkeep, if there are four or more creature cards in your graveyard,
//! return a creature card at random from your graveyard to your hand.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViconiaDrowApostate
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&sequence(&[
                choose_at_random(cards_in(
                    Zone::Graveyard,
                    &you(),
                    Filter::Types(Types::CREATURE),
                )),
                return_to_hand(those()),
            ])),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VICONIA: &str = Card::ViconiaDrowApostate;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Viconia returns a creature card only with four or more in the graveyard")
            .battlefield(P0, &[VICONIA])
            .graveyard(P0, &[Prop::Vanilla; 3])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                stack(0),
                ME.has(Zone::Graveyard, Prop::Vanilla, 3),
            ]),
        Scenario::new("Viconia returns one of four creature cards at your upkeep")
            .battlefield(P0, &[VICONIA])
            .graveyard(P0, &[Prop::Vanilla; 4])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 3),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
    ];
}
