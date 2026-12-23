// Generated from the card store by `just card header`: notes go below the end marker.
//! Villainous Wrath {3}{B}{B}
//! Sorcery
//!
//! Target opponent loses life equal to the number of creatures they control. Then destroy all
//! creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VillainousWrath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
            },
            destroy(permanents(Filter::Types(Types::CREATURE))),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WRATH: &str = Card::VillainousWrath;

    pub const SCENARIOS: &[Scenario] = &[
        // The life loss counts the opponent's creatures before the destruction, and the
        // destruction takes the caster's creature too.
        Scenario::new("the opponent loses life for their creatures, then every creature dies")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[WRATH])
            .battlefield(P1, &[Prop::Flier, Prop::Flier])
            .actions(&[
                ME.casts(WRATH),
                stack(1),
                Resolve,
                THEM.life(18),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 2),
            ]),
    ];
}
