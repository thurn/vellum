// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural Emergence {2}{R}{G}
//! Enchantment
//!
//! When this enchantment enters, return a red or green enchantment you control to its owner's hand.
//! Lands you control are 2/2 creatures with first strike. They're still lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturalEmergence
    .abilities(&[
        when_enters(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Colors(Colors::RED.union(Colors::GREEN)),
                    ]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
