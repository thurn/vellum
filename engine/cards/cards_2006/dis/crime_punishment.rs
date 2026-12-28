// Generated from the card store by `just card header`: notes go below the end marker.
//! Crime {3}{W}{B}
//! Sorcery
//!
//! Put target creature or enchantment card from an opponent's graveyard onto the battlefield under
//! your control.
//!
//! Punishment {X}{B}{G}
//! Sorcery
//!
//! Destroy each artifact, creature, and enchantment with mana value X.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = card_with_shape(
    Card::CrimePunishment,
    PrintedShape::Crime,
    &[
        Printed::Crime.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Owned(&Players::EachOpponent),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Owned(&Players::EachOpponent),
                    ]),
                ]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }))]),
        Printed::Punishment.abilities(&[Ability::spell().effect(&destroy(permanents(
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
                mana_value_is_x(),
            ]),
        )))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
