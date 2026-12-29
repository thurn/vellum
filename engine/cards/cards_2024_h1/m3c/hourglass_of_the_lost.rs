// Generated from the card store by `just card header`: notes go below the end marker.
//! Hourglass of the Lost {2}{W}
//! Artifact
//!
//! {T}: Add {W}. Put a time counter on this artifact.
//! {T}, Remove X time counters from this artifact and exile it: Return each nonland permanent card
//! with mana value X from your graveyard to the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HourglassOfTheLost
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::White)),
                add_counters(this(), CounterKind::Time, 1),
            ]),
        ),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_x(CounterKind::Time),
            CostPart::EXILE,
        ]))
        .as_a_sorcery()
        .effect(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                nonland(),
                mana_value_is_x(),
            ]),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
