// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlemage's Bracers {2}{R}
//! Artifact — Equipment
//!
//! Equipped creature has haste.
//! Whenever an ability of equipped creature is activated, if it isn't a mana ability, you may pay
//! {1}. If you do, copy that ability. You may choose new targets for the copy.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An ability of equipped creature is activated, if it isn't a mana ability."
const EQUIPPED_ACTIVATES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Acts(Acts::of(vellum_card::Act::ActivatesAbility)),
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::BattlemagesBracers
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&EQUIPPED_ACTIVATES).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRACERS: &str = Card::BattlemagesBracers;
    const SORCERER: &str = Card::ProdigalSorcerer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Battlemage's Bracers copies the equipped creature's ability for one mana")
            .interaction(&[SORCERER])
            .battlefield(
                P0,
                &[
                    BRACERS,
                    SORCERER,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.activates(BRACERS, 2),
                Resolve,
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(18),
            ]),
        Scenario::new("Battlemage's Bracers copies nothing when the mana is not paid")
            .interaction(&[SORCERER])
            .battlefield(
                P0,
                &[
                    BRACERS,
                    SORCERER,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.activates(BRACERS, 2),
                Resolve,
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.no(),
                stack(1),
                Resolve,
                THEM.life(19),
            ]),
        Scenario::new("Battlemage's Bracers ignores a mana ability")
            .interaction(&[Card::LlanowarElves, Card::GiantGrowth])
            .battlefield(
                P0,
                &[BRACERS, Card::LlanowarElves, Card::Mountain, Card::Mountain],
            )
            .hand(P0, &[Card::GiantGrowth])
            .actions(&[
                ME.activates(BRACERS, 2),
                Resolve,
                ME.casts(Card::GiantGrowth),
                stack(1),
                Resolve,
                ME.pt(Card::LlanowarElves, 4, 4),
            ]),
    ];
}
