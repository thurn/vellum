// Generated from the card store by `just card header`: notes go below the end marker.
//! Whiskervale Forerunner {3}{W}
//! Creature — Mouse Bard, 3/4
//!
//! Valiant — Whenever this creature becomes the target of a spell or ability you control for the
//! first time each turn, look at the top five cards of your library. You may reveal a creature card
//! with mana value 3 or less from among them. You may put it onto the battlefield if it's your
//! turn. If you don't put it onto the battlefield, put it into your hand. Put the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SMALL_CREATURE_CARD: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[creature(), mana_value_at_most(3)]),
    to: PutTo::BattlefieldOrHand {
        tapped: false,
        only: Types::NONE,
        your_turn: true,
    },
    different: None,
};

pub static CARD: CardDef = Printed::WhiskervaleForerunner
    .abilities(&[Ability::triggered(
        &Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You),
    )
    .first_time_each_turn()
    .valiant()
    .effect(&dig_choose(
        you(),
        5,
        &SMALL_CREATURE_CARD,
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();
