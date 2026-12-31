//! Card lines shared by captures and authored tables, and the views used for playback.

#[cfg(feature = "stories")]
mod authored;

use game_hud::labels::GAME_LABELS;
use game_table::table::Place;
use game_table::table::labels::{PHASED_OUT, PICKED, TAPPED};
use kit_frame::frame::StateBits;
use kit_probe::agent::line::{parse_states, quoted_name};
use vellum_protocol::card_records::PrintingIx;
use vellum_protocol::ipc::{CARD_RECORDS, FixtureMessage};
#[cfg(feature = "stories")]
use vellum_protocol::protocol::RowName;
use vellum_protocol::protocol::{Counter, CounterView, PowerToughness, Side, ZoneName};
use vellum_protocol::{GameUpdate, PlayerView, SessionId};

use super::records::placeholder_records;

/// The initial view and the view that arrives with each successive script.
/// The `stories` feature controls how these views are built. Playback needs only the protocol.
#[derive(Clone, Debug, PartialEq)]
pub struct TableStory {
    pub views: Vec<PlayerView>,
    pub actions: Vec<String>,
    pub feature: Option<String>,
    /// Further messages of the recording after its views, each a `message <json>` line: the
    /// session's answers to commands the story's actions send, or the host's events.
    pub extra: Vec<FixtureMessage>,
}

impl TableStory {
    /// The messages the replay driver needs to play this story using its generated faces.
    #[must_use]
    pub fn messages(&self) -> Vec<FixtureMessage> {
        let mut messages = vec![FixtureMessage::response(
            CARD_RECORDS,
            &placeholder_records(&self.views),
        )];
        messages.extend(self.views.iter().map(|view| {
            FixtureMessage::game_update(&GameUpdate {
                session: SessionId(1),
                view: view.clone(),
            })
        }));
        messages.extend(self.extra.iter().cloned());
        messages
    }
}

struct Card {
    name: Option<String>,
    slot: Option<u16>,
    zone: ZoneName,
    #[cfg(feature = "stories")]
    side: Side,
    #[cfg(feature = "stories")]
    row: Option<RowName>,
    count: u32,
    states: StateBits,
    really: Option<String>,
    #[cfg(feature = "stories")]
    power_toughness: Option<PowerToughness>,
    #[cfg(feature = "stories")]
    token: bool,
    /// A card of an opponent's hand that you may play, from `playable`.
    #[cfg(feature = "stories")]
    playable: bool,
    /// The card it is attached to, from `on(#N)`.
    #[cfg(feature = "stories")]
    attached: Option<u16>,
    /// The printing the card shows, from `printing(N)`, an index into the printing records.
    #[cfg(feature = "stories")]
    printing: Option<PrintingIx>,
    /// The numbers lit up on an Attraction, from `lights(26)`, as `AttractionView` keeps them.
    #[cfg(feature = "stories")]
    lights: Option<u8>,
    /// Its counters, from `counters(+2,-1,flying)`.
    #[cfg(feature = "stories")]
    counters: Vec<CounterView>,
    /// Marked damage, from `damage(N)`.
    #[cfg(feature = "stories")]
    damage: i32,
}

impl Card {
    fn parse(mut text: &str) -> Result<Self, String> {
        let name = if let Some(quoted) = text.strip_prefix('"') {
            let (name, rest) = quoted_name(quoted).ok_or("the card name's quote is not closed")?;
            text = rest;
            Some(name)
        } else {
            None
        };
        let (first, rest) = word(text);
        let (slot, place, tail) = if let Some(number) = first.strip_prefix('#') {
            let slot = number
                .parse()
                .map_err(|_| "a card id must be between #0 and #65535")?;
            let (place, tail) = word(rest);
            (Some(slot), place, tail)
        } else {
            (None, first, rest)
        };
        let (place, stack_side) = if place == "stack.theirs" {
            ("stack", Side::OPPONENT)
        } else {
            (place, Side::YOU)
        };
        let (zone, side, row) = match Place::from_label(place) {
            Some(Place::Card { zone, side, row }) => (zone, side, row),
            Some(Place::SharedPile(zone)) => (zone, Side::YOU, None),
            _ => return Err(format!("{place:?} is not a card's zone")),
        };
        if row.is_some() && zone != ZoneName::Battlefield {
            return Err("only a battlefield place takes a row".to_owned());
        }
        let side = if zone == ZoneName::Stack {
            stack_side
        } else {
            side
        };
        // Pasted tree lines have two geometry words before the states. Placement recomputes them.
        let (first, rest) = word(tail);
        let tail = if first.contains(',') {
            word(rest).1
        } else {
            tail
        };
        let (power_toughness, tail) = read_stats(tail)?;
        let (damage, tail) = read_damage(tail)?;
        let (counters, tail) = read_counters(tail)?;
        let (token, tail) = match word(tail) {
            ("token", rest) => (true, rest),
            _ => (false, tail),
        };
        let (playable, tail) = match word(tail) {
            ("playable", rest) => (true, rest),
            _ => (false, tail),
        };
        let (attached, tail) = read_attached(tail)?;
        let (printing, tail) = read_printing(tail)?;
        let (lights, tail) = read_lights(tail)?;
        #[cfg(not(feature = "stories"))]
        let _ = (
            side,
            power_toughness,
            damage,
            counters,
            token,
            playable,
            attached,
            printing,
            lights,
        );
        let (states, count) = repeat(tail)?;
        let mut card = Self {
            name,
            slot,
            zone,
            #[cfg(feature = "stories")]
            side,
            #[cfg(feature = "stories")]
            row,
            count,
            states: StateBits::default(),
            really: None,
            #[cfg(feature = "stories")]
            power_toughness,
            #[cfg(feature = "stories")]
            token,
            #[cfg(feature = "stories")]
            playable,
            #[cfg(feature = "stories")]
            attached,
            #[cfg(feature = "stories")]
            printing,
            #[cfg(feature = "stories")]
            lights,
            #[cfg(feature = "stories")]
            counters,
            #[cfg(feature = "stories")]
            damage,
        };
        card.apply_states(states)?;
        Ok(card)
    }

    fn apply_states(&mut self, states: &str) -> Result<(), String> {
        for state in parse_states(states, &GAME_LABELS)? {
            let bit = match state.as_str() {
                "tapped" => TAPPED,
                "face-down" => StateBits::FACE_DOWN,
                "phased-out" => PHASED_OUT,
                "picked" => PICKED,
                text => {
                    if let Some(text) = text.strip_prefix("copy(\"") {
                        self.really = quoted_name(text).map(|(name, _)| name);
                    }
                    continue;
                }
            };
            self.states.0 |= bit;
        }
        Ok(())
    }
}

/// A leading `on(#N)` word, the slot of the card this one is attached to, and what follows.
fn read_attached(tail: &str) -> Result<(Option<u16>, &str), String> {
    let (first, rest) = word(tail);
    let Some(id) = (first.strip_prefix("on(#")).and_then(|s| s.strip_suffix(')')) else {
        return Ok((None, tail));
    };
    let id = (id.parse())
        .map_err(|_| "the card an on(#N) names must be between #0 and #65535".to_owned())?;
    Ok((Some(id), rest))
}

/// A leading `printing(N)` word, the index of the printing the card shows, and what follows.
fn read_printing(tail: &str) -> Result<(Option<PrintingIx>, &str), String> {
    let (first, rest) = word(tail);
    let Some(value) = (first.strip_prefix("printing(")).and_then(|s| s.strip_suffix(')')) else {
        return Ok((None, tail));
    };
    let ix = (value.parse()).map_err(|_| "write a card's printing as printing(3)".to_owned())?;
    Ok((Some(PrintingIx(ix)), rest))
}

/// Reads the numbers lit up on an Attraction, a digit each: `lights(26)`.
fn read_lights(tail: &str) -> Result<(Option<u8>, &str), String> {
    let Some((digits, rest)) = tail
        .strip_prefix("lights(")
        .and_then(|value| value.split_once(')'))
    else {
        return Ok((None, tail));
    };
    let lights = digits.bytes().try_fold(0, |lights, digit| match digit {
        b'1'..=b'6' => Ok(lights | 1 << (digit - b'1')),
        _ => Err("lights takes digits from 1 to 6".to_owned()),
    })?;
    Ok((Some(lights), rest.trim_start()))
}

/// A leading `counters(+2,-1,flying)` word, and what follows. Each `+N` is that many +1/+1
/// counters, each `-N` that many -1/-1 counters, and each other word one counter of the kind
/// the protocol gives that name, such as `firstStrike`.
fn read_counters(tail: &str) -> Result<(Vec<CounterView>, &str), String> {
    let (first, rest) = word(tail);
    let Some(value) = (first.strip_prefix("counters(")).and_then(|s| s.strip_suffix(')')) else {
        return Ok((Vec::new(), tail));
    };
    let why = || "write a card's counters as counters(+2,-1,flying)".to_owned();
    let counter = |part: &str| -> Result<CounterView, String> {
        let (kind, count) = match part.split_at_checked(1) {
            Some(("+", count)) => (Counter::PlusOne, count),
            Some(("-", count)) => (Counter::MinusOne, count),
            _ => {
                let kind = serde_json::from_value(part.into()).map_err(|_| why())?;
                return Ok(CounterView { kind, count: 1 });
            }
        };
        let count = count.parse().map_err(|_| why())?;
        Ok(CounterView { kind, count })
    };
    Ok((
        value.split(',').map(counter).collect::<Result<_, _>>()?,
        rest,
    ))
}

/// A leading `damage(2)` word, the card's marked damage, and what follows.
fn read_damage(tail: &str) -> Result<(i32, &str), String> {
    let (first, rest) = word(tail);
    let Some(text) = (first.strip_prefix("damage(")).and_then(|s| s.strip_suffix(')')) else {
        return Ok((0, tail));
    };
    let damage = text
        .parse::<i32>()
        .ok()
        .filter(|&damage| damage >= 0)
        .ok_or_else(|| "write card damage as damage(2)".to_owned())?;
    Ok((damage, rest))
}

/// A leading `stats(2/2)` word, the card's power and toughness, and what follows.
fn read_stats(tail: &str) -> Result<(Option<PowerToughness>, &str), String> {
    let (first, rest) = word(tail);
    let Some(text) = (first.strip_prefix("stats(")).and_then(|s| s.strip_suffix(')')) else {
        return Ok((None, tail));
    };
    let why = || "write card stats as stats(2/2)".to_owned();
    let (power, toughness) = text.split_once('/').ok_or_else(why)?;
    let stats = PowerToughness {
        power: power.parse().map_err(|_| why())?,
        toughness: toughness.parse().map_err(|_| why())?,
    };
    Ok((Some(stats), rest))
}

fn word(text: &str) -> (&str, &str) {
    text.trim_start()
        .split_once(char::is_whitespace)
        .map_or_else(
            || (text.trim_start(), ""),
            |(word, rest)| (word, rest.trim_start()),
        )
}

fn repeat(text: &str) -> Result<(&str, u32), String> {
    let (states, last) = text.rsplit_once(char::is_whitespace).unwrap_or(("", text));
    let Some(count) = last.strip_prefix('x') else {
        return Ok((text, 1));
    };
    Ok((states, repeat_count(count)?))
}

fn repeat_count(text: &str) -> Result<u32, String> {
    text.parse()
        .ok()
        .filter(|&count| (1..=65_536).contains(&count))
        .ok_or_else(|| "a repeat count must be between 1 and 65536".to_owned())
}

pub(super) fn read_capture_card(text: &str) -> Result<serde_json::Value, String> {
    let detail = text
        .strip_prefix('"')
        .and_then(quoted_name)
        .map_or(text, |(_, rest)| rest);
    let separator = detail
        .find(" | ")
        .ok_or("a captured card needs its protocol details after |")?;
    let (line, extra) = text.split_at(text.len() - detail.len() + separator);
    let extra = &extra[3..];
    let card = Card::parse(line)?;
    let slot = card
        .slot
        .filter(|_| card.count == 1)
        .ok_or("a captured card needs a slot and cannot repeat")?;
    let mut data: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(extra).map_err(|error| error.to_string())?;
    data.insert("slot".to_owned(), slot.into());
    data.insert("name".to_owned(), card.name.into());
    data.insert(
        "zone".to_owned(),
        serde_json::to_value(card.zone).map_err(|error| error.to_string())?,
    );
    data.insert("tapped".to_owned(), card.states.has(TAPPED).into());
    Ok(data.into())
}
