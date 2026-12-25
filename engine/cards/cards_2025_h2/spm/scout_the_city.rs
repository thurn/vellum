// Generated from the card store by `just card header`: notes go below the end marker.
//! Scout the City {1}{G}
//! Sorcery
//!
//! Choose one —
//! • Look Around — Mill three cards. You may put a permanent card from among them into your hand.
//! You gain 3 life. (To mill three cards, put the top three cards of your library into your
//! graveyard.)
//! • Bring Down — Destroy target creature with flying.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScoutTheCity
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        shared: None,
        spree: false,
        escalate: ManaCost::NONE,
        modes: &[
            Mode::new(
                &sequence(&[
                    mill(you(), 3),
                    may_choose(
                        you(),
                        Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    return_to_hand(those()),
                    gain_life(you(), 3),
                ]),
                &[],
            )
            .costed(ManaCost::NONE, Some("Look Around")),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Keywords(Keywords::FLYING),
                ]))],
            )
            .costed(ManaCost::NONE, Some("Bring Down")),
        ],
    })])
    .card();
