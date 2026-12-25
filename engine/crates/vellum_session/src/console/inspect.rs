//! Object details and priority checks shared by the console and offline saves.

use std::time::Duration;
use vellum_card::{Colors, Keywords, Layer, ManaCost, SourceClass, Supertypes, Types};
use vellum_card_text::{mana_text, render_ability_read};
use vellum_console::{
    Line, ObjectFilter, ObjectRef, ParsedArg, ParsedCommand, Registry, Reply, Span, TokenClass,
};
use vellum_engine::inspect::{
    Action, AppliedLayer, Characteristic, Failure, Source, object_layers, why,
};
use vellum_engine::state::Derived;
use vellum_engine::{GameTable, Layout, SlotId, State, Zone};

use super::ConsoleGameHost;
use crate::format::{object_name, permanent};
use crate::{InspectSnapshot, InspectState};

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

/// Starts a snapshot reply with the decision number, age and any recovery note.
pub fn header_lines(snap: &InspectSnapshot) -> Vec<Line> {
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

/// Marks replies that revealed a hidden card.
pub fn finish_reply(mut lines: Vec<Line>, showed_hidden: bool) -> Reply {
    if showed_hidden {
        lines.push(Line::from_spans(vec![Span::new(
            TokenClass::Ghost,
            "(shows hidden information)",
        )]));
    }
    Reply::ok(lines)
}

pub(super) fn register<C: ConsoleGameHost + 'static>(registry: &mut Registry<C>) {
    registry.set_runner("object", inspect::<C, false>);
    registry.set_runner("why", inspect::<C, true>);
}

fn inspect<C: ConsoleGameHost, const WHY: bool>(
    _: &Registry<C>,
    cmd: &ParsedCommand,
    ctx: &mut C,
) -> Reply {
    let Some(ParsedArg::Object(reference)) = cmd.args.first() else {
        return Reply::err("missing object");
    };
    let snap = match ctx.snapshot() {
        Ok(snapshot) => snapshot,
        Err(reply) => return reply,
    };
    let mut lines = header_lines(&snap);
    let result = match &snap.state {
        InspectState::Small { state, .. } => describe(&snap, state, reference, WHY, &mut lines),
        InspectState::Large { state, .. } => describe(&snap, state, reference, WHY, &mut lines),
    };
    match result {
        Ok(hidden) => finish_reply(lines, hidden),
        Err(error) => {
            lines.push(Line::error(error));
            Reply { ok: false, lines }
        }
    }
}

fn describe<L: Layout>(
    snap: &InspectSnapshot,
    s: &State<L>,
    reference: &ObjectRef,
    actions: bool,
    lines: &mut Vec<Line>,
) -> Result<bool, String> {
    let t = &snap.table;
    let slot = match reference {
        ObjectRef::Id(id) => L::Slot::from_num(id.0)
            .filter(|&slot| s.object(slot).zone() != Zone::Nowhere)
            .ok_or_else(|| format!("no object @{}", id.0))?,
        _ => super::surgery::resolve_object_in_state(
            s,
            t,
            &snap.build_player_view(),
            reference,
            ObjectFilter::Any,
        )?
        .0
        .to()
        .ok_or("object is no longer in the game")?,
    };
    let object = s.object(slot);
    let title = if object.on_battlefield() {
        permanent(t, s, slot)
    } else {
        object_name(t, s, slot)
    };
    lines.push(Line::from_spans(vec![
        Span::new(TokenClass::ObjectRef, format!("@{} {title}", slot.num())),
        Span::plain(format!(" [{:?}]", object.zone())),
    ]));
    if actions {
        explain(s, t, slot, lines)?;
    } else {
        details(s, t, slot, lines)?;
    }
    Ok(object.zone() == Zone::Library
        || (object.zone() == Zone::Hand && object.owner() != Some(snap.human))
        || object.face().is_face_down()
        || object
            .attached_to()
            .is_some_and(|host| s.object(host).face().is_face_down()))
}

fn explain<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    lines: &mut Vec<Line>,
) -> Result<(), String> {
    let actions = why(s, t, slot).map_err(|_| "could not check all costs in this state")?;
    if actions.is_empty() {
        lines.push(Line::plain("no cast, land play or activated ability"));
        return Ok(());
    }
    lines.push(Line::plain(format!(
        "Actions for P{}",
        s.turn().priority().get()
    )));
    let mut ability_number = 0;
    for (action, failure) in actions {
        let label = match action {
            Action::Cast => "cast".to_owned(),
            Action::PlayLand => "play land".to_owned(),
            Action::IntrinsicMana => "activate intrinsic mana ability".to_owned(),
            Action::Activate(id) => {
                let text = s
                    .abilities(t, slot)
                    .find(|&(key, _)| key == id)
                    .map(|(_, a)| render_ability_read(a, &s.ability_words(t, slot, id)))
                    .unwrap_or_default();
                ability_number += 1;
                format!("activate #{ability_number} {text}")
            }
        };
        let reason = match failure {
            None => "legal",
            Some(Failure::Timing) => "timing restriction",
            Some(Failure::Priority) => "no priority decision is open",
            Some(Failure::LandPlayed) => "no land plays left this turn",
            Some(Failure::Mana) => "cannot pay the mana cost",
            Some(Failure::Cost) => "cannot pay the cost",
            Some(Failure::Target) => "no legal target",
            Some(Failure::Controller) => "wrong controller or owner",
            Some(Failure::Zone) => "not available from this zone",
            Some(Failure::RuleChange) => "forbidden by a rule change",
            Some(Failure::SplitSecond) => "split second is on the stack",
            Some(Failure::Limit) => "activation limit or condition not met",
            Some(Failure::Tapped) => "already tapped",
            Some(Failure::SummoningSickness) => "summoning sickness",
        };
        lines.push(Line::from_spans(vec![
            Span::plain(format!("{label} — ")),
            Span::new(
                if failure.is_some() {
                    TokenClass::Error
                } else {
                    TokenClass::Keyword
                },
                reason,
            ),
        ]));
    }
    Ok(())
}

fn details<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    lines: &mut Vec<Line>,
) -> Result<(), String> {
    let report = object_layers(s, t, slot).map_err(|_| "could not apply all layer effects")?;
    let def = t.def(s.card_really_is(slot));
    let face = def.face(report.printed_face);
    let cost = face.has_mana_cost.then_some(face.cost);
    let printed = characteristics(t, report.printed, cost, face);
    lines.push(Line::plain(format!(
        "printed  {}  {printed}",
        def.face_name(report.printed_face)
    )));
    for a in face.abilities {
        lines.push(Line::plain(format!(
            "  {}",
            vellum_card_text::render_ability(a)
        )));
    }
    let values = s.copiable(slot);
    let face = values.face(t);
    let cost = (face.has_mana_cost && !values.lacks_mana_cost(t)).then(|| values.mana_cost(t));
    let current = characteristics(t, report.current, cost, face);
    let names = values
        .names(t)
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" // ");
    lines.push(Line::plain(format!("current  {names}  {current}")));
    for (id, a) in s.abilities(t, slot) {
        let text = render_ability_read(a, &s.ability_words(t, slot, id));
        lines.push(Line::plain(format!("  {text}")));
    }
    if s.object(slot).on_battlefield() {
        lines.push(Line::plain(format!(
            "controller P{}",
            s.controller(slot).get()
        )));
    }
    for change in report.changes {
        let source = match change.source {
            Source::Card {
                card,
                permanent: Some(at),
            } => format!("@{} {}", at.num(), t.def(card).name),
            Source::Card {
                card,
                permanent: None,
            } => t.def(card).name.to_owned(),
            Source::FaceDown => "face down".to_owned(),
            Source::Counters => "counters".to_owned(),
            Source::Designation => "ability designation".to_owned(),
        };
        let fields = change
            .changed
            .iter()
            .map(|field| match field {
                Characteristic::Power => format!("power {}", { change.after.power }),
                Characteristic::Toughness => format!("toughness {}", { change.after.toughness }),
                Characteristic::Controller => {
                    format!("controller P{}", change.after.controller.get())
                }
                _ => format!("{field:?}"),
            })
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(Line::from_spans(vec![
            Span::new(
                TokenClass::Keyword,
                format!("layer {}  ", layer_label(change.layer)),
            ),
            Span::new(TokenClass::ObjectRef, source),
            Span::plain(format!("  {fields}")),
        ]));
    }
    Ok(())
}

fn layer_label(layer: AppliedLayer) -> &'static str {
    use AppliedLayer::{Copiable, Effect, Text};
    match layer {
        Copiable => "1",
        Effect(Layer::Control) => "2",
        Text => "3",
        Effect(Layer::TypeDefining | Layer::Type) => "4",
        Effect(Layer::ColorDefining | Layer::Color) => "5",
        Effect(Layer::Ability) => "6",
        Effect(Layer::PtDefining) => "7a",
        Effect(Layer::PtSetting) => "7b",
        Effect(Layer::PtModifying) => "7c",
        Effect(Layer::PtSwitching) => "7d",
    }
}

fn characteristics<L: Layout>(
    t: &GameTable,
    d: Derived<L>,
    cost: Option<ManaCost>,
    face: &vellum_card::Face,
) -> String {
    let mut parts = vec![cost.map_or_else(|| "no mana cost".to_owned(), mana_text)];
    let names = |name: &str| name.to_ascii_lowercase().replace('_', " ");
    for &(flag, name) in Supertypes::NAMED {
        if d.supertypes.contains(flag) {
            parts.push(names(name));
        }
    }
    for &(flag, name) in Types::NAMED {
        if d.types.contains(flag) {
            parts.push(names(name));
        }
    }
    parts.extend(
        d.subtypes
            .iter(t.subtypes())
            .map(|kind| kind.name().to_owned()),
    );
    if d.colors.is_empty() {
        parts.push("colorless".to_owned());
    }
    for &(flag, name) in Colors::NAMED {
        if d.colors.contains(flag) {
            parts.push(names(name));
        }
        if d.protection.colors().contains(flag) {
            parts.push(format!("protection from {}", names(name)));
        }
    }
    parts.extend(d.protection.classes().map(|class| {
        let class = match class {
            SourceClass::Creatures => "creatures",
            SourceClass::Instants => "instants",
            SourceClass::Artifacts => "artifacts",
            SourceClass::Sorceries => "sorceries",
            SourceClass::ColoredSpells
            | SourceClass::Spells
            | SourceClass::PermanentsCastThisTurn
            | SourceClass::Subtype(_)
            | SourceClass::Everything => {
                unreachable!("the layer results have no room for this class")
            }
        };
        format!("protection from {class}")
    }));
    if d.types.intersects(Types::CREATURE) {
        let (p, tough) = (d.power, d.toughness);
        parts.push(format!("{p}/{tough}"));
    }
    if let Some(loyalty) = face.loyalty {
        parts.push(format!("loyalty {loyalty}"));
    }
    if let Some(defense) = face.defense {
        parts.push(format!("defense {defense}"));
    }
    for &(flag, name) in Keywords::NAMED {
        if { d.keywords }.contains(flag) {
            parts.push(names(name));
        }
    }
    parts.join(" ")
}
