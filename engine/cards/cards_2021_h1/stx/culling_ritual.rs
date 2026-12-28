// Generated from the card store by `just card header`: notes go below the end marker.
//! Culling Ritual {2}{B}{G}
//! Sorcery
//!
//! Destroy each nonland permanent with mana value 2 or less. Add {B} or {G} for each permanent
//! destroyed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CullingRitual
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::All(&[nonland(), mana_value_at_most(2)]))),
        Effect::Mana(ManaGain::InAnyCombination {
            player: you(),
            amount: Amount::DestroyedThisWay,
            colors: Colors::BLACK.union(Colors::GREEN),
        }),
    ]))])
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
        // A mutated creature is one permanent made of two cards, so it adds one mana.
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
                    Card::GrizzlyBears,
                ],
            )
            .hand(P0, &[Card::Gemrazer, Card::CullingRitual])
            .actions(&[
                MUTATE,
                Resolve,
                ME.no(),
                ME.casts(Card::CullingRitual),
                Resolve,
                ME.chooses_color(Colors::BLACK),
                ME.has(Zone::Graveyard, Card::Gemrazer, 1),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                ME.mana(ManaColor::Black, 1),
            ]),
    ];
}
