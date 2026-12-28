// Generated from the card store by `just card header`: notes go below the end marker.
//! Hit It! {1}{R}{G}
//! Enchantment
//!
//! Creatures you control have haste.
//! When this enchantment enters, reveal the top five cards of your library. Put a land card from
//! among them onto the battlefield tapped and the rest into your graveyard.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HitIt
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(5),
            take: Taken::ChooseRevealed(&Choose {
                count: 1,
                up_to: false,
                filter: Filter::Types(Types::LAND),
                to: PutTo::Battlefield { tapped: true },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hit It! puts its one land onto the battlefield and bins the rest")
                .hand(P0, &[Card::HitIt])
                .battlefield(P0, &[Card::Forest, Card::Mountain, Card::Forest])
                .library(
                    P0,
                    &[
                        Prop::Vanilla,
                        Card::Island,
                        Prop::Instant,
                        Prop::Artifact,
                        Prop::Vanilla,
                    ],
                )
                .actions(&[
                    ME.casts(Card::HitIt),
                    Resolve,
                    Resolve,
                    ME.tapped(Card::Island, 1),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 2),
                    ME.has(Zone::Graveyard, Prop::Instant, 1),
                    ME.has(Zone::Graveyard, Prop::Artifact, 1),
                ]),
        ];
}
