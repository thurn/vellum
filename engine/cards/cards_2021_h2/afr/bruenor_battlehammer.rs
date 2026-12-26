// Generated from the card store by `just card header`: notes go below the end marker.
//! Bruenor Battlehammer {2}{R}{W}
//! Legendary Creature — Dwarf Warrior, 5/3
//!
//! Each creature you control gets +2/+0 for each Equipment attached to it.
//! You may pay {0} rather than pay the equip cost of the first equip ability you activate each
//! turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each Equipment attached to it": counted for each creature that the ability affects, which
/// [`Objects::Those`] names.
static ITS_EQUIPMENT: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::AttachedTo(&Objects::Those),
])));

pub static CARD: CardDef = Printed::BruenorBattlehammer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Times(2, &ITS_EQUIPMENT),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Equip(EquipRule::FirstEachTurnIsFree),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRUENOR: &str = Card::BruenorBattlehammer;
    const SHIKARI: &str = Card::LeoninShikari;
    const SCIMITAR: &str = Prop::Equipment;
    /// An instant still castable after the first equip, so that the turn waits for its player.
    const SHOCK: &str = Card::Shock;
    const CREATURE: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Bruenor makes the first equip of a turn free and counts each Equipment")
            .battlefield(P0, &[BRUENOR, CREATURE, SCIMITAR, SCIMITAR, Card::Plains])
            .actions(&[
                ME.activates(SCIMITAR, 1),
                ME.targets(CREATURE),
                Resolve,
                ME.tapped(Card::Plains, 0),
                ME.pt(CREATURE, 5, 2),
                ME.pt(BRUENOR, 5, 3),
                // The second one costs what it says.
                ME.activates(SCIMITAR, 1),
                ME.targets(BRUENOR),
                Resolve,
                ME.tapped(Card::Plains, 1),
                ME.can_activate(SCIMITAR, false),
            ]),
        Scenario::new("Bruenor makes the first equip of an opponent's turn free too")
            .interaction(&[SHIKARI, SHOCK])
            .hand(P0, &[SHOCK])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[BRUENOR, SHIKARI, SCIMITAR, Card::Mountain, Card::Mountain],
            )
            .actions(&[
                ME.activates(SCIMITAR, 1),
                ME.targets(SHIKARI),
                ME.tapped(Card::Mountain, 0),
                Resolve,
                ME.pt(SHIKARI, 5, 3),
                // The second one costs what it says.
                THEM.passes(),
                ME.activates(SCIMITAR, 1),
                ME.targets(BRUENOR),
                ME.tapped(Card::Mountain, 1),
            ]),
    ];
}
