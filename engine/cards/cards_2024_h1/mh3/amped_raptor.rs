// Generated from the card store by `just card header`: notes go below the end marker.
//! Amped Raptor {1}{R}
//! Creature — Dinosaur, 2/1
//!
//! First strike
//! When this creature enters, you get {E}{E} (two energy counters). Then if you cast it from your
//! hand, exile cards from the top of your library until you exile a nonland card. You may cast that
//! card by paying an amount of {E} equal to its mana value rather than paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may cast that card by paying an amount of {E} equal to its mana value rather than paying
/// its mana cost."
const FOR_ENERGY: CastTerms = CastTerms::PLAIN.paying_counters_for_mana_value(CounterKind::Energy);

pub static CARD: CardDef = Printed::AmpedRaptor
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[when_enters(&sequence(&[
        add_player_counters(you(), CounterKind::Energy, 2),
        if_then(
            Condition::CastFrom(Objects::This, Zone::Hand),
            &Effect::ExileUntil {
                player: Players::You,
                matching: ExileMatch::Card {
                    filter: nonland(),
                    below: None,
                },
                when_found: &may_cast_on(you(), those(), &FOR_ENERGY),
            },
        ),
    ]))])
    .card();
