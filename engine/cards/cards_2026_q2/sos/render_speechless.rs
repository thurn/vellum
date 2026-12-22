// Generated from the card store by `just card header`: notes go below the end marker.
//! Render Speechless {2}{W}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card.
//! Put two +1/+1 counters on up to one target creature.
// End of the generated card header.
// Phase draft c31cdcbbe576: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenderSpeechless
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&sequence(&[
            sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ]),
            add_counters(nth_target(1), CounterKind::PlusOne, 2),
        ]))])
    .card();
