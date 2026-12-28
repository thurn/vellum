// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Extortion {B}{B}{B}{B}
//! Sorcery
//!
//! When you cast this spell, any player may pay half their life, rounded up. If a player does,
//! counter Temporal Extortion.
//! Take an extra turn after this one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HALF: Amount = Amount::Half {
    of: &Amount::Life(Players::ThatPlayer),
    round_up: true,
};

pub static CARD: CardDef = Printed::TemporalExtortion
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&for_each_player(
                each_player(),
                &sequence(&[
                    may_pay_cost(that_player(), Cost::part(&CostPart::LifeFor(&HALF))),
                    if_then(Condition::Did, &counter(this())),
                ]),
            )),
        Ability::spell().effect(&extra_turn(you())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EXTORTION: &str = "Temporal Extortion";

    pub const SCENARIOS: &[Scenario] = &[
        // Each player pays half of their own life, rounded up.
        Scenario::new("Temporal Extortion: each opponent pays half their own life")
            .seats(3)
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[EXTORTION])
            .life(P2, 15)
            .actions(&[
                ME.casts(EXTORTION),
                Resolve,
                ME.no(),
                THEM.yes(),
                Player(P2).yes(),
                THEM.life(10),
                Player(P2).life(7),
                ME.life(20),
                ME.has_cards(Zone::Graveyard, 1),
            ]),
    ];
}
