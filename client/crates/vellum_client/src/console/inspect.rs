//! Console command runners for omniscient game-state inspection (`board`, `zone`, `stack`,
//! `pending`, `effects`, `triggers`, `events`, `replay`, `find`, `check`, `diff`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Duration;

use vellum_console::{Line, ParsedArg, ParsedCommand, Registry, Reply, Span, TokenClass};
use vellum_engine::ids::SlotId;
use vellum_engine::{GameTable, Layout, Seat, State, Zone, ZoneKey};
use vellum_session::format::{format_board, object_name, permanent};
use vellum_session::protocol::{ObjectView, PlayerState, PlayerView, ZoneName};
use vellum_session::{InspectSnapshot, InspectState};

use super::ConsoleContext;

const DEFAULT_HISTORY_COUNT: usize = 20;

/// Registers the `inspect` command runners.
pub(super) fn register(registry: &mut Registry<ConsoleContext>) {
    registry.set_runner("board", board);
    registry.set_runner("zone", zone);
    registry.set_runner("stack", stack);
    registry.set_runner("pending", pending);
    registry.set_runner("effects", effects);
    registry.set_runner("triggers", triggers);
    registry.set_runner("events", events);
    registry.set_runner("replay", replay);
    registry.set_runner("find", find);
    registry.set_runner("check", check);
    registry.set_runner("diff", diff);
}

fn format_age(age: Duration) -> String {
    let ms = age.as_millis();
    if ms < 1_000 {
        format!("{ms}ms")
    } else if ms < 60_000 {
        format!("{}s", age.as_secs())
    } else {
        format!("{}m {}s", age.as_secs() / 60, age.as_secs() % 60)
    }
}

fn header_lines(snap: &InspectSnapshot) -> Vec<Line> {
    let mut lines = vec![Line::from_spans(vec![Span::new(
        TokenClass::Ghost,
        format!(
            "state at decision {}, {} ago",
            snap.decision_index,
            format_age(snap.age())
        ),
    )])];
    if let Some(note) = &snap.checkpoint_note {
        lines.push(Line::from_spans(vec![Span::new(
            TokenClass::Error,
            note.clone(),
        )]));
    }
    lines
}

fn finish_reply(mut lines: Vec<Line>, showed_hidden: bool) -> Reply {
    if showed_hidden {
        lines.push(Line::from_spans(vec![Span::new(
            TokenClass::Ghost,
            "(shows hidden information)",
        )]));
    }
    Reply::ok(lines)
}

fn seat_label(seat: Seat, human: Seat) -> String {
    if seat == human {
        format!("you (P{})", seat.get())
    } else {
        format!("opponent (P{})", seat.get())
    }
}

fn resolve_seat<L: Layout>(state: &State<L>, human: Seat, player: &str) -> Result<Seat, String> {
    let count = state.players().count() as usize;
    let side_index = if player.eq_ignore_ascii_case("you") {
        0
    } else if player.eq_ignore_ascii_case("opponent") {
        1
    } else if let Some(rest) = player
        .strip_prefix("opponent-")
        .or_else(|| player.strip_prefix("OPPONENT-"))
    {
        rest.parse::<usize>()
            .map_err(|_| format!("unknown player '{player}'"))?
    } else if let Some(rest) = player
        .strip_prefix('p')
        .or_else(|| player.strip_prefix('P'))
    {
        let idx = rest
            .parse::<usize>()
            .map_err(|_| format!("unknown player '{player}'"))?;
        return Seat::try_new(idx as u8)
            .filter(|&s| state.players().contains(s))
            .ok_or_else(|| format!("no player '{player}' in this game"));
    } else {
        return Err(format!("unknown player '{player}'"));
    };
    if side_index >= count {
        return Err(format!("no player '{player}' in this game"));
    }
    let seat_num = (usize::from(human.get()) + side_index) % count;
    Seat::try_new(seat_num as u8).ok_or_else(|| format!("unknown player '{player}'"))
}

fn with_snapshot_state<R>(
    snap: &InspectSnapshot,
    f: impl FnOnce(&State<vellum_engine::Large>, &GameTable) -> R,
    f_small: impl FnOnce(&State<vellum_engine::Small>, &GameTable) -> R,
) -> R {
    match &snap.state {
        InspectState::Small { state, .. } => f_small(state, &snap.table),
        InspectState::Large { state, .. } => f(state, &snap.table),
    }
}

fn board(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let player_arg = match cmd.args.first() {
        Some(ParsedArg::Player(p)) => Some(p.as_str()),
        _ => None,
    };
    let res = with_snapshot_state(
        &snap,
        |s, t| board_for(s, t, snap.human, player_arg),
        |s, t| board_for(s, t, snap.human, player_arg),
    );
    match res {
        Ok((body, hidden)) => {
            let mut lines = header_lines(&snap);
            lines.extend(body);
            finish_reply(lines, hidden)
        }
        Err(msg) => Reply::err(msg),
    }
}

fn board_for<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    human: Seat,
    player_arg: Option<&str>,
) -> Result<(Vec<Line>, bool), String> {
    let only = match player_arg {
        Some(p) => Some(resolve_seat(state, human, p)?),
        None => None,
    };
    let seats: Vec<Seat> = match only {
        Some(seat) => vec![seat],
        None => state.players().in_seat_order().collect(),
    };
    let mut showed_hidden = false;
    for &seat in &seats {
        if seat != human && !state.zone(ZoneKey::Of(seat, Zone::Hand)).is_empty() {
            showed_hidden = true;
        }
    }
    if state
        .battlefield()
        .iter()
        .any(|&slot| state.object(slot).face().is_face_down())
    {
        showed_hidden = true;
    }
    let lines = format_board(table, state, only, |seat| seat_label(seat, human))
        .into_iter()
        .map(Line::plain)
        .collect();
    Ok((lines, showed_hidden))
}

fn zone(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let Some(ParsedArg::Player(player)) = cmd.args.first() else {
        return Reply::err("missing player");
    };
    let Some(ParsedArg::Zone(zone_name)) = cmd.args.get(1) else {
        return Reply::err("missing zone");
    };
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let res = with_snapshot_state(
        &snap,
        |s, t| zone_for(s, t, snap.human, player, *zone_name),
        |s, t| zone_for(s, t, snap.human, player, *zone_name),
    );
    match res {
        Ok((body, hidden)) => {
            let mut lines = header_lines(&snap);
            lines.extend(body);
            finish_reply(lines, hidden)
        }
        Err(msg) => Reply::err(msg),
    }
}

fn zone_for<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    human: Seat,
    player: &str,
    zone_name: ZoneName,
) -> Result<(Vec<Line>, bool), String> {
    let seat = resolve_seat(state, human, player)?;
    let mut lines = Vec::new();
    let mut showed_hidden = false;
    match zone_name {
        ZoneName::Battlefield => {
            for &slot in state.battlefield() {
                if state.controller(slot) == seat {
                    if state.object(slot).face().is_face_down() {
                        showed_hidden = true;
                    }
                    lines.push(Line::plain(format!(
                        "@{} {}",
                        slot.num(),
                        permanent(table, state, slot)
                    )));
                }
            }
        }
        ZoneName::Hand => {
            for slot in L::Slot::all() {
                if state.zone(ZoneKey::Of(seat, Zone::Hand)).contains(slot) {
                    if seat != human {
                        showed_hidden = true;
                    }
                    lines.push(Line::plain(format!(
                        "@{} {}",
                        slot.num(),
                        object_name(table, state, slot)
                    )));
                }
            }
        }
        ZoneName::Library => {
            for &slot in state.library(seat).iter().rev() {
                showed_hidden = true;
                lines.push(Line::plain(format!(
                    "@{} {}",
                    slot.num(),
                    object_name(table, state, slot)
                )));
            }
        }
        ZoneName::Graveyard => {
            for &slot in state.graveyard(seat).iter().rev() {
                lines.push(Line::plain(format!(
                    "@{} {}",
                    slot.num(),
                    object_name(table, state, slot)
                )));
            }
        }
        ZoneName::Exile => {
            for slot in state.zone(ZoneKey::Of(seat, Zone::Exile)).sorted(|s| s) {
                if state.object(slot).face().is_face_down() {
                    showed_hidden = true;
                }
                lines.push(Line::plain(format!(
                    "@{} {}",
                    slot.num(),
                    object_name(table, state, slot)
                )));
            }
        }
        ZoneName::Command => {
            for slot in state.command_zone().sorted(|s| s) {
                if state.object(slot).owner() == Some(seat) {
                    lines.push(Line::plain(format!(
                        "@{} {}",
                        slot.num(),
                        object_name(table, state, slot)
                    )));
                }
            }
        }
        ZoneName::Stack => {
            for (idx, entry) in state.stack().iter().enumerate().rev() {
                if entry.controller() == seat {
                    lines.push(Line::plain(format!(
                        "[{idx}] {}",
                        format_stack_entry(state, table, entry)
                    )));
                }
            }
        }
        ZoneName::Sideboard => {
            for (_, card) in state.sideboard(table, seat) {
                if seat != human {
                    showed_hidden = true;
                }
                lines.push(Line::plain(table.def(card).name));
            }
        }
        ZoneName::Nowhere | ZoneName::Merged => {
            return Err("not a listable zone".to_owned());
        }
    }
    if lines.is_empty() {
        lines.push(Line::plain("(empty)"));
    }
    Ok((lines, showed_hidden))
}

fn format_stack_entry<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    entry: &vellum_engine::state::StackEntry<L>,
) -> String {
    let controller = entry.controller();
    if let Some(obj) = entry.spell() {
        format!(
            "@{} {} (P{})",
            obj.slot.num(),
            object_name(table, state, obj.slot),
            controller.get()
        )
    } else {
        format!("{:?} (P{})", entry.item, controller.get())
    }
}

fn stack(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let (body, hidden) = with_snapshot_state(&snap, stack_for, stack_for);
    let mut lines = header_lines(&snap);
    lines.extend(body);
    finish_reply(lines, hidden)
}

fn stack_for<L: Layout>(state: &State<L>, table: &GameTable) -> (Vec<Line>, bool) {
    let mut lines = Vec::new();
    let mut hidden = false;
    for (idx, entry) in state.stack().iter().enumerate().rev() {
        if let Some(obj) = entry.spell()
            && state.object(obj.slot).face().is_face_down()
        {
            hidden = true;
        }
        lines.push(Line::plain(format!(
            "[{idx}] {}",
            format_stack_entry(state, table, entry)
        )));
    }
    if lines.is_empty() {
        lines.push(Line::plain("(stack is empty)"));
    }
    (lines, hidden)
}

fn pending(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let mut lines = header_lines(&snap);
    let body = with_snapshot_state(
        &snap,
        |s, _| {
            vec![
                Line::plain(format!("pending: {:?}", s.pending())),
                Line::plain(format!("waiting triggers: {}", s.triggers().len())),
            ]
        },
        |s, _| {
            vec![
                Line::plain(format!("pending: {:?}", s.pending())),
                Line::plain(format!("waiting triggers: {}", s.triggers().len())),
            ]
        },
    );
    lines.extend(body);
    finish_reply(lines, false)
}

fn effects(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let mut lines = header_lines(&snap);
    let body = with_snapshot_state(&snap, |s, _| effects_for(s), |s, _| effects_for(s));
    lines.extend(body);
    finish_reply(lines, false)
}

fn effects_for<L: Layout>(state: &State<L>) -> Vec<Line> {
    let list = state.effects();
    if list.is_empty() {
        return vec![Line::plain("(no active continuous effects)")];
    }
    list.iter()
        .enumerate()
        .map(|(idx, eff)| Line::plain(format!("[{idx}] {eff:?}")))
        .collect()
}

fn triggers(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let mut lines = header_lines(&snap);
    let body = with_snapshot_state(&snap, triggers_for, triggers_for);
    lines.extend(body);
    finish_reply(lines, false)
}

fn triggers_for<L: Layout>(state: &State<L>, table: &GameTable) -> Vec<Line> {
    let list = state.triggers();
    if list.is_empty() {
        return vec![Line::plain("(no waiting triggers)")];
    }
    list.iter()
        .enumerate()
        .map(|(idx, tr)| {
            let name = table.def(tr.of.card).face_name(tr.of.face);
            match tr.info.object {
                Some(obj) => Line::plain(format!("[{idx}] {name} trigger (@{})", obj.slot.num())),
                None => Line::plain(format!("[{idx}] {name} trigger")),
            }
        })
        .collect()
}

fn events(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let count = match cmd.args.first() {
        Some(ParsedArg::Int(n)) => usize::try_from(*n).unwrap_or(DEFAULT_HISTORY_COUNT),
        _ => DEFAULT_HISTORY_COUNT,
    };
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let mut lines = header_lines(&snap);
    let total = snap.events.len();
    let start = total.saturating_sub(count);
    if total == 0 {
        lines.push(Line::plain("(no recorded events)"));
    } else {
        for (idx, ev) in snap.events.iter().enumerate().skip(start) {
            lines.push(Line::plain(format!("[{idx}] {ev:?}")));
        }
    }
    finish_reply(lines, false)
}

fn replay(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let count = match cmd.args.first() {
        Some(ParsedArg::Int(n)) => usize::try_from(*n).unwrap_or(DEFAULT_HISTORY_COUNT),
        _ => DEFAULT_HISTORY_COUNT,
    };
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let mut lines = header_lines(&snap);
    let total = snap.replay_log.len();
    let start = total.saturating_sub(count);
    if total == 0 {
        lines.push(Line::plain("(replay log is empty)"));
    } else {
        for (idx, entry) in snap.replay_log.iter().enumerate().skip(start) {
            lines.push(Line::plain(format!("[{idx}] {entry:?}")));
        }
    }
    finish_reply(lines, false)
}

fn find(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let Some(ParsedArg::Text(query)) = cmd.args.first() else {
        return Reply::err("missing search text");
    };
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let (body, hidden) = with_snapshot_state(
        &snap,
        |s, t| find_for(s, t, snap.human, query),
        |s, t| find_for(s, t, snap.human, query),
    );
    let mut lines = header_lines(&snap);
    lines.extend(body);
    finish_reply(lines, hidden)
}

fn find_for<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    human: Seat,
    query: &str,
) -> (Vec<Line>, bool) {
    let lower = query.to_ascii_lowercase();
    let mut lines = Vec::new();
    let mut hidden = false;

    for slot in L::Slot::all() {
        let obj = state.object(slot);
        let zone = obj.zone();
        if zone == Zone::Nowhere {
            continue;
        }
        let name = object_name(table, state, slot);
        let def_name = state.definition_name(table, slot);
        if !name.to_ascii_lowercase().contains(&lower)
            && !def_name.to_ascii_lowercase().contains(&lower)
        {
            continue;
        }
        let owner = obj.owner();
        let is_hidden = match zone {
            Zone::Library => true,
            Zone::Hand => owner != Some(human),
            _ => obj.face().is_face_down(),
        };
        if is_hidden {
            hidden = true;
        }
        let desc = if zone == Zone::Battlefield {
            permanent(table, state, slot)
        } else {
            name
        };
        let owner_text = owner.map_or_else(|| "shared".to_owned(), |s| format!("P{}", s.get()));
        lines.push(Line::plain(format!(
            "@{} {desc} [{zone:?}, {owner_text}]",
            slot.num()
        )));
    }
    for seat in state.players().in_seat_order() {
        for (_, card) in state.sideboard(table, seat) {
            let name = table.def(card).name;
            if name.to_ascii_lowercase().contains(&lower) {
                if seat != human {
                    hidden = true;
                }
                lines.push(Line::plain(format!("{name} [Sideboard, P{}]", seat.get())));
            }
        }
    }
    if lines.is_empty() {
        lines.push(Line::plain(format!("no objects matching '{query}'")));
    }
    (lines, hidden)
}

fn check(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let mut lines = header_lines(&snap);
    let result = with_snapshot_state(
        &snap,
        vellum_engine::State::check_invariants,
        vellum_engine::State::check_invariants,
    );
    match result {
        Ok(()) => lines.push(Line::plain("all invariants hold")),
        Err(violation) => {
            let mut msg = format!("invariant violation: {}", violation.what);
            if let Some(at) = violation.at {
                let _ = write!(msg, " ({at:?})");
            }
            lines.push(Line::error(msg));
        }
    }
    finish_reply(lines, false)
}

fn diff(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let snap = match ctx.inspect_snapshot() {
        Ok(s) => s,
        Err(reply) => return reply,
    };
    let Some(last) = ctx.last_view() else {
        return Reply::err("no client view recorded yet");
    };
    let fresh = snap.build_player_view();
    let mut lines = header_lines(&snap);
    let diffs = diff_views(&last, &fresh);
    if diffs.is_empty() {
        lines.push(Line::plain("no differences from client's last view"));
    } else {
        for d in diffs {
            lines.push(Line::plain(d));
        }
    }
    finish_reply(lines, false)
}

fn diff_views(client: &PlayerView, fresh: &PlayerView) -> Vec<String> {
    let mut diffs = Vec::new();
    if client.status != fresh.status {
        diffs.push(format!(
            "status: client={:?}, snapshot={:?}",
            client.status, fresh.status
        ));
    }
    if client.handling != fresh.handling {
        diffs.push(format!(
            "handling: client={:?}, snapshot={:?}",
            client.handling, fresh.handling
        ));
    }
    if client.pending_attackers != fresh.pending_attackers {
        diffs.push(format!(
            "pending_attackers: client={:?}, snapshot={:?}",
            client.pending_attackers, fresh.pending_attackers
        ));
    }
    if client.turn != fresh.turn {
        diffs.push(format!(
            "turn: client={:?}, snapshot={:?}",
            client.turn, fresh.turn
        ));
    }
    if client.day_night != fresh.day_night {
        diffs.push(format!(
            "day_night: client={:?}, snapshot={:?}",
            client.day_night, fresh.day_night
        ));
    }
    if client.shared != fresh.shared {
        diffs.push(format!(
            "shared: client={:?}, snapshot={:?}",
            client.shared, fresh.shared
        ));
    }
    if client.battlefield != fresh.battlefield {
        diffs.push(format!(
            "battlefield: client={:?}, snapshot={:?}",
            client.battlefield, fresh.battlefield
        ));
    }
    if client.stack != fresh.stack {
        diffs.push(format!(
            "stack: client={} entries, snapshot={} entries",
            client.stack.len(),
            fresh.stack.len()
        ));
    }
    if client.stops != fresh.stops {
        diffs.push(format!(
            "stops: client={:?}, snapshot={:?}",
            client.stops, fresh.stops
        ));
    }
    if client.undone != fresh.undone {
        diffs.push(format!(
            "undone: client={}, snapshot={}",
            client.undone, fresh.undone
        ));
    }
    diff_player(client.players.you(), fresh.players.you(), "you", &mut diffs);
    for (i, ((_, c_opp), (_, f_opp))) in client
        .players
        .opponents()
        .zip(fresh.players.opponents())
        .enumerate()
    {
        diff_player(c_opp, f_opp, &format!("opponent-{i}"), &mut diffs);
    }
    diff_objects(&client.objects, &fresh.objects, &mut diffs);
    diffs
}

fn diff_objects(client: &[ObjectView], fresh: &[ObjectView], diffs: &mut Vec<String>) {
    let client_objs: BTreeMap<_, &ObjectView> = client.iter().map(|o| (o.slot.0, o)).collect();
    let fresh_objs: BTreeMap<_, &ObjectView> = fresh.iter().map(|o| (o.slot.0, o)).collect();
    for (&slot, &c_obj) in &client_objs {
        match fresh_objs.get(&slot) {
            Some(&f_obj) if c_obj != f_obj => {
                diffs.push(format!(
                    "object @{slot}: client=({:?}, {:?}), snapshot=({:?}, {:?})",
                    c_obj.zone, c_obj.name, f_obj.zone, f_obj.name
                ));
            }
            None => {
                diffs.push(format!("object @{slot}: only in client ({:?})", c_obj.name));
            }
            _ => {}
        }
    }
    for (&slot, &f_obj) in &fresh_objs {
        if !client_objs.contains_key(&slot) {
            diffs.push(format!(
                "object @{slot}: only in snapshot ({:?})",
                f_obj.name
            ));
        }
    }
}

fn diff_player(client: &PlayerState, fresh: &PlayerState, label: &str, diffs: &mut Vec<String>) {
    if client.life != fresh.life {
        diffs.push(format!(
            "players.{label}.life: client={}, snapshot={}",
            client.life, fresh.life
        ));
    }
    if client.mana != fresh.mana {
        diffs.push(format!(
            "players.{label}.mana: client={:?}, snapshot={:?}",
            client.mana, fresh.mana
        ));
    }
    if client.library != fresh.library {
        diffs.push(format!(
            "players.{label}.library: client={}, snapshot={}",
            client.library.len(),
            fresh.library.len()
        ));
    }
    if client.graveyard != fresh.graveyard {
        diffs.push(format!(
            "players.{label}.graveyard: client={}, snapshot={}",
            client.graveyard.len(),
            fresh.graveyard.len()
        ));
    }
    if client.left != fresh.left {
        diffs.push(format!(
            "players.{label}.left: client={:?}, snapshot={:?}",
            client.left, fresh.left
        ));
    }
}
