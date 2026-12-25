// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbarian Class {R}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest
//! roll.
//! {1}{R}: Level 2
//! Whenever you roll one or more dice, target creature you control gets +2/+0 and gains menace
//! until end of turn.
//! {2}{R}: Level 3
//! Creatures you control have haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbarianClass
    .abilities(&[
        Ability::replacing(&Replacement::roll_die_advantage(Players::You)),
        Ability::level(2, Cost::mana(mana("{1}{R}"))),
        Ability::triggered(&Trigger::rolled_dice(Players::You))
            .at_class_level(2)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::MENACE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::level(3, Cost::mana(mana("{2}{R}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        })
        .at_class_level(3),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROLLER: &str = Card::ArcaneInvestigator;

    pub const SCENARIOS: &[Scenario] = &[
        // The lowest of the two dice is ignored, and both are one roll for the level 2 ability.
        Scenario::new("Barbarian Class ignores the lower die and triggers once for both")
            .interaction(&[ROLLER])
            .rolls(&[4, 15])
            .battlefield(
                P0,
                &[Card::BarbarianClass, ROLLER, Card::Mountain, Card::Mountain],
            )
            .permanents(P0, &[Permanent::new(Card::Island); 6])
            .library(P0, &[Card::Plains, Card::Swamp, Card::Forest, Card::Island])
            .actions(&[
                ME.activates(Card::BarbarianClass, 1),
                Resolve,
                ME.activates(ROLLER, 0),
                Resolve,
                ME.picks(Card::Swamp),
                ME.picks(Card::Plains),
                stack(1),
                Resolve,
                ME.pt(ROLLER, 4, 1),
                ME.has(Zone::Hand, Card::Swamp, 1),
            ]),
    ];
}
