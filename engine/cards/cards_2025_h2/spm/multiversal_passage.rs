// Generated from the card store by `just card header`: notes go below the end marker.
//! Multiversal Passage
//! Land
//!
//! As this land enters, choose a basic land type. Then you may pay 2 life. If you don't, it enters
//! tapped.
//! This land is the chosen type.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultiversalPassage
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::BasicLandType)),
        Ability::replacing(&Replacement::enters_tapped_unless_pay_life(2)).in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::BasicLandType,
                set: true,
            }],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PASSAGE: &str = Card::MultiversalPassage;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "the type is chosen before the life is paid, and the land pays for a white spell",
        )
        .hand(P0, &[PASSAGE, Prop::Sorcery])
        .battlefield(P1, &[Prop::Vanilla])
        .actions(&[
            ME.plays(PASSAGE),
            ME.chooses_named("Plains"),
            ME.yes(),
            ME.life(18),
            ME.has_subtype(PASSAGE, Subtype::Plains, true),
            ME.tapped(PASSAGE, 0),
            ME.casts(Prop::Sorcery),
            ME.tapped(PASSAGE, 1),
        ]),
        Scenario::new("declining to pay life after choosing a type makes the land enter tapped")
            .hand(P0, &[PASSAGE])
            .actions(&[
                ME.plays(PASSAGE),
                ME.chooses_named("Island"),
                ME.no(),
                ME.life(20),
                ME.has_subtype(PASSAGE, Subtype::Island, true),
                ME.tapped(PASSAGE, 1),
            ]),
        // The chosen type is no characteristic-defining ability, which "does not set the values
        // of such characteristics only if certain conditions are met" (CR 604.3a).
        Scenario::new("an older Urborg's Swamp type is replaced by the chosen type")
            .interaction(&[Card::UrborgTombOfYawgmoth])
            .hand(P0, &[PASSAGE])
            .battlefield(P0, &[Card::UrborgTombOfYawgmoth])
            .actions(&[
                ME.plays(PASSAGE),
                ME.chooses_named("Plains"),
                ME.no(),
                ME.has_subtype(PASSAGE, Subtype::Plains, true),
                ME.has_subtype(PASSAGE, Subtype::Swamp, false),
            ]),
        // The sorcery can be cast, so the turn does not end before the types are read.
        Scenario::new("a newer Urborg adds Swamp to the chosen type")
            .interaction(&[Card::UrborgTombOfYawgmoth])
            .hand(P0, &[PASSAGE, Card::UrborgTombOfYawgmoth, Prop::Sorcery])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.plays(PASSAGE),
                ME.chooses_named("Plains"),
                ME.no(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(Card::UrborgTombOfYawgmoth),
                ME.has_subtype(PASSAGE, Subtype::Plains, true),
                ME.has_subtype(PASSAGE, Subtype::Swamp, true),
            ]),
    ];
}
