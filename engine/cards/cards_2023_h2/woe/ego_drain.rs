// Generated from the card store by `just card header`: notes go below the end marker.
//! Ego Drain {B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card. If you don't control a Faerie, exile a card from your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EgoDrain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            if_then(
                Condition::Not(&exists(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Faerie),
                    Filter::Whose(&Players::You),
                ])))),
                &sequence(&[
                    choose(
                        you(),
                        cards_in(Zone::Hand, &you(), Filter::Any),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Exile, Place::None),
                    ),
                    exile(those()),
                ]),
            ),
        ]))])
    .card();
