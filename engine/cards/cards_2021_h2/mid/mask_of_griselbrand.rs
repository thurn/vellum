// Generated from the card store by `just card header`: notes go below the end marker.
//! Mask of Griselbrand {1}{B}{B}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has flying and lifelink.
//! Whenever equipped creature dies, you may pay X life, where X is its power. If you do, draw X
//! cards.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "X is its power", of the creature that died as it was last on the battlefield.
const POWER: Amount = Amount::Power(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::MaskOfGriselbrand
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::LIFELINK),
            )],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::AttachedTo,
        ))
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of_parts(&[CostPart::LifeFor(&POWER)])),
            if_then(
                if_you_do(),
                &Effect::Draw {
                    player: Players::You,
                    count: POWER,
                },
            ),
        ]))
        .where_x(),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASK: &str = Card::MaskOfGriselbrand;
    const LIONS: &str = Card::SavannahLions;

    pub const SCENARIOS: &[Scenario] = &[
        // X is the Lions' power as they last were on the battlefield: 2.
        Scenario::new("paying life equal to the dead creature's power draws that many")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    MASK,
                    LIONS,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                // The only creature is the only target, so nothing is asked.
                ME.activates(MASK, 2),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(LIONS),
                Resolve,
                Resolve,
                ME.yes(),
                ME.life(18),
                ME.has(Zone::Hand, Card::Island, 2),
            ]),
    ];
}
