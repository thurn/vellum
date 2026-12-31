//! The mirrors of the assertions.

use serde::Serialize;

use super::{
    Assertion, Colors, CounterKind, DecisionKind, Ending, ManaColor, PermanentState,
    PlayerDesignation, Seat, SnapshotRef, SnapshotRefDef, SpellState, SpellStateDef, Subtype, Zone,
    color_names, permanent_state_json, seat, time_of_day, variant,
};

#[derive(Serialize)]
#[serde(remote = "Assertion", tag = "assert")]
pub(super) enum AssertionDef {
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
    TeamWon {
        #[serde(serialize_with = "seat")]
        player: Seat,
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
