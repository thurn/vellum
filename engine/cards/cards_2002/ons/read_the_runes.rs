// Generated from the card store by `just card header`: notes go below the end marker.
//! Read the Runes {X}{U}
//! Instant
//!
//! Draw X cards. For each card drawn this way, discard a card unless you sacrifice a permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards still owed a discard: one for each card drawn, less one for each permanent
/// sacrificed. All the sacrifices come first, then the discards (the card's ruling).
static UNPAID: Amount = Amount::Difference(&Amount::Carried, &Amount::ThatMany);

pub static CARD: CardDef = Printed::ReadTheRunes
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::X,
        },
        with_saved_count(
            &Amount::ThatMany,
            &sequence(&[
                Effect::ChooseCards {
                    player: you(),
                    among: permanents_controlled_by(&Players::You, Filter::Any),
                    count: Amount::Carried,
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Sacrifice),
                },
                sacrifice(those()),
                Effect::Discard {
                    player: you(),
                    count: UNPAID,
                },
            ]),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RUNES: &str = Card::ReadTheRunes;

    pub const SCENARIOS: &[Scenario] = &[
        // Two cards drawn: one is paid for with a sacrificed land, the other with a discard.
        Scenario::new("Read the Runes takes a discard for each card not paid with a sacrifice")
            .battlefield(P0, &[Card::Island; 3])
            .hand(P0, &[RUNES])
            .library(P0, &[Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                ME.casts(RUNES),
                ME.x(2),
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                ME.controls(Card::Island, 2),
                ME.has_cards(Zone::Hand, 1),
            ]),
        // Riddler makes the draw of two a draw of three, and all three are owed for.
        Scenario::new("Read the Runes counts the card Quantum Riddler adds to its draw")
            .interaction(&[Card::QuantumRiddler])
            .battlefield(
                P0,
                &[
                    Card::QuantumRiddler,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[RUNES])
            .library(P0, &[Prop::Vanilla, Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                ME.casts(RUNES),
                ME.x(2),
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                ME.controls(Card::Island, 2),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
