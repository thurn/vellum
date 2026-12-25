// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Hospitality {2}{R}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Creatures attacking enchanted player have trample.
//! Whenever a creature deals combat damage to enchanted player, that player exiles the top card of
//! their library. Until end of turn, that creature's controller may play that card and they may
//! spend mana as though it were mana of any color to cast that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ITS_CONTROLLER: Players = Players::ControllerOf(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::CurseOfHospitality
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::AttackingPlayer(&Players::Enchanted),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(&Trigger::deals_damage_to(
            vellum_card::Subject::A(creature()),
            Players::Enchanted,
            true,
        ))
        .effect(&sequence(&[
            exile(top_of_library(&Players::ThatPlayer, 1)),
            permit_cast(
                ITS_CONTROLLER,
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().any_color(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
