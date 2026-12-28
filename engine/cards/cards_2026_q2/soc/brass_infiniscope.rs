// Generated from the card store by `just card header`: notes go below the end marker.
//! Brass Infiniscope {4}
//! Artifact
//!
//! {T}: Add {C}{C}. When you next cast a spell with {X} in its mana cost this turn, you draw a card
//! and gain half X life, rounded down.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "When you next cast a spell with {X} in its mana cost this turn".
const NEXT_X_SPELL: Trigger = Trigger::casts(Players::You, Filter::ManaCostHasX).next_this_turn();

pub static CARD: CardDef = Printed::BrassInfiniscope
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::of(ManaColor::Colorless, 2)),
                delay(1),
            ]),
        ),
        Ability::triggered(&NEXT_X_SPELL).effect(&sequence(&[
            draw(you(), 1),
            Effect::GainLife {
                player: you(),
                amount: Amount::Half {
                    of: &Amount::TriggeringX,
                    round_up: false,
                },
            },
        ])),
    ])
    .card();
