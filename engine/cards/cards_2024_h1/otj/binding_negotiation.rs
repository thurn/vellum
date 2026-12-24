// Generated from the card store by `just card header`: notes go below the end marker.
//! Binding Negotiation {1}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You may choose a nonland card from it. If you do, they
//! discard it. Otherwise, you may put a face-up exiled card they own into their graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Exiled cards they own".
const THEIR_EXILED_CARDS: Objects = Objects::CardsIn {
    players: &target_player(),
    zones: &[Zone::Exile],
};

pub static CARD: CardDef = Printed::BindingNegotiation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            may_choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            if_else(
                Condition::Did,
                &discard_cards(those()),
                &sequence(&[
                    may_choose(
                        you(),
                        matching(&THEIR_EXILED_CARDS, Filter::Not(&Filter::FaceDown)),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Graveyard, Place::None),
                    ),
                    put_into_graveyard(those()),
                ]),
            ),
        ]))])
    .card();
