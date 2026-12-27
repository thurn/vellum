// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstoppable Ash {3}{G}
//! Creature — Treefolk Warrior, 5/5
//!
//! Trample
//! Champion a Treefolk or Warrior (When this enters, sacrifice it unless you exile another Treefolk
//! or Warrior you control. When this leaves the battlefield, that card returns to the battlefield.)
//! Whenever a creature you control becomes blocked, it gets +0/+5 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever a creature you control becomes blocked".
const CREATURE_OF_YOURS_BLOCKED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), yours()])),
);

pub static CARD: CardDef = Printed::UnstoppableAsh
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::champion(&Effect::Keyword(&KeywordEffect::Champion {
            filter: &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Treefolk),
                Filter::Subtype(Subtype::Warrior),
            ]),
        })),
        Ability::champion_return(),
        Ability::triggered(&CREATURE_OF_YOURS_BLOCKED).effect(&modify(
            that_card(),
            &[Modification::ModifyPt(0, 5)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
