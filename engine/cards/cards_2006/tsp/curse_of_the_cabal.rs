// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of the Cabal {9}{B}
//! Sorcery
//!
//! Target player sacrifices half the permanents they control of their choice, rounded down.
//! Suspend 2—{2}{B}{B} (Rather than cast this card from your hand, you may pay {2}{B}{B} and exile
//! it with two time counters on it. At the beginning of your upkeep, remove a time counter. When
//! the last is removed, you may cast it without paying its mana cost.)
//! At the beginning of each player's upkeep, if this card is suspended, that player may sacrifice a
//! permanent of their choice. If the player does, put two time counters on this card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Suspend's "if this card is suspended".
static SUSPENDED: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Time),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::CurseOfTheCabal
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sacrifice_half(
                target_player(),
                Filter::Any,
                &Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, Filter::Any)),
                false,
            )),
        Ability::suspend(2, mana("{2}{B}{B}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&const { Trigger::step(TurnStep::Upkeep, Players::EachPlayer) })
            .in_zones(ZoneSet::EXILE)
            .only_if(&SUSPENDED)
            .effect(&sequence(&[
                may(
                    that_player(),
                    &sacrifice_chosen(that_player(), Filter::Any, 1),
                ),
                if_then(Condition::Did, &add_counters(this(), CounterKind::Time, 2)),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::CurseOfTheCabal;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An opponent sacrifices a permanent to add two time counters")
                .hand(P0, &[SELF])
                .battlefield(P0, &[Card::Swamp; 4])
                .battlefield(P1, &[Prop::Vanilla])
                .library(P1, &[Card::Island; 3])
                .actions(&[
                    ME.activates(SELF, 1),
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    THEM.yes(),
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.has(Zone::Exile, SELF, 1),
                ]),
        ];
}
