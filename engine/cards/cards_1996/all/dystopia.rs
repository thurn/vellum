// Generated from the card store by `just card header`: notes go below the end marker.
//! Dystopia {1}{B}{B}
//! Enchantment
//!
//! Cumulative upkeep—Pay 1 life. (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of each player's upkeep, that player sacrifices a green or white permanent of
//! their choice.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dystopia
    .abilities(&[
        Ability::cumulative_upkeep(Cost::of_parts(&[CostPart::Life(1)])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sacrifice_chosen(
                that_player(),
                Filter::AnyOf(&[Filter::Colors(Colors::GREEN), Filter::Colors(Colors::WHITE)]),
                1,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the player whose upkeep it is sacrifices a green permanent")
                .battlefield(P0, &[Card::Dystopia])
                .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
                .actions(&[
                    advance_to(2, TurnStep::Draw),
                    THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                    THEM.controls(Prop::Vanilla, 1),
                ]),
        ];
}
