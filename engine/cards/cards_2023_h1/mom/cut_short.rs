// Generated from the card store by `just card header`: notes go below the end marker.
//! Cut Short {2}{W}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Destroy target planeswalker that was activated this turn or tapped creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutShort
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::ActivatedThisTurn,
            ]),
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ])))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Its loyalty ability is still on the stack, and it has been activated all the same.
        Scenario::new("a planeswalker activated this turn is destroyed")
            .battlefield(
                P0,
                &[Prop::Planeswalker, Card::Plains, Card::Plains, Card::Plains],
            )
            .hand(P0, &[Card::CutShort])
            .actions(&[
                ME.activates(Prop::Planeswalker, 0),
                ME.targets_player(THEM),
                ME.casts(Card::CutShort),
                Resolve,
                ME.controls(Prop::Planeswalker, 0),
            ]),
    ];
}
