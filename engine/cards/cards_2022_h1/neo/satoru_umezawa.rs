// Generated from the card store by `just card header`: notes go below the end marker.
//! Satoru Umezawa {1}{U}{B}
//! Legendary Creature — Human Ninja, 2/4
//!
//! Whenever you activate a ninjutsu ability, look at the top three cards of your library. Put one
//! of them into your hand and the rest on the bottom of your library in any order. This ability
//! triggers only once each turn.
//! Each creature card in your hand has ninjutsu {2}{U}{B}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature card in your hand".
const YOUR_CREATURE_CARDS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    yours(),
    Filter::InZone(Zone::Hand),
]);

pub static CARD: CardDef = Printed::SatoruUmezawa
    .abilities(&[
        Ability::triggered(&Trigger::activates_ninjutsu(Players::You))
            .triggers_once_each_turn()
            .effect(&dig(you(), 3, taken_into_hand(1), LibraryOrder::Any)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(YOUR_CREATURE_CARDS),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
    ])
    .grants(&[Ability::ninjutsu(mana("{2}{U}{B}"))])
    .card();
