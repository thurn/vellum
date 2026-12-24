// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightmare Void {3}{B}
//! Sorcery
//!
//! Target player reveals their hand. You choose a card from it. That player discards that card.
//! Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 53e5eff3dd82, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightmareVoid
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
        Ability::replacing(&Replacement::dredge(2)),
    ])
    .card();
