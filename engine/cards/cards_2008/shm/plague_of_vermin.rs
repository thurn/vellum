// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague of Vermin {6}{B}
//! Sorcery
//!
//! Starting with you, each player may pay any amount of life. Repeat this process until no one pays
//! life. Each player creates a 1/1 black Rat creature token for each 1 life they paid this way.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Plague of Vermin
static RAT: CardDef = Token::RatToken.card();

pub static CARD: CardDef = Printed::PlagueOfVermin
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&pay_life_in_turns(each_player())),
        for_each_player(
            each_player(),
            &create_tokens_arriving(
                that_player(),
                &RAT,
                Amount::LifePaidThisWayBy(Players::ThatPlayer),
                Arrival::NONE,
            ),
        ),
    ]))])
    .card()
    .creating(&[&RAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each player gets a Rat for each life they paid over every round")
                .battlefield(P0, &[Card::Swamp; 7])
                .hand(P0, &[Card::PlagueOfVermin])
                .actions(&[
                    ME.casts(Card::PlagueOfVermin),
                    Resolve,
                    ME.chooses_number(2),
                    THEM.chooses_number(0),
                    // They paid nothing in the first round and may still pay in the second.
                    ME.chooses_number(1),
                    THEM.chooses_number(4),
                    ME.chooses_number(0),
                    THEM.chooses_number(0),
                    ME.life(17),
                    THEM.life(16),
                    ME.controls("Rat Token", 3),
                    THEM.controls("Rat Token", 4),
                ]),
        ];
}
