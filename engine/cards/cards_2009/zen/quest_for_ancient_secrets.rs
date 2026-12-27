// Generated from the card store by `just card header`: notes go below the end marker.
//! Quest for Ancient Secrets {U}
//! Enchantment
//!
//! Whenever a card is put into your graveyard from anywhere, you may put a quest counter on this
//! enchantment.
//! Remove five quest counters from this enchantment and sacrifice it: Target player shuffles their
//! graveyard into their library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuestForAncientSecrets
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Any),
                )
                .whose(Players::You)
            },
        )
        .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::activated(Cost::of_parts(&[
            CostPart::remove_n(CounterKind::Quest, 5),
            CostPart::SACRIFICE,
        ]))
        .target(&TargetSpec::player())
        .effect(&shuffle_into(
            target_player(),
            graveyard_of(&target_player()),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
