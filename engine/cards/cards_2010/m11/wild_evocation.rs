// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Evocation {5}{R}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player reveals a card at random from their hand.
//! If it's a land card, the player puts it onto the battlefield. Otherwise, the player casts it
//! without paying its mana cost if able.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildEvocation
    .abilities(&[Ability::triggered(
        &const { Trigger::step(TurnStep::Upkeep, Players::EachPlayer) },
    )
    .effect(&sequence(&[
        choose_at_random(hand_of(&that_player())),
        reveal(those()),
        if_else(
            Condition::Is(those(), Filter::Types(Types::LAND)),
            &put_onto_battlefield(&onto_battlefield_under(those(), that_player())),
            &cast_if_able_free(that_player(), those()),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EVOCATION: &str = Card::WildEvocation;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("In the other player's upkeep they cast the creature card they revealed")
            .at(1, P0, TurnStep::End)
            .battlefield(P0, &[EVOCATION])
            .hand(P1, &[BEARS])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                Resolve,
                THEM.controls(BEARS, 1),
                THEM.has(Zone::Hand, BEARS, 0),
            ]),
        Scenario::new(
            "A land card revealed enters under the control of the player who revealed it",
        )
        .at(1, P0, TurnStep::End)
        .battlefield(P0, &[EVOCATION])
        .hand(P1, &[Card::Forest])
        .library(P1, &[Card::Island; 4])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            THEM.controls(Card::Forest, 1),
            ME.controls(Card::Forest, 0),
        ]),
    ];
}
