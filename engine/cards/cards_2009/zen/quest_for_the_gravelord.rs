// Generated from the card store by `just card header`: notes go below the end marker.
//! Quest for the Gravelord {B}
//! Enchantment
//!
//! Whenever a creature dies, you may put a quest counter on this enchantment.
//! Remove three quest counters from this enchantment and sacrifice it: Create a 5/5 black Zombie
//! Giant creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Quest for the Gravelord
static ZOMBIE_GIANT: CardDef = Token::ZombieGiantToken.card();

pub static CARD: CardDef = Printed::QuestForTheGravelord
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::activated(Cost::of_parts(&[
            CostPart::remove_n(CounterKind::Quest, 3),
            CostPart::SACRIFICE,
        ]))
        .effect(&create_tokens(you(), &ZOMBIE_GIANT, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&ZOMBIE_GIANT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
