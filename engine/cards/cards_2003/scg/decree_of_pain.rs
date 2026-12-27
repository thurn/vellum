// Generated from the card store by `just card header`: notes go below the end marker.
//! Decree of Pain {6}{B}{B}
//! Sorcery
//!
//! Destroy all creatures. They can't be regenerated. Draw a card for each creature destroyed this
//! way.
//! Cycling {3}{B}{B} ({3}{B}{B}, Discard this card: Draw a card.)
//! When you cycle this card, all creatures get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 288c34790b1b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecreeOfPain
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            destroy_without_regeneration(permanents(Filter::Types(Types::CREATURE))),
            Effect::Draw {
                player: you(),
                count: Amount::DestroyedThisWay,
            },
        ])),
        Ability::cycling(mana("{3}{B}{B}")),
        Ability::when_cycled(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// The cast of Gemrazer for its mutate cost, its first option.
    const MUTATE: Action = Action::Cast {
        player: P0,
        card: Card::Gemrazer,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // A mutated creature is one creature made of two cards, so it draws one card.
        Scenario::new("a destroyed mutated creature counts once")
            .interaction(&[Card::Gemrazer])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::GrizzlyBears,
                ],
            )
            .hand(P0, &[Card::Gemrazer, Card::DecreeOfPain])
            .actions(&[
                MUTATE,
                Resolve,
                ME.no(),
                ME.casts(Card::DecreeOfPain),
                Resolve,
                ME.has(Zone::Graveyard, Card::Gemrazer, 1),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
