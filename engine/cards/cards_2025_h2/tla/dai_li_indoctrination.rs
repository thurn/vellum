// Generated from the card store by `just card header`: notes go below the end marker.
//! Dai Li Indoctrination {1}{B}
//! Sorcery — Lesson
//!
//! Choose one —
//! • Target opponent reveals their hand. You choose a nonland permanent card from it. That player
//! discards that card.
//! • Earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land.
//! Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaiLiIndoctrination
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        spree: false,
        modes: &[
            Mode::new(
                &sequence(&[
                    reveal(hand_of(&target_player())),
                    choose(
                        you(),
                        cards_in(
                            Zone::Hand,
                            &target_player(),
                            Filter::All(&[Filter::Types(Types::PERMANENT), nonland()]),
                        ),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    discard_cards(those()),
                ]),
                &[TargetSpec::opponent()],
            ),
            Mode::new(
                &earthbend(target(), Amount::Fixed(2)),
                &[earthbend_target()],
            ),
        ],
    })])
    .card();
