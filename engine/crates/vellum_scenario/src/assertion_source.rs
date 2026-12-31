//! Rust source for the assertions in an authored scenario.

use vellum_card::Seat;
use vellum_scenario_types::{Assertion, Ending, SnapshotRef};

fn seat(player: Seat) -> String {
    format!("P{}", player.get())
}

fn reference(object: SnapshotRef) -> String {
    format!(
        "SnapshotRef {{ zone: Zone::{:?}, player: {}, name: {:?}, index: {} }}",
        object.zone,
        seat(object.player),
        object.name,
        object.index
    )
}

pub(super) fn source(assertion: Assertion) -> String {
    let body = match assertion {
        Assertion::Life { player, life } => {
            format!("Life {{ player: {}, life: {life} }}", seat(player))
        }
        Assertion::RingLevel { player, level } => {
            format!("RingLevel {{ player: {}, level: {level} }}", seat(player))
        }
        Assertion::RingBearer { player, card } => {
            format!("RingBearer {{ player: {}, card: {card:?} }}", seat(player))
        }
        Assertion::DayNight { time } => format!("DayNight {{ time: TimeOfDay::{time:?} }}"),
        Assertion::Speed { player, speed } => {
            format!("Speed {{ player: {}, speed: {speed} }}", seat(player))
        }
        Assertion::Designation {
            player,
            designation,
            held,
        } => format!(
            "Designation {{ player: {}, designation: vellum_card::PlayerDesignation::{designation:?}, held: {held} }}",
            seat(player)
        ),
        Assertion::Count {
            player,
            zone,
            card,
            count,
        } => format!(
            "Count {{ player: {}, zone: Zone::{zone:?}, card: {card:?}, count: {count} }}",
            seat(player)
        ),
        Assertion::CommanderDamage {
            victim,
            commander,
            damage,
        } => format!(
            "CommanderDamage {{ victim: {}, commander: {}, damage: {damage} }}",
            seat(victim),
            seat(commander)
        ),
        Assertion::TeamWon { player } => format!("TeamWon {{ player: {} }}", seat(player)),
        Assertion::Tapped {
            player,
            card,
            count,
        }
        | Assertion::Controls {
            player,
            card,
            count,
        }
        | Assertion::Attacking {
            player,
            card,
            count,
        }
        | Assertion::FaceDown {
            player,
            card,
            count,
        } => {
            let variant = match assertion {
                Assertion::Tapped { .. } => "Tapped",
                Assertion::Controls { .. } => "Controls",
                Assertion::Attacking { .. } => "Attacking",
                _ => "FaceDown",
            };
            format!(
                "{variant} {{ player: {}, card: {card:?}, count: {count} }}",
                seat(player)
            )
        }
        Assertion::TappedMana { player, count } => {
            format!("TappedMana {{ player: {}, count: {count} }}", seat(player))
        }
        Assertion::Decision {
            player,
            kind,
            candidates,
        } => format!(
            "Decision {{ player: {}, kind: DecisionKind::{kind:?}, candidates: {candidates} }}",
            seat(player)
        ),
        Assertion::CastAvailable {
            player,
            zone,
            card,
            available,
        } => format!(
            "CastAvailable {{ player: {}, zone: Zone::{zone:?}, card: {card:?}, available: {available} }}",
            seat(player)
        ),
        Assertion::ActivationAvailable {
            player,
            card,
            available,
        } => format!(
            "ActivationAvailable {{ player: {}, card: {card:?}, available: {available} }}",
            seat(player)
        ),
        Assertion::Outcome { outcome } => {
            let ending = match outcome {
                Ending::Win { player } => format!("Win {{ player: {} }}", seat(player)),
                other => format!("{other:?}"),
            };
            format!("Outcome {{ outcome: vellum_scenario_types::Ending::{ending} }}")
        }
        Assertion::Pt {
            player,
            card,
            token,
            power,
            toughness,
        } => format!(
            "Pt {{ player: {}, card: {card:?}, token: {token}, power: {power}, toughness: {toughness} }}",
            seat(player)
        ),
        Assertion::Creature {
            player,
            card,
            creature,
        } => format!(
            "Creature {{ player: {}, card: {card:?}, creature: {creature} }}",
            seat(player)
        ),
        Assertion::Monstrous {
            player,
            card,
            monstrous,
        } => format!(
            "Monstrous {{ player: {}, card: {card:?}, monstrous: {monstrous} }}",
            seat(player)
        ),
        Assertion::Subtype {
            player,
            card,
            subtype,
            has,
        } => format!(
            "Subtype {{ player: {}, card: {card:?}, subtype: vellum_card::Subtype::{subtype:?}, has: {has} }}",
            seat(player)
        ),
        Assertion::Counters {
            player,
            card,
            kind,
            count,
        } => format!(
            "Counters {{ player: {}, card: {card:?}, kind: CounterKind::{kind:?}, count: {count} }}",
            seat(player)
        ),
        Assertion::PlayerCounters {
            player,
            kind,
            count,
        } => format!(
            "PlayerCounters {{ player: {}, kind: CounterKind::{kind:?}, count: {count} }}",
            seat(player)
        ),
        Assertion::Colors {
            player,
            zone,
            card,
            colors,
        } => format!(
            "Colors {{ player: {}, zone: Zone::{zone:?}, card: {card:?}, colors: vellum_card::{colors:?} }}",
            seat(player)
        ),
        Assertion::PtIn {
            player,
            zone,
            card,
            power,
            toughness,
        } => format!(
            "PtIn {{ player: {}, zone: Zone::{zone:?}, card: {card:?}, power: {power}, toughness: {toughness} }}",
            seat(player)
        ),
        Assertion::PermanentState { object, state } => {
            let attached_to = state
                .attached_to
                .map_or_else(|| "None".into(), |r| format!("Some({})", reference(r)));
            let enchanted_player = state
                .enchanted_player
                .map_or_else(|| "None".into(), |p| format!("Some({})", seat(p)));
            format!(
                "PermanentState {{ object: {}, state: vellum_scenario_types::PermanentState {{ colors: vellum_card::{:?}, types: vellum_card::{:?}, subtypes: vellum_card::{:?}, all_creature_types: {}, keywords: vellum_card::{:?}, damage: {}, attached_to: {attached_to}, enchanted_player: {enchanted_player}, pt: {:?} }} }}",
                reference(object),
                state.colors,
                state.types,
                state.subtypes,
                state.all_creature_types,
                state.keywords,
                state.damage,
                state.pt
            )
        }
        Assertion::ManaValue { object, value } => format!(
            "ManaValue {{ object: {}, value: {value} }}",
            reference(object)
        ),
        Assertion::SpellState { depth, state } => format!(
            "SpellState {{ depth: {depth}, state: vellum_scenario_types::SpellState {{ colors: vellum_card::{:?}, types: vellum_card::{:?}, subtypes: vellum_card::{:?}, all_creature_types: {}, mana_value: {}, pt: {:?} }} }}",
            state.colors,
            state.types,
            state.subtypes,
            state.all_creature_types,
            state.mana_value,
            state.pt
        ),
        Assertion::StackObject {
            depth,
            name,
            spell,
            controller,
        } => format!(
            "StackObject {{ depth: {depth}, name: {name:?}, spell: {spell}, controller: {} }}",
            seat(controller)
        ),
        Assertion::Stack { count } => format!("Stack {{ count: {count} }}"),
        Assertion::Library { player, top } => {
            format!("Library {{ player: {}, top: &{top:?} }}", seat(player))
        }
        Assertion::ManaPool { player, amounts } => {
            format!(
                "ManaPool {{ player: {}, amounts: {amounts:?} }}",
                seat(player)
            )
        }
        Assertion::Mana {
            player,
            color,
            amount,
        } => format!(
            "Mana {{ player: {}, color: ManaColor::{color:?}, amount: {amount} }}",
            seat(player)
        ),
    };
    format!("Action::assert(Assertion::{body})")
}
