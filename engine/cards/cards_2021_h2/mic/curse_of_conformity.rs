// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Conformity {4}{W}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Nonlegendary creatures enchanted player controls have base power and toughness 3/3 and lose all
//! creature types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfConformity
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                Filter::Whose(&Players::Enchanted),
            ])),
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::LoseCreatureTypes,
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfConformity;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "only the enchanted player's nonlegendary creatures become 3/3 with no types",
        )
        .hand(P0, &[CURSE])
        .interaction(&[Card::LlanowarElves, Card::AdelineResplendentCathar])
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Prop::Vanilla,
            ],
        )
        .battlefield(P1, &[Card::LlanowarElves, Card::AdelineResplendentCathar])
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(THEM),
            Resolve,
            THEM.pt(Card::LlanowarElves, 3, 3),
            THEM.has_subtype(Card::LlanowarElves, Subtype::Elf, false),
            THEM.has_subtype(Card::AdelineResplendentCathar, Subtype::Human, true),
            ME.pt(Prop::Vanilla, 2, 1),
        ]),
        Scenario::new("a changeling loses its types, and a pump still adds to its base size")
            .interaction(&[Card::WoodlandChangeling, Card::GiantGrowth])
            .hand(P0, &[CURSE, Card::GiantGrowth])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Card::WoodlandChangeling])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                THEM.has_subtype(Card::WoodlandChangeling, Subtype::Elf, false),
                ME.casts(Card::GiantGrowth),
                Resolve,
                THEM.pt(Card::WoodlandChangeling, 6, 6),
            ]),
    ];
}
