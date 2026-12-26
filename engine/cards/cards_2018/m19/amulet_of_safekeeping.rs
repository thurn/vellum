// Generated from the card store by `just card header`: notes go below the end marker.
//! Amulet of Safekeeping {2}
//! Artifact
//!
//! Whenever you become the target of a spell or ability an opponent controls, counter that spell or
//! ability unless its controller pays {1}.
//! Creature tokens get -1/-0.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmuletOfSafekeeping
    .abilities(&[
        Ability::triggered(
            &Trigger::YOU_BECOME_TARGET_OF_SPELL_OR_ABILITY.whose(Players::EachOpponent),
        )
        .effect(&unless(
            &counter(Objects::TriggeredOn),
            controller_of(Objects::TriggeredOn),
            Cost::mana(mana("{1}")),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, 0)],
        }),
    ])
    .card();
