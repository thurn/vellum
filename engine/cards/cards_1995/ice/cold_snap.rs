// Generated from the card store by `just card header`: notes go below the end marker.
//! Cold Snap {2}{W}
//! Enchantment
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of each player's upkeep, this enchantment deals damage to that player equal to
//! the number of snow lands they control.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColdSnap
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .recipient_first()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::SNOW),
                    ]),
                )),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each player takes damage for their own snow lands in their own upkeep")
                .at(2, P0, TurnStep::End)
                .battlefield(
                    P0,
                    &[
                        Card::ColdSnap,
                        Card::SnowCoveredPlains,
                        Card::SnowCoveredPlains,
                        Card::SnowCoveredPlains,
                    ],
                )
                .battlefield(P1, &[Card::SnowCoveredForest, Card::Forest])
                .library(P0, &[Card::Island; 8])
                .library(P1, &[Card::Island; 8])
                .actions(&[
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.life(20),
                    THEM.life(19),
                ]),
        ];
}
