// Generated from the card store by `just card header`: notes go below the end marker.
//! Taj-Nar Swordsmith {3}{W}
//! Creature — Cat Soldier, 2/3
//!
//! When this creature enters, you may pay {X}. If you do, search your library for an Equipment card
//! with mana value X or less, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TajNarSwordsmith
    .abilities(&[when_enters(&sequence(&[
        may_pay(you(), mana("{X}")),
        if_then(
            if_you_do(),
            &search(
                you(),
                Filter::All(&[Filter::Subtype(Subtype::Equipment), mana_value_at_most_x()]),
                Found::OntoBattlefield,
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Paying X = 1 finds an Equipment with mana value 1.
        Scenario::new("Taj-Nar Swordsmith finds an Equipment of the mana value paid")
            .hand(P0, &[Card::TajNarSwordsmith])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[Card::Island, Prop::Equipment])
            .actions(&[
                ME.casts(Card::TajNarSwordsmith),
                Resolve,
                Resolve,
                ME.yes(),
                ME.x(1),
                ME.chooses(DecisionKind::ChooseUpTo, Prop::Equipment),
                ME.controls(Prop::Equipment, 1),
            ]),
    ];
}
