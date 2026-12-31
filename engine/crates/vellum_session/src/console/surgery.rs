//! Shared console command runners for direct state edits (`move`, `exile`, `destroy`, `bounce`,
//! `remove`, `skip-trigger`, `life`, `counters`, `tap`, `untap`, `control`, `spawn`, `end-turn`).

use vellum_console::{ObjectFilter, ObjectRef, ParsedArg, ParsedCommand, Registry, Reply};
use vellum_engine::edit::Edit;
use vellum_engine::ids::{CardId, LargeCardIx, LargeSlot, Seat, SlotId};
use vellum_engine::state::{CounterKind, StackItem as KernelStackItem};
use vellum_engine::zone::Place;
use vellum_engine::{GameTable, Large, Layout, State, Zone, ZoneKey};

use super::ConsoleGameHost;
use super::complete::collect_hidden_objects;
use crate::Game;
use crate::protocol::{ObjectId, PlayerView, ZoneName};

/// Registers surgery and `spawn` command runners.
pub(super) fn register<C: ConsoleGameHost + 'static>(registry: &mut Registry<C>) {
    registry.set_runner("move", move_object);
    registry.set_runner("exile", exile);
    registry.set_runner("destroy", destroy);
    registry.set_runner("bounce", bounce);
    registry.set_runner("remove", remove);
    registry.set_runner("skip-trigger", skip_trigger);
    registry.set_runner("life", life);
    registry.set_runner("counters", counters);
    registry.set_runner("tap", tap);
    registry.set_runner("untap", untap);
    registry.set_runner("control", control);
    registry.set_runner("spawn", spawn);
    registry.set_runner("end-turn", end_turn);
}

fn with_small_or_large<R>(
    game: &Game,
    f_small: impl FnOnce(&State, &GameTable) -> R,
    f_large: impl FnOnce(&State<Large>, &GameTable) -> R,
) -> R {
    if let Some(state) = game.large() {
        f_large(state, game.table())
    } else {
        f_small(game.state(), game.table())
    }
}

fn run_edit<C: ConsoleGameHost>(
    ctx: &mut C,
    with_rules: bool,
    build: impl FnOnce(&mut Game) -> Result<(Edit<Large>, String), String> + Send + 'static,
) -> Reply {
    let result = ctx.edit_game(move |game| {
        let (edit, summary) = match build(game) {
            Ok(pair) => pair,
            Err(err) => return (Err(err), None),
        };
        match game.edit(edit, with_rules) {
            Ok(view) => (Ok(summary), Some(view)),
            Err(err) => (Err(err.to_string()), None),
        }
    });
    match result {
        Ok(Ok(summary)) => Reply::ok_text(summary),
        Ok(Err(msg)) => Reply::err(msg),
        Err(reply) => reply,
    }
}

fn to_engine_zone(zone: ZoneName) -> Result<Zone, String> {
    match zone {
        ZoneName::Battlefield => Ok(Zone::Battlefield),
        ZoneName::Exile => Ok(Zone::Exile),
        ZoneName::Graveyard => Ok(Zone::Graveyard),
        ZoneName::Hand => Ok(Zone::Hand),
        ZoneName::Library => Ok(Zone::Library),
        ZoneName::Stack => Ok(Zone::Stack),
        ZoneName::Command | ZoneName::Junkyard | ZoneName::AttractionDeck => {
            Err("command zone is not supported by kernel edits".to_owned())
        }
        ZoneName::Ante => Err("ante zone is not supported by kernel edits".to_owned()),
        ZoneName::Sideboard => Err("sideboard is not an in-game zone".to_owned()),
        ZoneName::Nowhere | ZoneName::Merged => Err("not a valid destination zone".to_owned()),
    }
}

fn resolve_seat(game: &Game, player: &str) -> Result<Seat, String> {
    let count = with_small_or_large(
        game,
        |s, _| s.players().count() as usize,
        |s, _| s.players().count() as usize,
    );
    let viewer = game.human().unwrap_or(Seat::P0);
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
    } else {
        return Err(format!("unknown player '{player}'"));
    };
    if side_index >= count {
        return Err(format!("no player '{player}' in this game"));
    }
    let seat_num = (usize::from(viewer.get()) + side_index) % count;
    Seat::try_new(seat_num as u8).ok_or_else(|| format!("unknown player '{player}'"))
}

fn resolve_object_slot(
    game: &mut Game,
    obj_ref: &ObjectRef,
    filter: ObjectFilter,
) -> Result<(LargeSlot, String), String> {
    let view = game.view();
    with_small_or_large(
        game,
        |s, t| resolve_object_in_state(s, t, &view, obj_ref, filter),
        |s, t| resolve_object_in_state(s, t, &view, obj_ref, filter),
    )
}

pub(super) fn resolve_object_in_state<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    view: &PlayerView,
    obj_ref: &ObjectRef,
    filter: ObjectFilter,
) -> Result<(LargeSlot, String), String> {
    let mut candidates: Vec<(ObjectId, String)> = Vec::new();
    for obj in &view.objects {
        if filter == ObjectFilter::Battlefield && obj.zone != ZoneName::Battlefield {
            continue;
        }
        if let Some(name) = &obj.name {
            candidates.push((obj.slot, name.clone()));
        }
    }
    if matches!(filter, ObjectFilter::Editable | ObjectFilter::Any) {
        for hidden in collect_hidden_objects(state, table, view) {
            if !candidates.iter().any(|(slot, _)| *slot == hidden.slot) {
                candidates.push((hidden.slot, hidden.name));
            }
        }
    }

    let matched = match obj_ref {
        ObjectRef::Id(id) => candidates
            .into_iter()
            .find(|(slot, _)| *slot == *id)
            .ok_or_else(|| format!("no object @{}", id.0))?,
        ObjectRef::Name(name) => candidates
            .into_iter()
            .find(|(_, obj_name)| obj_name.eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("no object named '{name}'"))?,
        ObjectRef::Indexed { name, index } => candidates
            .into_iter()
            .filter(|(_, obj_name)| obj_name.eq_ignore_ascii_case(name))
            .nth(index.saturating_sub(1))
            .ok_or_else(|| format!("no object '{name}#{index}'"))?,
    };

    let slot = if filter == ObjectFilter::Any {
        L::Slot::from_num(matched.0.0)
            .filter(|&s| state.object(s).zone() != Zone::Nowhere)
            .and_then(SlotId::to)
    } else {
        find_slot_by_id(state, matched.0)
    }
    .ok_or_else(|| format!("object @{} is no longer in the game", matched.0.0))?;
    Ok((slot, matched.1))
}

fn find_slot_by_id<L: Layout>(state: &State<L>, target: ObjectId) -> Option<LargeSlot> {
    for slot in state.battlefield() {
        if slot.num() == target.0 {
            return slot.to();
        }
    }
    for entry in state.stack() {
        if let KernelStackItem::Spell { object, .. } = entry.item
            && object.slot.num() == target.0
        {
            return object.slot.to();
        }
    }
    let players: Vec<_> = (0..8u8)
        .filter_map(Seat::try_new)
        .filter(|&s| state.players().contains(s))
        .collect();
    for player in players {
        for zone in [Zone::Library, Zone::Hand, Zone::Graveyard, Zone::Exile] {
            for slot in state.zone(ZoneKey::Of(player, zone)).sorted(|s| s) {
                if slot.num() == target.0 {
                    return slot.to();
                }
            }
        }
    }
    (state.ante_zone().sorted(|s| s).into_iter())
        .find(|slot| slot.num() == target.0)
        .and_then(SlotId::to)
}

fn resolve_stack_index<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    obj_ref: &ObjectRef,
    triggers_only: bool,
) -> Result<(usize, String), String> {
    let mut matches: Vec<(usize, ObjectId, String)> = Vec::new();
    for (index, entry) in state.stack().iter().enumerate() {
        match entry.item {
            KernelStackItem::Spell { object, .. } if !triggers_only => {
                let name = state.definition_name(table, object.slot).to_owned();
                matches.push((index, ObjectId(object.slot.num()), name));
            }
            KernelStackItem::Activated { of, .. } if !triggers_only => {
                let name = table.def(of.card).name.to_owned();
                let id = of
                    .source
                    .map_or(ObjectId(index as u16), |s| ObjectId(s.slot.num()));
                matches.push((index, id, name));
            }
            KernelStackItem::Triggered { of, .. } => {
                let name = table.def(of.card).name.to_owned();
                let id = of
                    .source
                    .map_or(ObjectId(index as u16), |s| ObjectId(s.slot.num()));
                matches.push((index, id, name));
            }
            _ => {}
        }
    }

    let found = match obj_ref {
        ObjectRef::Id(id) => matches
            .into_iter()
            .find(|(_, slot, _)| *slot == *id)
            .ok_or_else(|| format!("no matching stack entry @{}", id.0))?,
        ObjectRef::Name(name) => matches
            .into_iter()
            .find(|(_, _, entry_name)| entry_name.eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("no matching stack entry '{name}'"))?,
        ObjectRef::Indexed { name, index } => matches
            .into_iter()
            .filter(|(_, _, entry_name)| entry_name.eq_ignore_ascii_case(name))
            .nth(index.saturating_sub(1))
            .ok_or_else(|| format!("no matching stack entry '{name}#{index}'"))?,
    };
    Ok((found.0, found.2))
}

fn move_object<C: ConsoleGameHost>(
    _registry: &Registry<C>,
    cmd: &ParsedCommand,
    ctx: &mut C,
) -> Reply {
    let Some(ParsedArg::Object(obj_ref)) = cmd.args.first().cloned() else {
        return Reply::err("missing object");
    };
    let Some(ParsedArg::Zone(zone_name)) = cmd.args.get(1) else {
        return Reply::err("missing zone");
    };
    let zone_name = *zone_name;
    let zone = match to_engine_zone(zone_name) {
        Ok(z) => z,
        Err(msg) => return Reply::err(msg),
    };
    let top = cmd.has_flag("top");
    let bottom = cmd.has_flag("bottom");
    if top && bottom {
        return Reply::err("cannot pass both --top and --bottom");
    }
    let position = if top {
        Some(Place::Top)
    } else if bottom {
        Some(Place::Bottom)
    } else {
        None
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let (object, name) = resolve_object_slot(game, &obj_ref, ObjectFilter::Editable)?;
        Ok((
            Edit::Move {
                object,
                zone,
                position,
            },
            format!("moved {name} to {zone_name:?}"),
        ))
    })
}

fn exile<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
    let Some(ParsedArg::Object(obj_ref)) = cmd.args.first().cloned() else {
        return Reply::err("missing object");
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let (object, name) = resolve_object_slot(game, &obj_ref, ObjectFilter::Editable)?;
        Ok((
            Edit::Move {
                object,
                zone: Zone::Exile,
                position: None,
            },
            format!("exiled {name}"),
        ))
    })
}

fn destroy<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
    let Some(ParsedArg::Object(obj_ref)) = cmd.args.first().cloned() else {
        return Reply::err("missing object");
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let (object, name) = resolve_object_slot(game, &obj_ref, ObjectFilter::Battlefield)?;
        Ok((
            Edit::Move {
                object,
                zone: Zone::Graveyard,
                position: None,
            },
            format!("destroyed {name}"),
        ))
    })
}

fn bounce<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
    let Some(ParsedArg::Object(obj_ref)) = cmd.args.first().cloned() else {
        return Reply::err("missing object");
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let (object, name) = resolve_object_slot(game, &obj_ref, ObjectFilter::Battlefield)?;
        Ok((
            Edit::Move {
                object,
                zone: Zone::Hand,
                position: None,
            },
            format!("bounced {name}"),
        ))
    })
}

fn remove<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
    let Some(ParsedArg::Object(obj_ref)) = cmd.args.first().cloned() else {
        return Reply::err("missing stack entry");
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let (index, name) = with_small_or_large(
            game,
            |s, t| resolve_stack_index(s, t, &obj_ref, false),
            |s, t| resolve_stack_index(s, t, &obj_ref, false),
        )?;
        Ok((
            Edit::RemoveStackEntry { index },
            format!("removed {name} from the stack"),
        ))
    })
}

fn skip_trigger<C: ConsoleGameHost>(
    _registry: &Registry<C>,
    cmd: &ParsedCommand,
    ctx: &mut C,
) -> Reply {
    let Some(ParsedArg::Object(obj_ref)) = cmd.args.first().cloned() else {
        return Reply::err("missing trigger");
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let (index, name) = with_small_or_large(
            game,
            |s, t| resolve_stack_index(s, t, &obj_ref, true),
            |s, t| resolve_stack_index(s, t, &obj_ref, true),
        )?;
        Ok((
            Edit::RemoveStackEntry { index },
            format!("skipped trigger {name}"),
        ))
    })
}

fn life<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
    let Some(ParsedArg::Player(player)) = cmd.args.first().cloned() else {
        return Reply::err("missing player");
    };
    let Some(ParsedArg::Int(amount)) = cmd.args.get(1) else {
        return Reply::err("missing life amount");
    };
    let amount = *amount;
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let seat = resolve_seat(game, &player)?;
        Ok((
            Edit::SetLife {
                player: seat,
                life: amount,
            },
            format!("set {player}'s life to {amount}"),
        ))
    })
}

fn counters<C: ConsoleGameHost>(
    _registry: &Registry<C>,
    cmd: &ParsedCommand,
    ctx: &mut C,
) -> Reply {
    let Some(ParsedArg::Object(obj_ref)) = cmd.args.first().cloned() else {
        return Reply::err("missing object");
    };
    let Some(ParsedArg::CounterKind(kind_name)) = cmd.args.get(1).cloned() else {
        return Reply::err("missing counter kind");
    };
    let Some(ParsedArg::Int(count)) = cmd.args.get(2) else {
        return Reply::err("missing counter count");
    };
    let count = *count;
    let Some(kind) = CounterKind::named(&kind_name) else {
        return Reply::err(format!("unknown counter kind '{kind_name}'"));
    };
    let Ok(count_u64) = u64::try_from(count) else {
        return Reply::err("counter count must be non-negative");
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let (object, name) = resolve_object_slot(game, &obj_ref, ObjectFilter::Editable)?;
        Ok((
            Edit::SetCounters {
                object,
                kind,
                count: count_u64,
            },
            format!("set {kind_name} counters on {name} to {count_u64}"),
        ))
    })
}

fn tap<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
    let Some(ParsedArg::Object(obj_ref)) = cmd.args.first().cloned() else {
        return Reply::err("missing object");
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let (object, name) = resolve_object_slot(game, &obj_ref, ObjectFilter::Battlefield)?;
        Ok((
            Edit::SetTapped {
                object,
                tapped: true,
            },
            format!("tapped {name}"),
        ))
    })
}

fn untap<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
    let Some(ParsedArg::Object(obj_ref)) = cmd.args.first().cloned() else {
        return Reply::err("missing object");
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let (object, name) = resolve_object_slot(game, &obj_ref, ObjectFilter::Battlefield)?;
        Ok((
            Edit::SetTapped {
                object,
                tapped: false,
            },
            format!("untapped {name}"),
        ))
    })
}

fn control<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
    let Some(ParsedArg::Object(obj_ref)) = cmd.args.first().cloned() else {
        return Reply::err("missing object");
    };
    let Some(ParsedArg::Player(player)) = cmd.args.get(1).cloned() else {
        return Reply::err("missing player");
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let (object, name) = resolve_object_slot(game, &obj_ref, ObjectFilter::Battlefield)?;
        let controller = resolve_seat(game, &player)?;
        Ok((
            Edit::SetController { object, controller },
            format!("{player} now controls {name}"),
        ))
    })
}

fn spawn<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
    let Some(ParsedArg::Card(card_name)) = cmd.args.first().cloned() else {
        return Reply::err("missing card name");
    };
    let zone_name = match cmd.args.get(1) {
        Some(ParsedArg::Zone(z)) => *z,
        _ => ZoneName::Battlefield,
    };
    let for_player = match cmd.flag_value("for") {
        Some(ParsedArg::Player(player)) => Some(player.clone()),
        _ => None,
    };
    let zone = match to_engine_zone(zone_name) {
        Ok(z) => z,
        Err(msg) => return Reply::err(msg),
    };
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, move |game| {
        let table = game.table();
        let card = (0..table.len())
            .map(LargeCardIx::from_index)
            .find(|&ix| table.def(ix).name.eq_ignore_ascii_case(&card_name))
            .ok_or_else(|| {
                if table.cards().get(&card_name).is_some() {
                    format!("'{card_name}' is not in this game's card table")
                } else {
                    format!("unknown card '{card_name}'")
                }
            })?;
        let canonical = table.def(card).name;
        let owner = match for_player.as_deref() {
            Some(player) => resolve_seat(game, player)?,
            None => game.human().unwrap_or(Seat::P0),
        };
        Ok((
            Edit::Create { card, zone, owner },
            format!("spawned {canonical} in {zone_name:?}"),
        ))
    })
}

fn end_turn<C: ConsoleGameHost>(
    _registry: &Registry<C>,
    cmd: &ParsedCommand,
    ctx: &mut C,
) -> Reply {
    let with_rules = cmd.has_flag("with-rules");
    run_edit(ctx, with_rules, |_| {
        Ok((Edit::EndTurn, "ended the current turn".to_owned()))
    })
}
