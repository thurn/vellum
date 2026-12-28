// Generated from the card store by `just card header`: notes go below the end marker.
//! Cover of Winter {2}{W}
//! Snow Enchantment
//!
//! Cumulative upkeep {S} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it. {S} can be paid
//! with one mana from a snow source.)
//! If a creature would deal combat damage to you and/or one or more creatures you control, prevent
//! X of that damage, where X is the number of age counters on this enchantment.
//! {S}: Put an age counter on this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Combat damage" that "a creature" deals "to you and/or one or more creatures you control".
static BY_A_CREATURE: DamageMatch = DamageMatch {
    source: creature(),
    to: Some(Recipients::Both(
        Players::You,
        permanents(creature_you_control()),
    )),
    combat: Some(true),
};

pub static CARD: CardDef = Printed::CoverOfWinter
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{S}"))),
        Ability::replacing(&Replacement::prevents_counted_damage_of_each_source(
            &BY_A_CREATURE,
            &Amount::Counters(Objects::This, CounterKind::Age),
        )),
        Ability::activated(Cost::mana(mana("{S}"))).effect(&add_counters(
            this(),
            CounterKind::Age,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COVER: &str = Card::CoverOfWinter;
    const SNOW: &str = Card::SnowCoveredPlains;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("X of the damage of each attacker is prevented")
                .at(2, P1, TurnStep::PrecombatMain)
                .permanents(P0, &[Permanent::new(COVER).counters(CounterKind::Age, 1)])
                .battlefield(P0, &[SNOW])
                .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
                .actions(&[
                    ME.activates(COVER, 2),
                    advance_to(2, TurnStep::BeginningOfCombat),
                    ME.counters(COVER, CounterKind::Age, 2),
                    THEM.passes(),
                    THEM.attacks_with(Prop::Vanilla),
                    THEM.attacks_with(Prop::GreenCreature),
                    advance_to(2, TurnStep::EndOfCombat),
                    ME.life(20),
                ]),
        ];
}
