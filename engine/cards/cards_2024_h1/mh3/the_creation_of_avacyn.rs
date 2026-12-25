// Generated from the card store by `just card header`: notes go below the end marker.
//! The Creation of Avacyn {1}{B}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Search your library for a card, exile it face down, then shuffle.
//! II — Turn the exiled card face up. If it's a creature card, you lose life equal to its mana
//! value.
//! III — You may put the exiled card onto the battlefield if it's a creature card. If you don't put
//! it onto the battlefield, put it into its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It's a creature card." Two cards are exiled when the first chapter ability is copied. The
/// rulings then ask whether "at least one of the exiled cards is a creature card" and act on all
/// of them.
const CREATURE_CARD_EXILED: Condition = Condition::Compare(
    Amount::Count(&matching(&exiled_with_this(), creature())),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::TheCreationOfAvacyn
    .abilities(&[
        Ability::chapter(1).effect(&search(you(), Filter::Any, Found::ExileFaceDown)),
        Ability::chapter(2).effect(&sequence(&[
            turn_face_up(exiled_with_this()),
            if_then(
                CREATURE_CARD_EXILED,
                &Effect::LoseLife {
                    player: you(),
                    amount: Amount::ManaValue(exiled_with_this()),
                },
            ),
        ])),
        // The cards put onto the battlefield are no longer exiled, so the return names those that
        // were not.
        Ability::chapter(3).effect(&sequence(&[
            if_then(
                CREATURE_CARD_EXILED,
                &may(
                    you(),
                    &put_onto_battlefield(&onto_battlefield(exiled_with_this())),
                ),
            ),
            return_to_hand(exiled_with_this()),
        ])),
    ])
    .card();
