// Generated from the card store by `just card header`: notes go below the end marker.
//! Pardic Dragon {4}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn.
//! Suspend 2—{R}{R}
//! Whenever an opponent casts a spell, if this card is suspended, that player may put a time
//! counter on this card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Suspend's "if this card is suspended".
static SUSPENDED: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Time),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::PardicDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::suspend(2, mana("{R}{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&const { Trigger::casts(Players::EachOpponent, Filter::Any) })
            .in_zones(ZoneSet::EXILE)
            .only_if(&SUSPENDED)
            .effect(&may(
                that_player(),
                &player_adds_counters(that_player(), this(), CounterKind::Time, 1),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::PardicDragon;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An opponent's spell changes the suspended card's time counters")
                .hand(P0, &[SELF])
                .battlefield(P0, &[Card::Mountain; 2])
                .hand(P1, &[Prop::GreenCreature])
                .battlefield(P1, &[Card::Forest, Card::Forest])
                .library(P1, &[Card::Island; 3])
                .actions(&[
                    ME.activates(SELF, 1),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Prop::GreenCreature),
                    Resolve,
                    THEM.yes(),
                    ME.has(Zone::Exile, SELF, 1),
                ]),
        ];
}
