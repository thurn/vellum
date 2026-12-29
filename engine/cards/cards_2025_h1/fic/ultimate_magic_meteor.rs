// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultimate Magic: Meteor {5}{R}
//! Sorcery
//!
//! Ultimate Magic: Meteor deals 7 damage to each creature. If this spell was cast from exile, for
//! each opponent, choose an artifact or land that player controls. Destroy the chosen permanents.
//! Foretell {5}{R} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_LAND: Filter = Filter::Types(Types::ARTIFACT.union(Types::LAND));

pub static CARD: CardDef = Printed::UltimateMagicMeteor
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(creature())),
                amount: Amount::Fixed(7),
            },
            if_then(
                Condition::CastFrom(Objects::This, Zone::Exile),
                &sequence(&[
                    Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
                        players: each_opponent(),
                        among: ARTIFACT_OR_LAND,
                        prompt: Prompt::new(Purpose::Choose).most(1),
                    }),
                    destroy(those()),
                ]),
            ),
        ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{5}{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
