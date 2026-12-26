// Generated from the card store by `just card header`: notes go below the end marker.
//! Efreet Flamepainter {3}{R}
//! Creature — Efreet Shaman, 1/4
//!
//! Double strike
//! Whenever this creature deals combat damage to a player, you may cast target instant or sorcery
//! card from your graveyard without paying its mana cost. If that spell would be put into your
//! graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EfreetFlamepainter
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::FREE.exiled_instead() },
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Spell)),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
