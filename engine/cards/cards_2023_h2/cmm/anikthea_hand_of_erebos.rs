// Generated from the card store by `just card header`: notes go below the end marker.
//! Anikthea, Hand of Erebos {2}{W}{B}{G}
//! Legendary Enchantment Creature — Demigod, 4/4
//!
//! Menace
//! Other enchantment creatures you control have menace.
//! Whenever Anikthea enters or attacks, exile up to one target non-Aura enchantment card from your
//! graveyard. Create a token that's a copy of that card, except it's a 3/3 black Zombie creature in
//! addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sequence(&[
    exile(target()),
    create_copy_except(you(), those(), ExceptIx::new(0)),
]);

pub static CARD: CardDef = Printed::AniktheaHandOfErebos
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Not(&Filter::Subtype(Subtype::Aura)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Not(&Filter::Subtype(Subtype::Aura)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(3, 3),
        CopyChange::Colors(vellum_card::ColorWords::new(Colors::BLACK)),
        CopyChange::AddSubtype(Subtype::Zombie),
        CopyChange::AddCardTypes(Types::CREATURE),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an enchantment returns as a 3/3 black Zombie creature that keeps its text")
            .interaction(&[Card::GloriousAnthem])
            .hand(P0, &[Card::AniktheaHandOfErebos])
            .graveyard(P0, &[Card::GloriousAnthem])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Swamp,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(Card::AniktheaHandOfErebos),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.has(Zone::Exile, Card::GloriousAnthem, 1),
                ME.token_pt(Card::GloriousAnthem, 4, 4),
                ME.creature(Card::GloriousAnthem, true),
                ME.has_subtype(Card::GloriousAnthem, Subtype::Zombie, true),
                ME.pt(Card::AniktheaHandOfErebos, 5, 5),
            ]),
    ];
}
