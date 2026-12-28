// Generated from the card store by `just card header`: notes go below the end marker.
//! Along the Crooked Way {2}{B}
//! Enchantment
//!
//! When this enchantment enters, return target creature card from your graveyard to your hand.
//! Whenever a creature card leaves your graveyard, amass Goblins 1.
//! {1}{B}: Goblins and Orcs you control gain menace until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlongTheCrookedWay
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::triggered(&Trigger::leaves_graveyard(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&amass(crate::tokens::GOBLINS, 1)),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Subtype(Subtype::Orc),
                ]),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
