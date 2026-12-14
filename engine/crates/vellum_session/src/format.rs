//! Shared omniscient board and object formatting for game transcripts and the debug console.

use std::fmt::Write as _;

use vellum_engine::card::Types;
use vellum_engine::{GameTable, Layout, Seat, SlotId as _, State, Zone, ZoneKey};

/// Formats `items` as a comma-separated list, or `"-"` when empty.
#[must_use]
pub fn list(items: &[String]) -> String {
    if items.is_empty() {
        "-".to_owned()
    } else {
        items.join(", ")
    }
}

/// The name of the card in a slot by the face it has up; a face-down permanent is shown as
/// `face-down <name>`, and a nameless token (CR 708.2) as `nameless token`.
#[must_use]
pub fn object_name<L: Layout>(t: &GameTable, s: &State<L>, slot: L::Slot) -> String {
    match s.object(slot).face() {
        face if face.is_face_down() => format!("face-down {}", s.definition_name(t, slot)),
        _ => match s.definition(slot).name(t) {
            "" => "nameless token".to_owned(),
            name => name.to_owned(),
        },
    }
}

/// An object among a decision's candidates: a permanent or spell with its controller.
#[must_use]
pub fn candidate<L: Layout>(t: &GameTable, s: &State<L>, slot: L::Slot) -> String {
    let n = object_name(t, s, slot);
    match s.object(slot).zone() {
        Zone::Battlefield | Zone::Stack => format!("{n} (P{})", s.controller(slot).get()),
        _ => n,
    }
}

/// A permanent with its power and toughness, counters, damage, tapped status, and attachment.
#[must_use]
pub fn permanent<L: Layout>(t: &GameTable, s: &State<L>, slot: L::Slot) -> String {
    let o = s.object(slot);
    let d = s.derived(slot);
    let mut text = object_name(t, s, slot);
    if d.types.intersects(Types::CREATURE) {
        let (power, toughness) = (d.power, d.toughness);
        let _ = write!(text, " {power}/{toughness}");
    }
    for (kind, n) in s.counters(slot).iter() {
        let _ = write!(text, " [{n} {}]", kind.name());
    }
    if o.damage() != Default::default() {
        let _ = write!(text, " ({} damage)", o.damage());
    }
    if o.is_tapped() {
        text.push_str(" (tapped)");
    }
    if let Some(host) = o.attached_to() {
        let _ = write!(text, " (on {})", object_name(t, s, host));
    }
    text
}

/// Formats the turn header and each requested player's life, library size, graveyard size, hand,
/// and battlefield permanents.
pub fn format_board<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    only: Option<Seat>,
    who: impl Fn(Seat) -> String,
) -> Vec<String> {
    let turn = s.turn();
    let mut lines = vec![format!(
        "== Turn {}, {} active, {:?} ==",
        turn.number(),
        who(turn.active()),
        turn.step()
    )];
    let seats: Vec<Seat> = match only {
        Some(seat) => vec![seat],
        None => s.players().in_seat_order().collect(),
    };
    for p in seats {
        let player = s.player(p);
        let hand: Vec<String> = L::Slot::all()
            .filter(|&slot| s.zone(ZoneKey::Of(p, Zone::Hand)).contains(slot))
            .map(|slot| object_name(t, s, slot))
            .collect();
        let board: Vec<String> = s
            .battlefield()
            .iter()
            .filter(|&&slot| s.controller(slot) == p)
            .map(|&slot| permanent(t, s, slot))
            .collect();
        lines.push(format!(
            "{}: life {}, library {}, graveyard {}",
            who(p),
            player.life(),
            s.library(p).len(),
            s.graveyard(p).len(),
        ));
        lines.push(format!("  hand: {}", list(&hand)));
        lines.push(format!("  board: {}", list(&board)));
    }
    lines
}
