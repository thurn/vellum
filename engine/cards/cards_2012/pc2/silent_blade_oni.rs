// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent-Blade Oni {3}{U}{U}{B}{B}
//! Creature — Demon Ninja, 6/5
//!
//! Ninjutsu {4}{U}{B} ({4}{U}{B}, Return an unblocked attacker you control to hand: Put this card
//! onto the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, look at that player's hand. You may cast
//! a spell from among those cards without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilentBladeOni
    .abilities(&[
        Ability::ninjutsu(mana("{4}{U}{B}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            look_at(you(), hand_of(&that_player())),
            may_cast_free(you(), hand_of(&that_player())),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
