// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspired Skypainter {U}{R}
//! Creature — Lizard Wizard, 2/2
//!
//! Flying
//! When this creature enters and whenever one or more creature tokens you control deal combat
//! damage to a player, this creature becomes prepared. (While it's prepared, you may cast a copy of
//! its spell. Doing so unprepares it.)
//!
//! Maestro's Gift {3}{U}{R}
//! Sorcery
//!
//! Create a token that's a copy of target creature you control. That token gains haste until end of
//! turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOKEN_DAMAGE_TRIGGER: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Token,
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = card_with_shape(
    Card::InspiredSkypainterMaestrosGift,
    PrintedShape::InspiredSkypainter,
    &[
        Printed::InspiredSkypainter
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::ENTERS).effect(&Effect::SetPrepared {
                    objects: this(),
                    prepared: true,
                }),
                Ability::triggered(&TOKEN_DAMAGE_TRIGGER).effect(&Effect::SetPrepared {
                    objects: this(),
                    prepared: true,
                }),
            ]),
        Printed::MaestrosGift.abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                create_copy(you(), target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
