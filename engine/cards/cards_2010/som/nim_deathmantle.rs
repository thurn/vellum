// Generated from the card store by `just card header`: notes go below the end marker.
//! Nim Deathmantle {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2, has intimidate, and is a black Zombie. (A creature with intimidate
//! can't be blocked except by artifact creatures and/or creatures that share a color with it.)
//! Whenever a nontoken creature is put into your graveyard from the battlefield, you may pay {4}.
//! If you do, return that card to the battlefield and attach this Equipment to it.
//! Equip {4}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};
const YOURS_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        creature(),
        Filter::Not(&Filter::Token),
        Filter::Owned(&Players::You),
    ])),
);
pub static CARD: CardDef = Printed::NimDeathmantle
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::INTIMIDATE),
                Modification::SetColors(Colors::BLACK),
                Modification::SetSubtype(Subtype::Zombie),
            ],
        }),
        Ability::triggered(&YOURS_DIES).effect(&sequence(&[
            may_pay(you(), mana("{4}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    return_to_battlefield(that_card_from_your_graveyard()),
                    attach(this(), those()),
                ]),
            ),
        ])),
        Ability::equip(mana("{4}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Nim Deathmantle returns a creature Lightning Bolt killed and attaches to it",
    )
    .interaction(&[Card::LightningBolt, Card::SilvercoatLion])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .battlefield(
        P0,
        &[
            Card::SilvercoatLion,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .hand(P0, &[Card::NimDeathmantle])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Mountain])
    .hand(P1, &[Card::LightningBolt])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P1),
        Action::pass(P1),
        Action::cast(P0, Card::NimDeathmantle),
        Action::pass(P1),
        Action::pass(P0),
        Action::cast(P1, Card::LightningBolt),
        Action::choose(P1, DecisionKind::Target, Card::SilvercoatLion),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::LightningBolt),
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::NimDeathmantle,
            count: 1,
        }),
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::SilvercoatLion,
            token: false,
            power: 4,
            toughness: 4,
        }),
        Action::assert(Assertion::PermanentState {
            object: SnapshotRef {
                zone: Zone::Battlefield,
                player: P0,
                name: Some(Card::SilvercoatLion),
                index: 0,
            },
            state: vellum_scenario_types::PermanentState {
                colors: vellum_card::Colors(4),
                types: vellum_card::Types(4),
                subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 67_108_864]),
                all_creature_types: false,
                keywords: vellum_card::Keywords(1_099_511_627_776),
                damage: 0,
                attached_to: None,
                enchanted_player: None,
                pt: Some((4, 4)),
            },
        }),
        Action::assert(Assertion::Creature {
            player: P0,
            card: Card::SilvercoatLion,
            creature: true,
        }),
        Action::assert(Assertion::Subtype {
            player: P0,
            card: Card::SilvercoatLion,
            subtype: vellum_card::Subtype::Zombie,
            has: true,
        }),
    ])];
}
