//! Build protocol views from authored table lines. Only tools and tests have a view builder.

use std::collections::{BTreeMap, BTreeSet};

use game_table::table::labels::{PHASED_OUT, PICKED, TAPPED};
use kit_frame::frame::StateBits;
use vellum_protocol::PlayerView;
use vellum_protocol::protocol::{
    AttractionView, CardType, Facing, ObjectId, PlayerState, RowName, SharedPiles, Side, StackItem,
    Status, ZoneName,
};
use vellum_protocol::script::{Reset, Script, Table, replay, time_script};
use vellum_protocol::testing::{self, ViewBuilder};

use super::{Card, TableStory, repeat_count};

impl TableStory {
    pub(in crate::story) fn parse(
        lines: &[(usize, &str)],
        feature: Option<&str>,
    ) -> Result<Self, String> {
        let mut builder = ViewBuilder::new();
        let mut slots = Slots::default();
        let mut life = vec![20; 2];
        let mut stack = Stack::default();
        let mut decision = None;
        let mut status = None;
        let mut match_view = None;
        let mut settlement = Vec::new();
        let mut handling = None;
        let mut scripts = Vec::new();
        let mut neutral = false;
        let mut shared = false;
        let mut actions = Vec::new();
        let mut attractions = Vec::new();
        let mut battlefield_order = false;
        let mut extra = Vec::new();
        let mut lines = lines.iter();

        while let Some(&(index, line)) = lines.next() {
            let (kind, value) = line.split_once(' ').unwrap_or((line, ""));
            let why = |error| format!("line {index}: {error}");
            let json = |error: serde_json::Error| why(error.to_string());
            match kind {
                "card" => {
                    let card = Card::parse(value).map_err(why)?;
                    add_card(&card, &mut builder, &mut slots, &mut stack).map_err(why)?;
                }
                "first-slot" if slots.ids.is_empty() => {
                    slots.next = u32::from(value.parse::<u16>().map_err(|_| {
                        why("the first slot must be between 0 and 65535".to_owned())
                    })?);
                }
                "repeat" => {
                    let count = repeat_count(value).map_err(why)?;
                    let cards = repeat_cards(&mut lines).map_err(why)?;
                    for _ in 0..count {
                        for card in &cards {
                            add_card(card, &mut builder, &mut slots, &mut stack).map_err(why)?;
                        }
                    }
                }
                "ability" => stack.ability(value).map_err(why)?,
                "spell" => stack.spell(value).map_err(why)?,
                "life" => read_life(&mut life, value).map_err(why)?,
                "attractions" => read_attractions(&mut attractions, value).map_err(why)?,
                "neutral" if value.is_empty() => neutral = true,
                "shared" if value.is_empty() => shared = true,
                "action" if !value.is_empty() => actions.push(value.to_owned()),
                "message" => {
                    extra.push(game_json::message_text(value).map_err(json)?);
                }
                "battlefield-order" if value.is_empty() => battlefield_order = true,
                "handling" if handling.is_none() => {
                    handling = Some(game_json::handling_text(value).map_err(json)?);
                }
                "prompt" if decision.is_none() => {
                    decision = Some(game_json::decision_text(value).map_err(json)?);
                }
                // A shortcut proposal's state, `proposed` or `awaitingResponses`, as the
                // protocol writes a `Status`.
                "status" if status.is_none() => {
                    status = Some(game_json::status_text(value).map_err(json)?);
                }
                "match" if match_view.is_none() => {
                    match_view = Some(game_json::match_text(value).map_err(json)?);
                }
                // The cards whose owner a finished game changed, a list of `TransferView`.
                "settlement" if settlement.is_empty() => {
                    settlement = game_json::settlement_text(value).map_err(json)?;
                }
                "script" => scripts.push(read_script(&mut lines, value).map_err(why)?),
                _ => return Err(why(format!("unknown or repeated table input {kind:?}"))),
            }
        }

        let mut start = builder.build();
        slots.apply(&mut start);
        if shared {
            share_piles(&mut start);
        }
        stack.finish(&mut start)?;
        seat_players(&mut start, life, attractions)?;
        let mut views = play_views(start, scripts, neutral, battlefield_order)?;
        let end = views.last_mut().expect("a table story ends with a view");
        if let Some(decision) = decision {
            end.status = Status::Deciding { decision };
        }
        if let Some(status) = status {
            end.status = status;
        }
        end.handling = handling;
        end.settlement = settlement;
        end.match_view = match_view;
        Ok(Self {
            views,
            actions,
            feature: feature.map(str::to_owned),
            extra,
        })
    }
}

/// The script of a `script` line, or of the block under it, and whether its steps run together.
fn read_script(
    lines: &mut std::slice::Iter<'_, (usize, &str)>,
    value: &str,
) -> Result<(Script, bool), String> {
    let together = value == "together";
    let source = if value.is_empty() || together {
        block(lines, "end-script")?
            .into_iter()
            .map(|(_, line)| line)
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        value.to_owned()
    };
    let script = game_json::script_text(&source).map_err(|error| error.to_string())?;
    Ok((script, together))
}

/// Makes the two players' libraries and graveyards of `start` one shared library and one
/// shared graveyard, as in the shared-deck format.
fn share_piles(start: &mut PlayerView) {
    let mut library = std::mem::take(&mut start.players.you_mut().library);
    library.extend(std::mem::take(
        &mut start.players.at_mut(Side::OPPONENT).library,
    ));
    let mut graveyard = std::mem::take(&mut start.players.you_mut().graveyard);
    graveyard.extend(std::mem::take(
        &mut start.players.at_mut(Side::OPPONENT).graveyard,
    ));
    start.shared = Some(SharedPiles { library, graveyard });
}

fn play_views(
    mut start: PlayerView,
    scripts: Vec<(Script, bool)>,
    neutral: bool,
    battlefield_order: bool,
) -> Result<Vec<PlayerView>, String> {
    if neutral {
        let neutral = PlayerView::neutral(PlayerState::neutral(20), PlayerState::neutral(20));
        start.turn = neutral.turn;
        start.stops = neutral.stops;
    }
    let mut table = replay(
        Table::of(&start),
        start
            .script
            .as_ref()
            .expect("the initial view resets the table"),
    )
    .map_err(|error| format!("script: {error}"))?;
    let mut views = vec![start];
    for (script, together) in scripts {
        let previous = views.last().expect("a table story starts with a view");
        let (mut view, after) = play(previous, table, script, together)?;
        if battlefield_order {
            order_objects(&mut view);
        }
        views.push(view);
        table = after;
    }
    if !neutral && views.len() > 1 {
        views[0].status = Status::Playing;
    }
    Ok(views)
}

fn add_card(
    card: &Card,
    builder: &mut ViewBuilder,
    slots: &mut Slots,
    stack: &mut Stack,
) -> Result<(), String> {
    if card.zone == ZoneName::Stack {
        stack.size += card.count as usize;
    }
    card.add(builder, slots)
}

fn repeat_cards(lines: &mut std::slice::Iter<'_, (usize, &str)>) -> Result<Vec<Card>, String> {
    block(lines, "end-repeat")?
        .into_iter()
        .map(|(index, line)| {
            let card = line
                .strip_prefix("card ")
                .ok_or_else(|| format!("line {index}: a repeat group takes card lines"))?;
            Card::parse(card).map_err(|error| format!("line {index}: {error}"))
        })
        .collect()
}

fn block<'a>(
    lines: &mut std::slice::Iter<'_, (usize, &'a str)>,
    end: &str,
) -> Result<Vec<(usize, &'a str)>, String> {
    let mut group = Vec::new();
    for &(index, line) in lines {
        if line == end {
            return Ok(group);
        }
        group.push((index, line));
    }
    Err(format!("a block needs a closing {end} line"))
}

#[derive(Default)]
struct Stack {
    size: usize,
    abilities: Vec<(usize, u32, StackItem)>,
    spells: Vec<StackItem>,
}

impl Stack {
    fn ability(&mut self, text: &str) -> Result<(), String> {
        let (id, item) = text
            .split_once(' ')
            .ok_or("write ability <id> <StackItem JSON>")?;
        let id = id.parse().map_err(|_| "an ability needs a numeric id")?;
        let item: StackItem =
            game_json::stack_item_text(item).map_err(|error| error.to_string())?;
        if !matches!(item, StackItem::Ability { .. }) {
            return Err("an ability line must hold a stack ability".to_owned());
        }
        if self.abilities.iter().any(|(_, used, _)| *used == id) {
            return Err(format!("ability id {id} is already used"));
        }
        self.abilities.push((self.size, id, item));
        self.size += 1;
        Ok(())
    }

    fn spell(&mut self, text: &str) -> Result<(), String> {
        let item = game_json::stack_item_text(text).map_err(|error| error.to_string())?;
        if !matches!(item, StackItem::Spell { .. }) {
            return Err("a spell line must hold a stack spell".to_owned());
        }
        self.spells.push(item);
        Ok(())
    }

    fn finish(self, view: &mut PlayerView) -> Result<(), String> {
        let mut updated = BTreeSet::new();
        for spell in self.spells {
            let StackItem::Spell { slot, .. } = &spell else {
                unreachable!("only spells are added to this list");
            };
            if !updated.insert(*slot) {
                return Err(format!("more than one spell line for #{}", slot.0));
            }
            let entry = view
                .stack
                .iter_mut()
                .find(|item| matches!(item, StackItem::Spell { slot: id, .. } if id == slot))
                .ok_or_else(|| format!("a spell line needs a stack card with id #{}", slot.0))?;
            *entry = spell;
        }
        let mut reset = Reset::default();
        for (position, id, item) in self.abilities {
            reset.abilities.push(id);
            view.stack.insert(position, item);
        }
        view.script = Some(testing::script(Some(reset), Vec::new(), Vec::new()));
        Ok(())
    }
}

/// Seats a player for each of `life`, with the counts of the Attraction decks the story names.
fn seat_players(
    start: &mut PlayerView,
    life: Vec<i64>,
    attractions: Vec<(usize, u8)>,
) -> Result<(), String> {
    let seats = &mut start.players.seats;
    seats.resize_with(life.len(), || PlayerState::neutral(20));
    for (player, life) in seats.iter_mut().zip(life) {
        player.life = life;
    }
    for (index, cards) in attractions {
        let seat = seats.get_mut(index);
        seat.ok_or("attractions names a player with no seat")?
            .attraction_deck = cards;
    }
    Ok(())
}

fn read_life(life: &mut Vec<i64>, text: &str) -> Result<(), String> {
    let (index, value) =
        read_seat(text).ok_or("life takes yours, theirs, or theirs-2 through theirs-5")?;
    if index >= life.len() {
        life.resize(index + 1, 20);
    }
    life[index] = value
        .parse()
        .map_err(|_| "life takes a whole number".to_owned())?;
    Ok(())
}

/// Reads the count of a player's Attraction deck, `attractions yours 9`.
fn read_attractions(decks: &mut Vec<(usize, u8)>, text: &str) -> Result<(), String> {
    let (index, value) =
        read_seat(text).ok_or("attractions takes yours, theirs, or theirs-2 through theirs-5")?;
    let cards = value
        .parse()
        .map_err(|_| "attractions takes a number of cards up to 255".to_owned())?;
    decks.push((index, cards));
    Ok(())
}

/// The seat a line names first, and the rest of the line.
fn read_seat(text: &str) -> Option<(usize, &str)> {
    let (side, value) = text.split_once(' ')?;
    let index = match side {
        "yours" => 0,
        "theirs" => 1,
        _ => side
            .strip_prefix("theirs-")
            .and_then(|number| number.parse::<usize>().ok())
            .filter(|index| (2..=5).contains(index))?,
    };
    Some((index, value))
}

/// Applies the script with the same table replay used by the session and client.
fn play(
    start: &PlayerView,
    table: Table,
    mut script: Script,
    together: bool,
) -> Result<(PlayerView, Table), String> {
    if script.reset.is_some() {
        return Err(
            "a table story's script starts from the card lines, so omit its reset".to_owned(),
        );
    }
    if script.timing.is_empty() {
        script.timing = time_script(&script, &table);
    } else if script.timing.len() != script.steps() {
        return Err("script timing must have one entry per step".to_owned());
    }
    if together {
        // Keep durations, phases and effects. Suppress the sequencing between steps.
        for timing in &mut script.timing {
            timing.delay = 0.0;
            timing.stagger = 0.0;
            timing.after.clear();
            timing.leads = false;
            timing.alone = false;
            timing.passes = false;
        }
    }
    let after = replay(table, &script).map_err(|error| format!("script: {error}"))?;
    let mut view = start.clone();
    view.objects = after.objects.values().cloned().collect();
    view.battlefield.clone_from(&after.battlefield);
    view.stack = after.stack.iter().map(|entry| entry.item.clone()).collect();
    for (player, piles) in view.players.seats.iter_mut().zip(&after.players) {
        player.life = piles.life;
        player.mana = piles.mana;
        player.library.clone_from(&piles.library);
        player.graveyard.clone_from(&piles.graveyard);
        player.named_counters.clone_from(&piles.named_counters);
        player.junkyard.clone_from(&piles.junkyard);
        player.attraction_deck = piles.attraction_deck;
    }
    view.turn.number = after.turn.number;
    view.turn.own_number = after.turn.own_number;
    view.turn.active = after.turn.active;
    view.turn.step = after.turn.step;
    view.script = Some(script);
    Ok((view, after))
}

/// Keeps the order in which a view hands battlefield objects to the client.
fn order_objects(view: &mut PlayerView) {
    let positions: BTreeMap<_, _> = view
        .battlefield
        .iter()
        .copied()
        .enumerate()
        .map(|(position, slot)| (slot, position))
        .collect();
    view.objects
        .sort_by_key(|card| positions.get(&card.slot).copied().unwrap_or(usize::MAX));
}

impl Card {
    fn add(&self, builder: &mut ViewBuilder, slots: &mut Slots) -> Result<(), String> {
        for index in 0..self.count {
            let slot = slots.add(self.slot.map(|start| u32::from(start) + index))?;
            let name = self.name.as_ref().map(|name| {
                name.replace("{n}", &(index + 1).to_string())
                    .replace("{id:03}", &format!("{:03}", slot.0))
            });
            let card = builder.card(self.zone, self.side, name.as_deref().unwrap_or_default());
            card.name = name;
            card.tapped = self.states.has(TAPPED);
            card.phased_out = self.states.has(PHASED_OUT);
            card.hidden_pick = self.states.has(PICKED);
            card.really.clone_from(&self.really);
            card.pt = self.power_toughness;
            card.token = self.token;
            card.playable_from_their_hand = self.playable;
            card.attached_to = self.attached.map(ObjectId);
            card.printing = self.printing;
            card.attraction = self.lights.map(|lights| AttractionView {
                set: "unf".to_owned(),
                number: String::new(),
                lights,
            });
            card.counters.clone_from(&self.counters);
            card.damage = i64::from(self.damage);
            if self.states.has(StateBits::FACE_DOWN) {
                card.facing = Facing::Down;
            }
            card.types = match self.row {
                Some(RowName::Lands) => vec![CardType::Land],
                Some(RowName::Creatures) => vec![CardType::Creature],
                Some(RowName::Others) | None => Vec::new(),
            };
        }
        Ok(())
    }
}

#[derive(Default)]
struct Slots {
    used: BTreeSet<ObjectId>,
    ids: Vec<ObjectId>,
    next: u32,
}

impl Slots {
    fn add(&mut self, id: Option<u32>) -> Result<ObjectId, String> {
        let id = id.unwrap_or(self.next);
        let slot = u16::try_from(id)
            .map(ObjectId)
            .map_err(|_| "card ids end at #65535")?;
        if !self.used.insert(slot) {
            return Err(format!("card id #{id} is already used"));
        }
        self.ids.push(slot);
        while u16::try_from(self.next).is_ok_and(|id| self.used.contains(&ObjectId(id))) {
            self.next += 1;
        }
        Ok(slot)
    }

    fn apply(&self, view: &mut PlayerView) {
        let id = |slot: ObjectId| self.ids[usize::from(slot.0)];
        for object in &mut view.objects {
            object.slot = id(object.slot);
        }
        let piles = (view.players.seats.iter_mut())
            .flat_map(|player| [&mut player.library, &mut player.graveyard]);
        for slots in std::iter::once(&mut view.battlefield).chain(piles) {
            for slot in slots {
                *slot = id(*slot);
            }
        }
        for item in &mut view.stack {
            if let StackItem::Spell { slot, .. } = item {
                *slot = id(*slot);
            }
        }
    }
}
