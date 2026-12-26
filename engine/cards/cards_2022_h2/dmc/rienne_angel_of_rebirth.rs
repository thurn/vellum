// Generated from the card store by `just card header`: notes go below the end marker.
//! Rienne, Angel of Rebirth {2}{R}{G}{W}
//! Legendary Creature — Angel, 5/4
//!
//! Flying
//! Other multicolored creatures you control get +1/+0.
//! Whenever another multicolored creature you control dies, return it to its owner's hand at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Multicolored,
    ])),
);

pub static CARD: CardDef = Printed::RienneAngelOfRebirth
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Multicolored,
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&TRIGGER_0)
            .effect(&delay_with(2, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
