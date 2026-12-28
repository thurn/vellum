// Generated from the card store by `just card header`: notes go below the end marker.
//! Lethal Vapors {2}{B}{B}
//! Enchantment
//!
//! Whenever a creature enters, destroy it.
//! {0}: Destroy this enchantment. You skip your next turn. Any player may activate this ability.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_TURN: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipTurn(you()));

pub static CARD: CardDef = Printed::LethalVapors
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&destroy(that_card())),
        Ability::activated(Cost::mana(mana("{0}")))
            .effect(&sequence(&[destroy(this()), Effect::Keyword(&SKIP_TURN)]))
            .any_player(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
