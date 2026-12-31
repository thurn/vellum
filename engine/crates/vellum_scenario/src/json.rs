//! The JSON dump of scenarios, for the oracle exporters (architecture §17.2).
//!
//! The scenario value types are `vellum_scenario_types`', which a card crate depends on and
//! which therefore knows no serializer. So this module
//! serializes them from outside: each has a mirror here, `…Def`, a serde remote definition
//! with the type's fields and the dump's attributes. The compiler holds a mirror to its type:
//! it reads every field it lists by name, and matches an enum's variants exhaustively.

use serde::ser::SerializeMap as _;
use serde::{Serialize, Serializer};
use vellum_card::PlayerDesignation;
use vellum_engine::card::{
    Castings, Colors, FaceIx, Keywords, ManaColor, ObjectAbility, Subtype, Subtypes, Types,
};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
mod dump;
mod fields;
pub use dump::{DumpOptions, dump_entry, entry_json, to_json};
mod marks;
pub(crate) use fields::{
    ability_ix, castings, face_ix, optional_purpose, optional_seat, optional_variant, purpose,
    seat, variant,
};
use vellum_scenario_types::{
    Action, Assertion, Counters, Ending, GameFormat, Permanent, PermanentState, Pick, PlayerSetup,
    Scenario, Setup, SharedSetup, SnapshotRef, SpellState,
};

/// A value type this module serializes through its mirror. Sealed: the mirrors are here.
pub trait Mirrored {
    #[doc(hidden)]
    fn mirror<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error>;
}

/// A scenario value as JSON, as the dump writes it: a [`Scenario`] as its name, setup and
/// actions, or one [`Action`].
pub struct Json<'a, T>(pub &'a T);

impl<T: Mirrored> Serialize for Json<'_, T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.mirror(s)
    }
}

macro_rules! mirrored {
    ($($type:ty => $mirror:ident),* $(,)?) => {$(
        impl Mirrored for $type {
            fn mirror<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                $mirror::serialize(self, s)
            }
        }
    )*};
}

mirrored! {
    Action => ActionDef,
    SnapshotRef => SnapshotRefDef,
    Counters => CountersDef,
    Permanent => PermanentDef,
    PlayerSetup => PlayerSetupDef,
    Scenario => ScenarioDef,
    SharedSetup => SharedSetupDef,
}

/// A list of mirrored values.
#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `serialize_with` calls
fn list<T: Mirrored, S: Serializer>(values: &&'static [T], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(values.iter().map(Json))
}

fn slice_is_empty<T>(slice: &&[T]) -> bool {
    slice.is_empty()
}

/// A player's supplements as their identifiers' numbers, each list in order.
fn supplement<S: Serializer>(
    value: &vellum_card::Supplement<'static>,
    s: S,
) -> Result<S::Ok, S::Error> {
    let mut map = s.serialize_map(Some(2))?;
    let prints: Vec<u16> = value.attractions.iter().map(|print| print.0).collect();
    let sheets: Vec<u8> = value.sheets.iter().map(|sheet| sheet.number()).collect();
    map.serialize_entry("attractions", &prints)?;
    map.serialize_entry("sheets", &sheets)?;
    map.end()
}

/// A player's permanents, plain and otherwise, in battlefield order.
fn all_permanents(player: &PlayerSetup) -> Vec<Permanent> {
    player.all_permanents().collect()
}

#[allow(clippy::ptr_arg)] // the signature `serialize_with` calls
fn permanent_list<S: Serializer>(values: &Vec<Permanent>, s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(values.iter().map(Json))
}

/// The setups of the players the game seats, in seat order.
fn seated(setup: &Setup) -> Vec<PlayerSetup> {
    setup.players().to_vec()
}

#[allow(clippy::ptr_arg)] // the signature `serialize_with` calls
fn players<S: Serializer>(players: &Vec<PlayerSetup>, s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(players.iter().map(Json))
}

/// The setup's format: `Constructed`, `SharedDeck` or `Commander`.
fn format_name(setup: &Setup) -> &'static str {
    match (setup.format, setup.shared) {
        (GameFormat::Commander, _) => "Commander",
        (GameFormat::Constructed, Some(_)) => "SharedDeck",
        (GameFormat::Constructed, None) => "Constructed",
    }
}

/// One record of a player's draft notes, as Forge's harness reads it.
struct Noted<'a>(&'a vellum_card::DraftNotes);

impl Serialize for Noted<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let notes = self.0;
        let mut out = s.serialize_struct("DraftNotes", 10)?;
        out.serialize_field("card", notes.card)?;
        out.serialize_field("names", notes.names)?;
        out.serialize_field("removed", &notes.removed)?;
        out.serialize_field("highest", &notes.highest)?;
        out.serialize_field("players", &notes.players)?;
        let colors = vellum_card::naming::colors(notes.colors).join(" ");
        out.serialize_field("colors", &colors)?;
        let types: Vec<&str> = notes.creature_types.iter().map(|t| t.name()).collect();
        out.serialize_field("creature_types", &types)?;
        out.serialize_field("removed_face_up", notes.removed_face_up)?;
        out.serialize_field("guessed", &notes.guessed)?;
        out.serialize_field("exiled", notes.exiled)?;
        out.end()
    }
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "the signature `serialize_with` calls"
)]
fn draft_notes<S: Serializer>(
    notes: &&'static [vellum_card::DraftNotes],
    s: S,
) -> Result<S::Ok, S::Error> {
    s.collect_seq(notes.iter().map(Noted))
}

/// The color a player chose for their commander, by name.
#[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
fn color_name<S: Serializer>(color: &vellum_card::Colors, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&vellum_card::naming::colors(*color).join(" "))
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
fn no_color(color: &vellum_card::Colors) -> bool {
    *color == vellum_card::Colors::NONE
}

/// The combat damage a player has been dealt by each seat's commander, as a list of
/// `{"commander": seat, "damage": n}` with an entry for each seat whose commander dealt any.
#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `serialize_with` calls
fn commander_damage<S: Serializer>(damage: &[u8; Seat::MAX], s: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Dealt {
        commander: u8,
        damage: u8,
    }
    s.collect_seq(
        Seat::ALL
            .into_iter()
            .zip(damage)
            .filter(|&(_, &damage)| damage > 0)
            .map(|(seat, &damage)| Dealt {
                commander: seat.get(),
                damage,
            }),
    )
}

#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `skip_serializing_if` calls
fn no_commander_damage(damage: &[u8; Seat::MAX]) -> bool {
    damage.iter().all(|&n| n == 0)
}

#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `skip_serializing_if` calls
fn is_zero(n: &u8) -> bool {
    *n == 0
}

#[allow(clippy::ref_option)] // the signature `serialize_with` calls
pub(crate) fn optional<T: Mirrored, S: Serializer>(
    value: &Option<T>,
    s: S,
) -> Result<S::Ok, S::Error> {
    value.as_ref().map(Json).serialize(s)
}

#[derive(Serialize)]
#[serde(remote = "Scenario")]
struct ScenarioDef {
    name: &'static str,
    #[serde(with = "SetupDef")]
    setup: Setup,
    #[serde(serialize_with = "list")]
    actions: &'static [Action],
    /// The oracles don't read it.
    #[serde(skip)]
    #[allow(dead_code)]
    interaction: &'static [&'static str],
}

#[derive(Serialize)]
#[serde(remote = "Setup")]
struct SetupDef {
    seed: u64,
    turn: u16,
    #[serde(serialize_with = "seat")]
    active: Seat,
    #[serde(serialize_with = "variant")]
    step: TurnStep,
    /// `Constructed`, `SharedDeck` or `Commander`.
    #[serde(getter = "format_name")]
    format: &'static str,
    /// One entry for each seat the game has, from 2 to 6.
    #[serde(getter = "seated", serialize_with = "players")]
    players: Vec<PlayerSetup>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "optional")]
    shared: Option<SharedSetup>,
    /// `day` or `night`, left out while it is neither.
    #[serde(skip_serializing_if = "is_neither", serialize_with = "time_of_day")]
    day_night: vellum_card::TimeOfDay,
    /// Whether the game is played for ante, left out where it isn't.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    ante: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `skip_serializing_if` calls
fn is_neither(time: &vellum_card::TimeOfDay) -> bool {
    *time == vellum_card::TimeOfDay::Neither
}

/// `day`, `night` or `neither`.
#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `serialize_with` calls
fn time_of_day<S: Serializer>(time: &vellum_card::TimeOfDay, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(match time {
        vellum_card::TimeOfDay::Day => "day",
        vellum_card::TimeOfDay::Night => "night",
        vellum_card::TimeOfDay::Neither => "neither",
    })
}

#[derive(Serialize)]
#[serde(remote = "SharedSetup")]
struct SharedSetupDef {
    #[serde(serialize_with = "marks::names")]
    library: &'static [&'static str],
    #[serde(serialize_with = "marks::names")]
    graveyard: &'static [&'static str],
}

#[derive(Serialize)]
#[serde(remote = "PlayerSetup")]
struct PlayerSetupDef {
    life: i16,
    #[serde(skip_serializing_if = "is_zero")]
    speed: u8,
    #[serde(skip_serializing_if = "slice_is_empty", serialize_with = "list")]
    counters: &'static [Counters],
    #[serde(serialize_with = "marks::names")]
    hand: &'static [&'static str],
    /// The plain permanents and the others together, as one list.
    #[serde(getter = "all_permanents", serialize_with = "permanent_list")]
    battlefield: Vec<Permanent>,
    #[serde(serialize_with = "marks::names")]
    graveyard: &'static [&'static str],
    #[serde(serialize_with = "marks::names")]
    exile: &'static [&'static str],
    /// The cards of the player in the ante zone at the start.
    #[serde(
        skip_serializing_if = "slice_is_empty",
        serialize_with = "marks::names"
    )]
    ante: &'static [&'static str],
    #[serde(
        skip_serializing_if = "slice_is_empty",
        serialize_with = "marks::names"
    )]
    sideboard: &'static [&'static str],
    #[serde(skip_serializing_if = "Option::is_none")]
    companion: Option<&'static str>,
    #[serde(
        skip_serializing_if = "vellum_card::Supplement::is_empty",
        serialize_with = "supplement"
    )]
    supplement: vellum_card::Supplement<'static>,
    /// What the player has just rolled to visit their Attractions.
    #[serde(skip_serializing_if = "Option::is_none")]
    visits: Option<u8>,
    #[serde(serialize_with = "marks::names")]
    library: &'static [&'static str],
    /// In a Commander game, the player's one or two commanders, wherever they start.
    #[serde(
        getter = "PlayerSetup::commander_cards",
        skip_serializing_if = "Vec::is_empty"
    )]
    commanders: Vec<&'static str>,
    /// The cards in the player's command zone at the start.
    #[serde(skip_serializing_if = "slice_is_empty")]
    command: &'static [&'static str],
    #[serde(skip_serializing_if = "no_color", serialize_with = "color_name")]
    commander_color: vellum_card::Colors,
    #[serde(
        skip_serializing_if = "<[_]>::is_empty",
        serialize_with = "draft_notes"
    )]
    draft_notes: &'static [vellum_card::DraftNotes],
    #[serde(skip_serializing_if = "is_zero")]
    commander_casts: u8,
    #[serde(
        skip_serializing_if = "no_commander_damage",
        serialize_with = "commander_damage"
    )]
    commander_damage: [u8; Seat::MAX],
    #[serde(skip_serializing_if = "is_zero")]
    ring_level: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    ring_bearer: Option<&'static str>,
    /// The cards whose player marked colors on them as they built the deck.
    #[serde(getter = "marks::of_player", skip_serializing_if = "Vec::is_empty")]
    deck_colors: Vec<marks::Marked>,
}

#[allow(clippy::struct_excessive_bools)] // the mirror of a type with as many
#[derive(Serialize)]
#[serde(remote = "Permanent")]
struct PermanentDef {
    #[serde(serialize_with = "marks::name")]
    card: &'static str,
    tapped: bool,
    #[serde(serialize_with = "face_ix")]
    face: FaceIx,
    #[serde(serialize_with = "optional")]
    counters: Option<Counters>,
    #[serde(
        skip_serializing_if = "<[_]>::is_empty",
        serialize_with = "marks::names"
    )]
    exiled_with: &'static [&'static str],
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    token: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    sick: bool,
}

#[derive(Serialize)]
#[serde(remote = "Counters")]
struct CountersDef {
    #[serde(serialize_with = "variant")]
    kind: CounterKind,
    count: u8,
}

#[derive(Serialize)]
#[serde(remote = "Action", tag = "action")]
pub(crate) enum ActionDef {
    PlayLand {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
    },
    Cast {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        #[serde(serialize_with = "face_ix")]
        face: FaceIx,
        #[serde(serialize_with = "castings")]
        costs: Castings,
    },
    Activate {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        #[serde(serialize_with = "ability_ix")]
        ability: ObjectAbility,
    },
    TurnFaceUp {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
    },
    Unlock {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        door: &'static str,
    },
    Companion {
        #[serde(serialize_with = "seat")]
        player: Seat,
    },
    PlotTop {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
    },
    CancelDelayed {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
    },
    EndEffect {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
    },
    PayLifeForMana {
        #[serde(serialize_with = "seat")]
        player: Seat,
        life: u8,
        #[serde(serialize_with = "variant")]
        color: ManaColor,
    },
    Resolve,
    Concede {
        #[serde(serialize_with = "seat")]
        player: Seat,
    },
    Answer {
        #[serde(serialize_with = "seat")]
        player: Seat,
        #[serde(serialize_with = "variant")]
        kind: DecisionKind,
        #[serde(with = "PickDef")]
        pick: Pick,
    },
    AdvanceTo {
        turn: u16,
        #[serde(serialize_with = "variant")]
        step: TurnStep,
    },
    Assert {
        #[serde(with = "AssertionDef")]
        assertion: Assertion,
    },
}

#[derive(Serialize)]
#[serde(remote = "Pick", tag = "pick")]
enum PickDef {
    Pass,
    Card {
        card: &'static str,
    },
    Trigger {
        card: &'static str,
        ability: u8,
    },
    Band {
        card: &'static str,
        first: Option<&'static str>,
    },
    AttackAll {
        card: &'static str,
    },
    Cast {
        card: &'static str,
        #[serde(serialize_with = "face_ix")]
        face: FaceIx,
        #[serde(serialize_with = "castings")]
        costs: Castings,
    },
    Number {
        n: u64,
    },
    Yes,
    No,
    Keep,
    Mulligan,
    FreeMulligan,
    Done,
    Player {
        #[serde(serialize_with = "seat")]
        player: Seat,
    },
    DefendingPlayer,
    Plan {
        i: u16,
    },
    Named {
        name: &'static str,
    },
    Door {
        card: &'static str,
        door: &'static str,
    },
}

/// Colors as the names of each, white first ([`Colors::NAMES`]).
#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `serialize_with` calls
fn color_names<S: Serializer>(colors: &Colors, s: S) -> Result<S::Ok, S::Error> {
    let each = Colors::EACH.iter().zip(Colors::NAMES);
    s.collect_seq(
        each.filter(|(c, _)| colors.intersects(**c))
            .map(|(_, name)| name),
    )
}

#[derive(Serialize)]
#[serde(remote = "SnapshotRef")]
pub(crate) struct SnapshotRefDef {
    #[serde(serialize_with = "variant")]
    zone: Zone,
    #[serde(serialize_with = "seat")]
    player: Seat,
    name: Option<&'static str>,
    index: u16,
}

#[derive(Serialize)]
#[serde(remote = "SpellState")]
struct SpellStateDef {
    #[serde(serialize_with = "color_names")]
    colors: Colors,
    #[serde(serialize_with = "type_names")]
    types: Types,
    #[serde(serialize_with = "subtype_names")]
    subtypes: Subtypes,
    all_creature_types: bool,
    mana_value: u32,
    pt: Option<(i16, i16)>,
}

fn every_nonbasic_land_subtypes() -> Subtypes {
    let mut all = Subtypes::NONE;
    for i in 0..vellum_engine::chosen::NONBASIC_LAND_TYPE_COUNT {
        if let Some(subtype) = vellum_engine::chosen::nonbasic_land_type(i) {
            all = all.with(subtype);
        }
    }
    all
}

#[derive(Serialize)]
struct PermanentStateJson {
    #[serde(serialize_with = "color_names")]
    colors: Colors,
    #[serde(serialize_with = "type_names")]
    types: Types,
    #[serde(serialize_with = "subtype_names")]
    subtypes: Subtypes,
    all_creature_types: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    all_nonbasic_land_types: bool,
    #[serde(serialize_with = "keyword_names")]
    keywords: Keywords,
    damage: u8,
    #[serde(serialize_with = "optional")]
    attached_to: Option<SnapshotRef>,
    #[serde(
        serialize_with = "optional_seat",
        skip_serializing_if = "Option::is_none"
    )]
    enchanted_player: Option<Seat>,
    pt: Option<(i16, i16)>,
}

fn permanent_state_json<S: Serializer>(state: &PermanentState, s: S) -> Result<S::Ok, S::Error> {
    let every = every_nonbasic_land_subtypes();
    let all_nonbasic_land_types = state.subtypes.contains_all(every);
    let subtypes = if all_nonbasic_land_types {
        state.subtypes.minus(every)
    } else {
        state.subtypes
    };
    PermanentStateJson {
        colors: state.colors,
        types: state.types,
        subtypes,
        all_creature_types: state.all_creature_types,
        all_nonbasic_land_types,
        keywords: state.keywords,
        damage: state.damage,
        attached_to: state.attached_to,
        enchanted_player: state.enchanted_player,
        pt: state.pt,
    }
    .serialize(s)
}

#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `serialize_with` calls
fn type_names<S: Serializer>(types: &Types, s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(
        Types::NAMED
            .iter()
            .filter(|(flag, _)| types.contains(*flag))
            .map(|(_, name)| name),
    )
}

fn subtype_names<S: Serializer>(subtypes: &Subtypes, s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(subtypes.iter().map(Subtype::name))
}

#[allow(clippy::trivially_copy_pass_by_ref)] // the signature `serialize_with` calls
fn keyword_names<S: Serializer>(keywords: &Keywords, s: S) -> Result<S::Ok, S::Error> {
    // The intrinsic abilities of basic land types, "This creature can't block" and "can't be the
    // target of nongreen spells ..." have no keyword in either oracle.
    let ours = Keywords::INTRINSIC_MANA
        .union(Keywords::CANT_BLOCK)
        .union(Keywords::UNTARGETABLE_BY_NONGREEN);
    let named = |flag| keywords.minus(ours).contains(flag);
    s.collect_seq(
        Keywords::NAMED
            .iter()
            .filter(|(flag, _)| named(*flag))
            .map(|(_, name)| name),
    )
}

#[derive(Serialize)]
#[serde(remote = "Assertion", tag = "assert")]
enum AssertionDef {
    RingLevel {
        #[serde(serialize_with = "seat")]
        player: Seat,
        level: u8,
    },
    RingBearer {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: Option<&'static str>,
    },
    /// `day`, `night` or `neither`.
    DayNight {
        #[serde(serialize_with = "time_of_day")]
        time: vellum_card::TimeOfDay,
    },
    Designation {
        #[serde(serialize_with = "seat")]
        player: Seat,
        #[serde(serialize_with = "variant")]
        designation: PlayerDesignation,
        held: bool,
    },
    Life {
        #[serde(serialize_with = "seat")]
        player: Seat,
        life: i16,
    },
    Speed {
        #[serde(serialize_with = "seat")]
        player: Seat,
        speed: u8,
    },
    Count {
        #[serde(serialize_with = "seat")]
        player: Seat,
        #[serde(serialize_with = "variant")]
        zone: Zone,
        card: Option<&'static str>,
        count: u8,
    },
    CommanderDamage {
        #[serde(serialize_with = "seat")]
        victim: Seat,
        #[serde(serialize_with = "seat")]
        commander: Seat,
        damage: u8,
    },
    Tapped {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        count: u8,
    },
    TappedMana {
        #[serde(serialize_with = "seat")]
        player: Seat,
        count: u8,
    },
    Decision {
        #[serde(serialize_with = "seat")]
        player: Seat,
        #[serde(serialize_with = "variant")]
        kind: DecisionKind,
        candidates: u8,
    },
    CastAvailable {
        #[serde(serialize_with = "seat")]
        player: Seat,
        #[serde(serialize_with = "variant")]
        zone: Zone,
        card: &'static str,
        available: bool,
    },
    ActivationAvailable {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        available: bool,
    },
    Outcome {
        #[serde(with = "EndingDef")]
        outcome: Ending,
    },
    Controls {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        count: u8,
    },
    FaceDown {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        count: u8,
    },
    Attacking {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        count: u8,
    },
    Pt {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        token: bool,
        power: i16,
        toughness: i16,
    },
    Creature {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        creature: bool,
    },
    Monstrous {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        monstrous: bool,
    },
    Subtype {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        #[serde(serialize_with = "variant")]
        subtype: Subtype,
        has: bool,
    },
    Counters {
        #[serde(serialize_with = "seat")]
        player: Seat,
        card: &'static str,
        #[serde(serialize_with = "variant")]
        kind: CounterKind,
        count: u8,
    },
    PlayerCounters {
        #[serde(serialize_with = "seat")]
        player: Seat,
        #[serde(serialize_with = "variant")]
        kind: CounterKind,
        count: u32,
    },
    Colors {
        #[serde(serialize_with = "seat")]
        player: Seat,
        #[serde(serialize_with = "variant")]
        zone: Zone,
        card: &'static str,
        #[serde(serialize_with = "color_names")]
        colors: Colors,
    },
    PtIn {
        #[serde(serialize_with = "seat")]
        player: Seat,
        #[serde(serialize_with = "variant")]
        zone: Zone,
        card: &'static str,
        power: i16,
        toughness: i16,
    },
    PermanentState {
        #[serde(with = "SnapshotRefDef")]
        object: SnapshotRef,
        #[serde(serialize_with = "permanent_state_json")]
        state: PermanentState,
    },
    ManaValue {
        #[serde(with = "SnapshotRefDef")]
        object: SnapshotRef,
        value: u8,
    },
    SpellState {
        depth: u16,
        #[serde(with = "SpellStateDef")]
        state: SpellState,
    },
    StackObject {
        depth: u16,
        name: &'static str,
        spell: bool,
        #[serde(serialize_with = "seat")]
        controller: Seat,
    },
    Stack {
        count: u8,
    },
    Library {
        #[serde(serialize_with = "seat")]
        player: Seat,
        top: &'static [&'static str],
    },
    ManaPool {
        #[serde(serialize_with = "seat")]
        player: Seat,
        amounts: [u8; 6],
    },
    Mana {
        #[serde(serialize_with = "seat")]
        player: Seat,
        #[serde(serialize_with = "variant")]
        color: ManaColor,
        amount: u8,
    },
}

#[derive(Serialize)]
#[serde(remote = "Ending", tag = "ending")]
enum EndingDef {
    InProgress,
    Win {
        #[serde(serialize_with = "seat")]
        player: Seat,
    },
    Draw,
}

/// A pick as the scenario vocabulary writes it, or null.
#[allow(clippy::ref_option)] // the signature `serialize_with` calls
pub(crate) fn optional_pick<S: Serializer>(pick: &Option<Pick>, s: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Written(#[serde(with = "PickDef")] Pick);
    match *pick {
        Some(pick) => s.serialize_some(&Written(pick)),
        None => s.serialize_none(),
    }
}
