//! Shared console completion helpers: [`ViewOnlyContext`] and [`collect_hidden_objects`].

use std::collections::HashSet;

use vellum_console::{CompletionContext, ObjectSummary};
use vellum_engine::ids::SlotId;
use vellum_engine::{GameTable, Layout, Seat, State, Zone, ZoneKey};

use crate::protocol::{ObjectId, PlayerView, ZoneName};

/// Lightweight [`CompletionContext`] wrapping only a [`PlayerView`] (for candidate labels).
pub struct ViewOnlyContext<'a>(pub &'a PlayerView);

impl CompletionContext for ViewOnlyContext<'_> {
    fn view(&self) -> Option<&PlayerView> {
        Some(self.0)
    }
}

/// Collects objects from `state` in hidden zones (library, opponent hands, sideboard, face-down
/// cards) that do not appear with a visible name in `view`.
pub fn collect_hidden_objects<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    view: &PlayerView,
) -> Vec<ObjectSummary> {
    let mut seen: HashSet<ObjectId> = view
        .objects
        .iter()
        .filter(|obj| obj.name.is_some())
        .map(|obj| obj.slot)
        .collect();
    let mut out = Vec::new();

    let mut push_slot = |slot: L::Slot, zone: Zone| {
        let id = ObjectId(slot.num());
        if seen.insert(id) {
            out.push(ObjectSummary {
                slot: id,
                name: state.definition_name(table, slot).to_owned(),
                zone: to_zone_name(zone),
                triggered: false,
            });
        }
    };

    for &slot in state.battlefield() {
        push_slot(slot, Zone::Battlefield);
    }
    for entry in state.stack() {
        if let Some(obj) = entry.spell() {
            push_slot(obj.slot, Zone::Stack);
        }
    }
    let players: Vec<_> = (0..8u8)
        .filter_map(Seat::try_new)
        .filter(|&s| state.players().contains(s))
        .collect();
    for player in players {
        for &slot in state.library(player).iter().rev() {
            push_slot(slot, Zone::Library);
        }
        for slot in state.zone(ZoneKey::Of(player, Zone::Hand)).sorted(|s| s) {
            push_slot(slot, Zone::Hand);
        }
        for &slot in state.graveyard(player).iter().rev() {
            push_slot(slot, Zone::Graveyard);
        }
        for slot in state.zone(ZoneKey::Of(player, Zone::Exile)).sorted(|s| s) {
            push_slot(slot, Zone::Exile);
        }
    }
    for slot in state.command_zone().sorted(|s| s) {
        push_slot(slot, Zone::Command);
    }
    for slot in state.ante_zone().sorted(|s| s) {
        push_slot(slot, Zone::Ante);
    }

    out
}

fn to_zone_name(zone: Zone) -> ZoneName {
    match zone {
        Zone::Battlefield => ZoneName::Battlefield,
        Zone::Command => ZoneName::Command,
        Zone::Ante => ZoneName::Ante,
        Zone::Outside => ZoneName::Sideboard,
        Zone::Exile | Zone::Nowhere | Zone::Merged => ZoneName::Exile,
        Zone::Graveyard => ZoneName::Graveyard,
        Zone::Hand => ZoneName::Hand,
        Zone::Library => ZoneName::Library,
        Zone::Stack => ZoneName::Stack,
    }
}
