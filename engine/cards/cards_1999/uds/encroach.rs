// Generated from the card store by `just card header`: notes go below the end marker.
//! Encroach {B}
//! Sorcery
//!
//! Target player reveals their hand. You choose a nonbasic land card from it. That player discards
//! that card.
// End of the generated card header.
// Provisional (unread 438467c1e839, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Encroach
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
                        Filter::Types(Types::LAND),
                        Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                    ]),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .card();
