// Generated from the card store by `just card header`: notes go below the end marker.
//! Augury Adept {1}{W/U}{W/U}
//! Creature — Kithkin Wizard, 2/2
//!
//! Whenever this creature deals combat damage to a player, reveal the top card of your library and
//! put that card into your hand. You gain life equal to its mana value.
// End of the generated card header.
// Provisional (unread e0eaca139095, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuguryAdept
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .recipient_first()
            .effect(&sequence(&[
                reveal(top_of_library(&you(), 1)),
                return_to_hand(those()),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::ManaValue(those()),
                },
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop]).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
