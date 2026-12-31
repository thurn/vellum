// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart of Bogardan {2}{R}{R}
//! Enchantment
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! When a player doesn't pay this enchantment's cumulative upkeep, this enchantment deals X damage
//! to target player or planeswalker and each creature that player or that planeswalker's controller
//! controls, where X is twice the number of age counters on this enchantment minus 2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{SpecIx, Subject};

const PLAYER_OR_WALKER: TargetSpec = TargetSpec::one(
    TargetKind::PermanentOrPlayer,
    Filter::Types(Types::PLANESWALKER),
);

pub static CARD: CardDef = Printed::HeartOfBogardan
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::of(
            TriggerEvent::CumulativeUpkeepUnpaid,
            Subject::This,
        ))
        .target(&PLAYER_OR_WALKER)
        .where_x()
        .effect(&Effect::DealDamage {
            to: target_and_their_creatures(SpecIx::new(0)),
            amount: Amount::Difference(
                &Amount::Times(2, &Amount::Counters(Objects::This, CounterKind::Age)),
                &Amount::Fixed(2),
            ),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HEART: &str = Card::HeartOfBogardan;

    pub const SCENARIOS: &[Scenario] = &[
        // The enchantment is gone as the ability resolves, and X reads the three counters it had.
        // The player who did not pay is not the target, and keeps their creature.
        Scenario::new("an unpaid upkeep deals damage for the last age counters")
            .permanents(P0, &[Permanent::new(HEART).counters(CounterKind::Age, 2)])
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[Card::GrizzlyBears])
            .battlefield(P1, &[Card::GrizzlyBears])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.targets_player(THEM),
                ME.controls(HEART, 0),
                Resolve,
                THEM.life(16),
                THEM.controls(Card::GrizzlyBears, 0),
                ME.life(20),
                ME.controls(Card::GrizzlyBears, 1),
            ]),
        // Another sacrifice or destruction is no unpaid upkeep.
        Scenario::new("the Heart leaving in another way triggers nothing")
            .interaction(&[Card::Disenchant])
            .battlefield(P0, &[HEART, Card::Plains, Card::Plains])
            .hand(P0, &[Card::Disenchant])
            .actions(&[
                ME.casts(Card::Disenchant),
                Resolve,
                ME.controls(HEART, 0),
                stack(0),
            ]),
    ];
}
