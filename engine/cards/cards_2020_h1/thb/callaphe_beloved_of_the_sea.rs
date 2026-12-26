// Generated from the card store by `just card header`: notes go below the end marker.
//! Callaphe, Beloved of the Sea {1}{U}{U}
//! Legendary Enchantment Creature — Demigod, */3
//!
//! Callaphe's power is equal to your devotion to blue. (Each {U} in the mana costs of permanents
//! you control counts toward your devotion to blue.)
//! Creatures and enchantments you control have "Spells your opponents cast that target this
//! permanent cost {1} more to cast."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallapheBelovedOfTheSea
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Devotion {
                players: Players::You,
                colors: Colors::BLUE,
            })],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)),
                yours(),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachOpponent,
        targets_this(),
        SpellCost::More(1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CALLAPHE: &str = Card::CallapheBelovedOfTheSea;
    const SWORDS: &str = Card::SwordsToPlowshares;

    /// The opponent's main phase, with a removal spell for {W}.
    const fn taxed(title: &'static str) -> Scenario {
        Scenario::new(title)
            .interaction(&[SWORDS])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[CALLAPHE, Prop::GreenCreature])
            .hand(P1, &[SWORDS, Card::Plains])
    }

    pub const SCENARIOS: &[Scenario] = &[
        taxed("Callaphe taxes an opponent's spell that targets another creature")
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                THEM.casts(SWORDS),
                THEM.targets(Prop::GreenCreature),
                THEM.tapped(Card::Plains, 2),
                Resolve,
                ME.has(Zone::Exile, Prop::GreenCreature, 1),
            ]),
        // Its caster's own creature is the only target that one land pays for.
        taxed("One land pays for a spell on its caster's own creature and not on Callaphe's")
            .battlefield(P1, &[Card::Plains, Prop::Vanilla])
            .actions(&[
                THEM.casts(SWORDS),
                THEM.controls(Prop::Vanilla, 1),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                ME.controls(CALLAPHE, 1),
            ]),
        Scenario::new("Callaphe's controller pays no more to target Callaphe")
            .interaction(&[SWORDS])
            .battlefield(P0, &[CALLAPHE, Card::Plains])
            .hand(P0, &[SWORDS])
            .actions(&[
                ME.casts(SWORDS),
                ME.has(Zone::Hand, SWORDS, 0),
                Resolve,
                ME.has(Zone::Exile, CALLAPHE, 1),
            ]),
    ];
}
