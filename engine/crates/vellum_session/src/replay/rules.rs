//! How a replay file states its [`ReplayFile::format`](super::ReplayFile::format): one of three
//! frozen names or, since version 24, an object with every field of [`FormatRules`].
//!
//! The kernel has no dependencies, so the types here mirror its own for serde. A field or variant
//! added to a kernel type does not compile until its mirror has it. Such a change also changes the
//! file, so it needs a new [`FORMAT_VERSION`](super::FORMAT_VERSION) and a migration.

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use vellum_engine::{Format, Seat};
use vellum_module::{
    DeckRoles, FormatRules, Mulligan, SeatRange, StartingLife, StartingPlayer, TeamHands,
    TeamRules, Teams, ZoneRule,
};

/// Frozen names for the rules recorded in existing replay files.
const NAMES: [(&str, Format); 3] = [
    ("constructed", Format::CONSTRUCTED),
    (vellum_protocol::DANDAN_MODE, Format::shared_deck()),
    (vellum_protocol::COMMANDER_FORMAT, Format::commander()),
];

/// Whether `id` is a frozen name, which only its own rules may use.
pub(super) fn known(id: &str) -> bool {
    NAMES.iter().any(|&(name, _)| name == id)
}

/// The frozen name of `format`, if it has one.
pub(super) fn id(format: Format) -> Option<&'static str> {
    NAMES
        .iter()
        .find(|(_, f)| *f == format)
        .map(|&(name, _)| name)
}

pub(super) fn serialize<S: Serializer>(format: &Format, out: S) -> Result<S::Ok, S::Error> {
    match id(*format) {
        Some(name) => out.serialize_str(name),
        None => RulesFile::serialize(&format.rules(), out),
    }
}

pub(super) fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<Format, D::Error> {
    let saved = serde_json::Value::deserialize(input)?;
    if let Some(name) = saved.as_str() {
        return NAMES
            .iter()
            .find(|(n, _)| *n == name)
            .map(|&(_, format)| format)
            .ok_or_else(|| de::Error::custom(format!("no format is named {name:?}")));
    }
    let refused = |reason: &dyn std::fmt::Display| {
        de::Error::custom(format!("the replay's rules can't be read: {reason}"))
    };
    let rules = RulesFile::deserialize(&saved).map_err(|e| refused(&e))?;
    Format::checked(rules).map_err(|reason| refused(&reason))
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "FormatRules", rename_all = "camelCase", deny_unknown_fields)]
struct RulesFile {
    #[serde(with = "ZonesFile")]
    zones: ZoneRule,
    #[serde(with = "MulliganFile")]
    mulligan: Mulligan,
    #[serde(with = "SeatsFile")]
    seats: SeatRange,
    #[serde(with = "LifeFile")]
    starting_life: StartingLife,
    #[serde(with = "DecksFile")]
    decks: DeckRoles,
    // Serde reads an absent `Option` as `None` unless the field names its reader.
    #[serde(deserialize_with = "Option::deserialize")]
    minimum_deck: Option<u16>,
    maximum_sideboard: u8,
    #[serde(deserialize_with = "Option::deserialize")]
    commander_damage: Option<u8>,
    poison: u8,
    #[serde(with = "StartsFile")]
    starts: StartingPlayer,
    #[serde(with = "TeamsFile")]
    teams: Teams,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ZoneRule", rename_all = "camelCase")]
enum ZonesFile {
    PerPlayer,
    SharedLibraryAndGraveyard,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Mulligan", rename_all = "camelCase")]
enum MulliganFile {
    London,
    LondonWithFreeRedraw,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "SeatRange", deny_unknown_fields)]
struct SeatsFile {
    min: u8,
    max: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "StartingLife", rename_all = "camelCase")]
enum LifeFile {
    Each(i16),
    BySeat([i16; Seat::MAX]),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "DeckRoles", rename_all = "camelCase")]
enum DecksFile {
    Library,
    LibraryAndSideboard,
    SharedLibrary,
    CommanderAndLibrary,
    CommanderLibraryAndCompanion,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "StartingPlayer", rename_all = "camelCase")]
enum StartsFile {
    PlayOrDraw,
    MiddleOfRandomTeam,
    Seat(#[serde(serialize_with = "write_seat", deserialize_with = "read_seat")] Seat),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Teams", rename_all = "camelCase")]
enum TeamsFile {
    None,
    Of(#[serde(with = "TeamRulesFile")] TeamRules),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "TeamRules", rename_all = "camelCase", deny_unknown_fields)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "it mirrors the kernel's type field by field"
)]
struct TeamRulesFile {
    of_seat: [u8; Seat::MAX],
    shared_turns: bool,
    shared_totals: bool,
    leaders: [bool; Seat::MAX],
    #[serde(with = "HandsFile")]
    hands: TeamHands,
    first_team_skips_draw: bool,
    deploy_creatures: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "TeamHands", rename_all = "camelCase")]
enum HandsFile {
    Hidden,
    Neighbors,
    All,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn write_seat<S: Serializer>(seat: &Seat, out: S) -> Result<S::Ok, S::Error> {
    out.serialize_u8(seat.get())
}

fn read_seat<'de, D: Deserializer<'de>>(input: D) -> Result<Seat, D::Error> {
    let seat = u8::deserialize(input)?;
    Seat::try_new(seat).ok_or_else(|| de::Error::custom(format!("there is no seat {seat}")))
}
