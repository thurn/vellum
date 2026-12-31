// Generated from the card store by `just card header`: notes go below the end marker.
//! One with the Stars {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature or enchantment
//! Enchanted permanent is an enchantment and loses all other card types. (It still has its
//! abilities, but it's no longer a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneWithTheStars
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ENCHANTMENT),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetTypes(Types::ENCHANTMENT)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Bonesplitter stays put when One with the Stars answers Codsworth moving it")
            .interaction(&[
                Card::CodsworthHandyHelper,
                Card::Bonesplitter,
                Card::VedalkenOrrery,
            ])
            .battlefield(
                P0,
                &[
                    Card::CodsworthHandyHelper,
                    Card::Bonesplitter,
                    Card::RuneclawBear,
                    Card::VedalkenOrrery,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::OneWithTheStars])
            .actions(&[
                ME.activates(Card::Bonesplitter, 1),
                ME.targets(Card::CodsworthHandyHelper),
                Resolve,
                ME.activates(Card::CodsworthHandyHelper, 2),
                ME.targets(Card::RuneclawBear),
                ME.casts(Card::OneWithTheStars),
                ME.targets(Card::RuneclawBear),
                Resolve,
                Resolve,
                ME.creature(Card::RuneclawBear, false),
                ME.pt(Card::CodsworthHandyHelper, 4, 3),
            ]),
        Scenario::new("Arcane Flight fizzles when One with the Stars makes its target no creature")
            .interaction(&[Card::ArcaneFlight, Card::VedalkenOrrery])
            .battlefield(
                P0,
                &[
                    Card::RuneclawBear,
                    Card::VedalkenOrrery,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::ArcaneFlight, Card::OneWithTheStars])
            .actions(&[
                ME.casts(Card::ArcaneFlight),
                ME.casts(Card::OneWithTheStars),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Card::ArcaneFlight, 1),
                ME.creature(Card::RuneclawBear, false),
            ]),
    ];
}
