// Generated from the card store by `just card header`: notes go below the end marker.
//! Void {3}{B}{R}
//! Sorcery
//!
//! Choose a number. Destroy all artifacts and creatures with mana value equal to that number. Then
//! target player reveals their hand and discards all nonland cards with mana value equal to the
//! number.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OF_THE_NUMBER: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::Equal,
    StatValue::Amount(&Amount::ChosenNumber),
);

pub static CARD: CardDef = Printed::Void
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Number { min: 0, max: 20 },
                among: None,
            },
            destroy(permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                OF_THE_NUMBER,
            ]))),
            reveal(hand_of(&target_player())),
            discard_cards(cards_in(
                Zone::Hand,
                &target_player(),
                Filter::All(&[Filter::Not(&Filter::Types(Types::LAND)), OF_THE_NUMBER]),
            )),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
