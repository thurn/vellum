// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Ascendant {W}
//! Creature — Human Monk, 1/1
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! As long as you have 30 or more life, this creature gets +5/+5 and has flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraAscendant
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(30),
        )),
        modifications: &[
            Modification::ModifyPt(5, 5),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Serra Ascendant shrinks when opponents' burn takes its controller below 30 life",
    )
    .interaction(&[Card::SoulsMajesty, Card::LightningBolt])
    .at(1, P0, TurnStep::Upkeep)
    .seats(3)
    .format(GameFormat::Commander)
    .battlefield(
        P0,
        &[
            Card::Plains,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
        ],
    )
    .hand(P0, &[Card::SerraAscendant, Card::SoulsMajesty])
    .library(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .command_zone(P0, &[Prop::Vanilla])
    .battlefield(P1, &[Card::Mountain, Card::Mountain])
    .hand(P1, &[Card::LightningBolt, Card::LightningBolt])
    .library(
        P1,
        &[
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .command_zone(P1, &[Prop::Vanilla])
    .battlefield(P2, &[Card::Mountain, Card::Mountain])
    .hand(P2, &[Card::LightningBolt, Card::LightningBolt])
    .library(
        P2,
        &[
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .command_zone(P2, &[Prop::Vanilla])
    .actions(&[
        Action::pass(P1),
        Action::pass(P2),
        Action::pass(P1),
        Action::pass(P2),
        Action::cast(P0, Card::SerraAscendant),
        Action::pass(P1),
        Action::pass(P2),
        Action::cast(P0, Card::SoulsMajesty),
        Action::pass(P1),
        Action::pass(P2),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P2),
        Action::cast(P1, Card::LightningBolt),
        Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
        Action::cast(P1, Card::LightningBolt),
        Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
        Action::cast(P2, Card::LightningBolt),
        Action::answer(P2, DecisionKind::Target, Pick::Player { player: P0 }),
        Action::cast(P2, Card::LightningBolt),
        Action::answer(P2, DecisionKind::Target, Pick::Player { player: P0 }),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::DeclareAttackers,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::SoulsMajesty),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Hand,
            card: None,
            count: 7,
        }),
        Action::assert(Assertion::Count {
            player: P2,
            zone: Zone::Graveyard,
            card: Some(Card::LightningBolt),
            count: 2,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::LightningBolt),
            count: 2,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::SerraAscendant,
            count: 1,
        }),
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::SerraAscendant,
            token: false,
            power: 1,
            toughness: 1,
        }),
        Action::assert(Assertion::Life {
            player: P0,
            life: 28,
        }),
        Action::assert(Assertion::Life {
            player: P2,
            life: 40,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 40,
        }),
    ])];
}
