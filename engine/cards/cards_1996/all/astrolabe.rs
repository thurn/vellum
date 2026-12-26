// Generated from the card store by `just card header`: notes go below the end marker.
//! Astrolabe {3}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Add two mana of any one color. Draw a card at the beginning
//! of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread a768be08ae84, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Astrolabe
    .abilities(&[
        Ability::mana_then(
            Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            &sequence(&[add_mana(you(), ManaSet::any_color(2)), delay(1)]),
        ),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASTROLABE: &str = Card::Astrolabe;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Astrolabe makes the chosen color and draws at the next upkeep")
                .battlefield(P0, &[ASTROLABE, Card::Mountain])
                .hand(P0, &[Prop::Flier])
                .library(P0, &[Card::Island])
                .actions(&[
                    ME.activates(ASTROLABE, 0),
                    ME.chooses_color(Colors::WHITE),
                    ME.controls(ASTROLABE, 0),
                    advance_to(2, TurnStep::Draw),
                    ME.has(Zone::Hand, Card::Island, 1),
                ]),
        ];
}
