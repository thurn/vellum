// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisition of Kozilek {B}
//! Sorcery
//!
//! Target player reveals their hand. You choose a nonland card from it with mana value 3 or less.
//! That player discards that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InquisitionOfKozilek
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::LAND)),
                        mana_value_at_most(3),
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
