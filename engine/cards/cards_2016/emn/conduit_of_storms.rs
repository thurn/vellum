// Generated from the card store by `just card header`: notes go below the end marker.
//! Conduit of Storms {2}{R}
//! Creature — Werewolf Horror, 2/3
//!
//! Whenever this creature attacks, add {R} at the beginning of your next main phase this turn.
//! {3}{R}{R}: Transform this creature.
//!
//! Conduit of Emrakul
//! Creature — Eldrazi Werewolf, 5/4
//!
//! Whenever this creature attacks, add {C}{C} at the beginning of your next main phase this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The controller's next main phase, if this turn still has one.
static NEXT_MAIN_PHASE: Trigger = Trigger::main_phase(Players::You).next_this_turn();

pub static CARD: CardDef = card_with_shape(
    Card::ConduitOfStorms,
    PrintedShape::ConduitOfStorms,
    &[
        Printed::ConduitOfStorms.abilities(&[
            whenever_attacks(&delay(2)),
            Ability::activated(Cost::mana(mana("{3}{R}{R}"))).effect(&transform(this())),
            Ability::triggered(&NEXT_MAIN_PHASE).effect(&add_mana_of_kind(
                you(),
                ManaColor::Red,
                Amount::Fixed(1),
            )),
        ]),
        Printed::ConduitOfEmrakul.abilities(&[
            whenever_attacks(&delay(1)),
            Ability::triggered(&NEXT_MAIN_PHASE).effect(&add_mana_of_kind(
                you(),
                ManaColor::Colorless,
                Amount::Fixed(2),
            )),
        ]),
    ],
);
