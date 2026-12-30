// Generated from the card store by `just card header`: notes go below the end marker.
//! Glint Raker {3}{U}
//! Creature — Drake, 1/3
//!
//! Flying
//! This creature gets +X/+0, where X is the greatest mana value among artifacts you control.
//! Whenever this creature deals combat damage to a player, you may reveal that many cards from the
//! top of your library. Put an artifact card revealed this way into your hand and the rest into
//! your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlintRaker
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Greatest(
                    Stat::ManaValue,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        })
        .where_x(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::May {
            player: Players::You,
            effect: &Effect::Dig {
                player: Players::You,
                library: None,
                look: Amount::Carried,
                take: Taken::ChooseRevealed(&Choose {
                    count: 1,
                    up_to: false,
                    filter: Filter::Types(Types::ARTIFACT),
                    to: PutTo::Hand { reveal: false },
                    different: None,
                }),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Graveyard,
            },
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
