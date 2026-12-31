// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Destiny {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +4/+4, has flying and first strike, and is an Angel in addition to its
//! other types.
//! When enchanted creature dies, return this card to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicDestiny
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(4, 4),
                Modification::AddSubtype(Subtype::Angel),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&return_to_hand(this_card_in_graveyard())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Angelic Destiny returns when Terminate kills the Champion of the Parish it enchants",
    )
    .interaction(&[Card::ChampionOfTheParish, Card::Terminate])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            "Plains",
            "Plains",
            "Plains",
            "Plains",
            "Champion of the Parish",
        ],
    )
    .hand(P0, &["Angelic Destiny"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Mountain", "Swamp"])
    .hand(P1, &["Terminate"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Angelic Destiny"),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::pass(P1),
        Action::cast(P1, "Terminate"),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Champion of the Parish"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some("Terminate"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Angelic Destiny"),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Hand,
            card: Some("Angelic Destiny"),
            count: 1,
        }),
    ])];
}
