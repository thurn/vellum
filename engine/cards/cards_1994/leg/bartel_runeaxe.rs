// Generated from the card store by `just card header`: notes go below the end marker.
//! Bartel Runeaxe {3}{B}{R}{G}
//! Legendary Creature — Giant Warrior, 6/5
//!
//! Vigilance
//! Bartel Runeaxe can't be the target of Aura spells.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BartelRuneaxe
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantBeTargetedBySpells {
            objects: Objects::This,
            spells: Filter::Subtype(Subtype::Aura),
        },
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an Aura spell can target any creature but Bartel Runeaxe")
                .interaction(&[Card::HolyStrength])
                .battlefield(P0, &[Card::BartelRuneaxe, Prop::Vanilla, Card::Plains])
                .battlefield(P1, &[Prop::GreenCreature])
                .hand(P0, &[Card::HolyStrength])
                .actions(&[
                    ME.casts(Card::HolyStrength),
                    ME.deciding(DecisionKind::Target, 2),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.pt(Prop::Vanilla, 3, 3),
                ]),
        ];
}
