// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Reaver {2}{B}
//! Creature — Beast, 6/5
//!
//! At the beginning of your end step, sacrifice each other creature you control.
//! Discard two cards, Sacrifice this creature: Choose target opponent. Return this creature to the
//! battlefield under that player's control at the beginning of their next upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_CREATURES: Filter = Filter::All(&[
    creature_you_control(),
    Filter::Not(&Filter::OneOf(&Objects::This)),
]);

pub static CARD: CardDef = Printed::PlagueReaver
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&sacrifice(permanents(OTHER_CREATURES))),
        Ability::activated(Cost::of_parts(&[
            CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    filter: Filter::Any,
                    other: false,
                    measure: Measure::Count(2),
                },
            ),
            CostPart::SACRIFICE,
        ]))
        .target(&TargetSpec::opponent())
        .effect(&delay_with_player(
            2,
            Objects::ThisIn(Zone::Graveyard),
            target_player(),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::ThatPlayer).next()).effect(
            &put_onto_battlefield(&onto_battlefield_under(
                carried_object(),
                Players::ThatPlayer,
            )),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it returns under the chosen opponent's control at their upkeep")
                .battlefield(P0, &[Card::PlagueReaver])
                .hand(P0, &[Card::Swamp, Card::Swamp])
                .library(P0, &[Card::Swamp; 4])
                .library(P1, &[Card::Forest; 4])
                .actions(&[
                    ME.activates(Card::PlagueReaver, 1),
                    Resolve,
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    THEM.controls(Card::PlagueReaver, 1),
                ]),
        ];
}
