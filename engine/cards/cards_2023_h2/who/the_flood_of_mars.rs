// Generated from the card store by `just card header`: notes go below the end marker.
//! The Flood of Mars {2}{U}{U}
//! Creature — Alien Zombie Horror, 3/3
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! Water Always Wins — Whenever this creature attacks, put a flood counter on another target
//! creature or land. If it's a creature, it becomes a copy of this creature. If it's a land, it
//! becomes an Island in addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature or land."
const CREATURE_OR_LAND: Filter = Filter::Types(Types::CREATURE.union(Types::LAND));

pub static CARD: CardDef = Printed::TheFloodOfMars
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(TargetKind::Permanent, CREATURE_OR_LAND).other())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Flood, 1),
            if_then(
                Condition::Is(target(), creature()),
                &become_copy(target(), this(), Duration::Indefinite),
            ),
            // The land types of a creature that just became a copy are the copy's, so this asks
            // what the permanent is now.
            if_then(
                Condition::Is(target(), land()),
                &modify(
                    target(),
                    &[Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(
                        Subtype::Island,
                    ))],
                    Duration::Indefinite,
                ),
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Water Always Wins")])
    .card();
