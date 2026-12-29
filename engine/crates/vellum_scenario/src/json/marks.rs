//! How the dump writes a card with marked colors ([`DeckEntry`]): its plain name wherever the setup
//! lists it, and one entry of the player's `deck_colors` that says which copy has which colors.

use serde::{Serialize, Serializer};
use vellum_card::DeckEntry;
use vellum_scenario_types::PlayerSetup;

/// One card of a player's setup with marked colors.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct Marked {
    pub zone: &'static str,
    pub card: &'static str,
    /// Its place among the cards of its name that the zone lists, from 0.
    pub place: usize,
    /// The names of the colors, in lower case.
    pub colors: Vec<String>,
}

/// The name of a card alone, without its marks.
#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `serialize_with` calls
pub(super) fn name<S: Serializer>(entry: &&'static str, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(DeckEntry::read(entry).name)
}

/// The names of cards, without their marks.
#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `serialize_with` calls
pub(super) fn names<S: Serializer>(
    entries: &&'static [&'static str],
    s: S,
) -> Result<S::Ok, S::Error> {
    s.collect_seq(entries.iter().map(|entry| DeckEntry::read(entry).name))
}

/// The marked cards of `player`'s setup, zone by zone, each zone in the setup's order.
pub(super) fn of_player(player: &PlayerSetup) -> Vec<Marked> {
    let battlefield: Vec<&'static str> = player.all_permanents().map(|p| p.card).collect();
    let exiled_with: Vec<&'static str> = (player.permanents.iter())
        .flat_map(|p| p.exiled_with.iter().copied())
        .collect();
    let zones: [(&'static str, &[&'static str]); 8] = [
        ("hand", player.hand),
        ("battlefield", &battlefield),
        ("graveyard", player.graveyard),
        ("exile", player.exile),
        ("library", player.library),
        ("sideboard", player.sideboard),
        ("ante", player.ante),
        ("exiled with a permanent", &exiled_with),
    ];
    let mut marked = Vec::new();
    for (zone, entries) in zones {
        for (i, entry) in entries.iter().enumerate() {
            let DeckEntry { name, colors } = DeckEntry::read(entry);
            if colors == vellum_card::Colors::NONE {
                continue;
            }
            marked.push(Marked {
                zone,
                card: name,
                place: (entries[..i].iter())
                    .filter(|other| DeckEntry::read(other).name == name)
                    .count(),
                colors: (vellum_card::Colors::EACH.into_iter())
                    .zip(vellum_card::Colors::NAMES)
                    .filter(|&(color, _)| colors.intersects(color))
                    .map(|(_, name)| name.to_lowercase())
                    .collect(),
            });
        }
    }
    marked
}
