// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmonious Emergence {3}{G}
//! Enchantment — Aura
//!
//! Enchant land you control
//! Enchanted land is a 4/5 green Spirit creature with vigilance and haste. It's still a land.
//! If enchanted land would be destroyed, instead sacrifice this Aura and that land gains
//! indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarmoniousEmergence
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(5)),
                Modification::SetColors(Colors::GREEN),
                Modification::AddSubtype(Subtype::Spirit),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::HASTE)),
            ],
        }),
        Ability::replacing(&Replacement::if_destroyed(Objects::AttachedTo)).effect(&sequence(&[
            sacrifice(this()),
            modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EMERGENCE: &str = Card::HarmoniousEmergence;
    const VENGEANCE: &str = Card::AkromasVengeance;
    const LAND: &str = Card::Island;
    const SOURCES: &[&str] = &[
        LAND,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Prop::Vanilla,
    ];

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Harmonious Emergence saves its land from an effect that destroys them both",
    )
    .interaction(&[VENGEANCE])
    .battlefield(P0, SOURCES)
    .hand(P0, &[EMERGENCE, VENGEANCE])
    .actions(&[
        ME.casts(EMERGENCE),
        ME.targets(LAND),
        Resolve,
        ME.pt(LAND, 4, 5),
        ME.casts(VENGEANCE),
        Resolve,
        ME.controls(LAND, 1),
        ME.controls(Prop::Vanilla, 0),
        ME.has(Zone::Graveyard, EMERGENCE, 1),
    ])];
}
