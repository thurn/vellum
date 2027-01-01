// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Forge {4}
//! Artifact
//!
//! You may look at the top card of your library any time.
//! You may cast artifact spells and colorless spells from the top of your library.
//! {T}, Pay 1 life: Exile the top card of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticForge
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Colorless]),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]))
            .effect(&exile(top_of_library(&you(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DUST: &str = Card::AllIsDust;
    const PAINTER: &str = Card::PaintersServant;

    const fn can_cast(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Library,
            card: DUST,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        // CR 601.3e: a colorless card that Painter's Servant makes red is no longer cast as a
        // colorless spell.
        Scenario::new("a colorless card given a color is not cast from the top")
            .interaction(&[DUST, PAINTER])
            .battlefield(
                P0,
                &[
                    Card::MysticForge,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[PAINTER])
            .library(P0, &[DUST, Card::Forest])
            .actions(&[
                can_cast(true),
                ME.casts(PAINTER),
                Resolve,
                ME.chooses_color(Colors::RED),
                can_cast(false),
            ]),
    ];
}
