// Generated from the card store by `just card header`: notes go below the end marker.
//! Surreal Memoir {3}{R}
//! Sorcery
//!
//! Return an instant card at random from your graveyard to your hand.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurrealMemoir
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            choose_at_random(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::Types(Types::INSTANT),
            )),
            return_to_hand(those()),
        ])),
        Ability::rebound(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Surreal Memoir returns its owner's only instant and is exiled")
                .hand(P0, &[Card::SurrealMemoir])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .graveyard(P0, &[Prop::Instant, Prop::Vanilla])
                .actions(&[
                    ME.casts(Card::SurrealMemoir),
                    Resolve,
                    ME.has(Zone::Hand, Prop::Instant, 1),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.has(Zone::Exile, Card::SurrealMemoir, 1),
                ]),
        ];
}
