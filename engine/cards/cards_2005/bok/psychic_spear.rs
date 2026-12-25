// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Spear {B}
//! Sorcery
//!
//! Target player reveals their hand. You choose a Spirit or Arcane card from it. That player
//! discards that card.
// End of the generated card header.
// Provisional (unread c1340972453c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicSpear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Spirit),
                        Filter::Subtype(Subtype::Arcane),
                    ]),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
