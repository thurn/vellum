// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Gargadon {9}{R}
//! Creature — Beast, 9/7
//!
//! Suspend 10—{R}
//! Sacrifice an artifact, creature, or land: Remove a time counter from this card. Activate only if
//! this card is suspended.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Suspend's "if this card is suspended".
static SUSPENDED: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Time),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::GreaterGargadon
    .abilities(&[
        Ability::suspend(10, mana("{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::activated(Cost::part(&CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ]))))
        .in_zones(ZoneSet::EXILE)
        .only_if(&SUSPENDED)
        .effect(&remove_counters(this(), CounterKind::Time, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::GreaterGargadon;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A sacrifice removes a time counter from the suspended card")
                .hand(P0, &[SELF])
                .battlefield(P0, &[Card::Mountain, Prop::Vanilla])
                .actions(&[
                    ME.activates(SELF, 0),
                    ME.activates(SELF, 3),
                    ME.picks(Prop::Vanilla),
                    Resolve,
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.has(Zone::Exile, SELF, 1),
                ]),
        ];
}
