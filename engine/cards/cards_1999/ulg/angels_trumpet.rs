// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel's Trumpet {3}
//! Artifact
//!
//! All creatures have vigilance.
//! At the beginning of each player's end step, tap all untapped creatures that player controls that
//! didn't attack this turn. This artifact deals damage to the player equal to the number of
//! creatures tapped this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const IDLE: Objects = permanents_controlled_by(
    &Players::ThatPlayer,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Tapped),
        Filter::Not(&Filter::AttackedThisTurn),
    ]),
);

pub static CARD: CardDef = Printed::AngelsTrumpet
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&sequence(
            &[
                Effect::Tap(IDLE),
                Effect::DealDamage {
                    to: Recipients::Players(Players::ThatPlayer),
                    amount: Amount::Count(&Objects::Tapped),
                },
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
