// Generated from the card store by `just card header`: notes go below the end marker.
//! Superior Spider-Man {2}{U}{B}
//! Legendary Creature — Spider Human Hero, 4/4
//!
//! Mind Swap — You may have Superior Spider-Man enter as a copy of any creature card in a
//! graveyard, except his name is Superior Spider-Man and he's a 4/4 Spider Human Hero in addition
//! to his other types. When you do, exile that card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The copy keeps none of his own abilities, so "When you do" is linked to the choice he made as
/// he entered. A copied card that has left the graveyard by then is not exiled.
pub static CARD: CardDef = Printed::SuperiorSpiderMan
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copy_of_card(
            &creature(),
            Some(ExceptIx::new(0)),
            Some(AbilityIx::new(1)),
        )),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&exile(that_card())),
    ])
    .excepts(&[CopyException(&[
        CopyChange::Name(Card::SuperiorSpiderMan),
        CopyChange::PowerToughness(4, 4),
        CopyChange::AddSubtype(Subtype::Spider),
        CopyChange::AddSubtype(Subtype::Human),
        CopyChange::AddSubtype(Subtype::Hero),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Mind Swap")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Superior Spider-Man copying Adelbert Steiner stays a 4/4 Spider Human Hero",
    )
    .interaction(&[Card::AdelbertSteiner, Card::UndergroundSea])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .battlefield(P0, &[Card::UndergroundSea; 4])
    .hand(P0, &[Card::SuperiorSpiderMan])
    .graveyard(P0, &[Card::AdelbertSteiner])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, Card::SuperiorSpiderMan),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::AdelbertSteiner),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Exile,
            card: None,
            count: 1,
        }),
        Action::assert(Assertion::Subtype {
            player: P0,
            card: Card::SuperiorSpiderMan,
            subtype: vellum_card::Subtype::Knight,
            has: true,
        }),
        Action::assert(Assertion::Subtype {
            player: P0,
            card: Card::SuperiorSpiderMan,
            subtype: vellum_card::Subtype::Spider,
            has: true,
        }),
        Action::assert(Assertion::Subtype {
            player: P0,
            card: Card::SuperiorSpiderMan,
            subtype: vellum_card::Subtype::Hero,
            has: true,
        }),
        Action::assert(Assertion::Subtype {
            player: P0,
            card: Card::SuperiorSpiderMan,
            subtype: vellum_card::Subtype::Human,
            has: true,
        }),
        Action::assert(Assertion::PermanentState {
            object: SnapshotRef {
                zone: Zone::Battlefield,
                player: P0,
                name: Some(Card::SuperiorSpiderMan),
                index: 0,
            },
            state: vellum_scenario_types::PermanentState {
                colors: vellum_card::Colors(1),
                types: vellum_card::Types(4),
                subtypes: vellum_card::Subtypes([
                    0,
                    0,
                    0,
                    0,
                    289_356_276_058_554_368,
                    32_768,
                    0,
                    67_108_864,
                    0,
                ]),
                all_creature_types: false,
                keywords: vellum_card::Keywords(4096),
                damage: 0,
                attached_to: None,
                enchanted_player: None,
                pt: Some((4, 4)),
            },
        }),
    ])];
}
