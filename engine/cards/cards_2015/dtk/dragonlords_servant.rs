// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonlord's Servant {1}{R}
//! Creature — Goblin Shaman, 1/3
//!
//! Dragon spells you cast cost {1} less to cast.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonlordsServant
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Dragon),
        SpellCost::Less(1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An opposing Servant leaves the full price of a Dragon")
            .interaction(&[Card::VolcanicDragon])
            .battlefield(P1, &[Card::DragonlordsServant])
            .battlefield(P0, &[Card::Mountain; 5])
            .hand(P0, &[Card::VolcanicDragon, Card::Mountain])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 2),
                ME.plays(Card::Mountain),
                ME.casts(Card::VolcanicDragon),
                Resolve,
                ME.tapped(Card::Mountain, 6),
            ]),
        Scenario::new("Two Servants remove generic mana but a Dragon still needs red")
            .interaction(&[Card::VolcanicDragon])
            .battlefield(P0, &[Card::DragonlordsServant; 2])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Mountain),
                ],
            )
            .hand(P0, &[Card::VolcanicDragon, Card::Mountain])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 2),
                ME.plays(Card::Mountain),
                ME.casts(Card::VolcanicDragon),
                Resolve,
                ME.controls(Card::VolcanicDragon, 1),
                ME.tapped(Card::Mountain, 2),
                ME.tapped(Card::Forest, 2),
            ]),
    ];
}
