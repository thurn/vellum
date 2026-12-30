// Generated from the card store by `just card header`: notes go below the end marker.
//! Me, the Immortal {2}{G}{U}{R}
//! Legendary Creature — Human Rogue, 3/3
//!
//! At the beginning of combat on your turn, put your choice of a +1/+1, first strike, vigilance, or
//! menace counter on Me.
//! Counters remain on Me as it moves to any zone other than a player's hand or library.
//! You may cast this card from your graveyard by discarding two cards in addition to paying its
//! other costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeTheImmortal
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, you())).effect(
            &add_counter_of_choice(
                this(),
                &[
                    CounterKind::PlusOne,
                    CounterKind::FirstStrike,
                    CounterKind::Vigilance,
                    CounterKind::Menace,
                ],
            ),
        ),
        Ability::retain_counters_except(ZoneSet::HAND.union(ZoneSet::LIBRARY)),
    ])
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(2),
            },
        )],
        enters_with: None,
    }])
    .card();
