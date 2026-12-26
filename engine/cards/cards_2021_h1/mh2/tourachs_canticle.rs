// Generated from the card store by `just card header`: notes go below the end marker.
//! Tourach's Canticle {3}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a card from it. That player discards that card,
//! then discards a card at random.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TourachsCanticle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            discard_at_random(target_player(), Amount::Fixed(1)),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop, Join::Then])
        .refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Card)),
        ])])
    .card();
