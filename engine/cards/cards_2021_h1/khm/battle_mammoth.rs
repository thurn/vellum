// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Mammoth {3}{G}{G}
//! Creature — Elephant, 6/5
//!
//! Trample
//! Whenever a permanent you control becomes the target of a spell or ability an opponent controls,
//! you may draw a card.
//! Foretell {2}{G}{G} (During your turn, you may pay {2} and exile this card from your hand face
//! down. Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread 9835b9cc0044, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleMammoth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                    vellum_card::Subject::A(Filter::Whose(&Players::You)),
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&may(you(), &draw(you(), 1))),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{2}{G}{G}"))])
    .card();
