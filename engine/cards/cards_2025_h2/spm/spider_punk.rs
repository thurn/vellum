// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Punk {1}{R}
//! Legendary Creature — Spider Human Hero, 2/1
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Other Spiders you control have riot.
//! Spells and abilities can't be countered.
//! Damage can't be prevented.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spells and abilities can't be countered."
static NOTHING_IS_COUNTERED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::CounterAny,
    when: When::Never,
};

/// "Damage can't be prevented."
static DAMAGE_CANT_BE_PREVENTED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::PreventDamage { combat_only: false },
    when: When::Never,
};

pub static CARD: CardDef = Printed::SpiderPunk
    .abilities(&[
        Ability::riot(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Spider),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::rule_change(&NOTHING_IS_COUNTERED),
        Ability::rule_change(&DAMAGE_CANT_BE_PREVENTED),
    ])
    .grants(&[Ability::riot()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PINGER: &str = Card::CunningSparkmage;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Spider-Punk stops a shield counter from preventing noncombat damage")
        .interaction(&[PINGER])
        .battlefield(P0, &[Card::SpiderPunk, PINGER])
        .permanents(
            P1,
            &[Permanent::new(Prop::Shielded).counters(CounterKind::Shield, 1)],
        )
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets(Prop::Shielded),
            Resolve,
            THEM.has(Zone::Graveyard, Prop::Shielded, 1),
        ])];
}
