//! Context-aware grammar completion: [`CompletionContext`], [`Completer`], [`Completions`],
//! [`Item`], and [`longest_common_prefix`].

use std::collections::HashMap;
use std::ops::Range;

use serde::{Deserialize, Serialize};
use vellum_protocol::protocol::{
    Candidate, ObjectId, PlayerView, Side, StackItem, Status, ZoneName,
};

use crate::parse::{ObjectRef, Token, ZONE_NAMES, split_commands, tokenize};
use crate::registry::Registry;
use crate::spec::{ArgKind, CommandSpec, ObjectFilter};

/// Default common counter names offered when a context does not override
/// [`CompletionContext::counter_kinds`].
pub const DEFAULT_COUNTER_KINDS: &[&str] = &[
    "+1/+1",
    "-1/-1",
    "charge",
    "deathtouch",
    "defense",
    "double strike",
    "energy",
    "finality",
    "first strike",
    "flying",
    "haste",
    "hexproof",
    "indestructible",
    "lifelink",
    "lore",
    "loyalty",
    "menace",
    "oil",
    "poison",
    "reach",
    "shield",
    "stun",
    "time",
    "trample",
    "vigilance",
];

/// One completion candidate shown to the user.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    /// Text inserted into the line when accepted (already quoted if needed).
    pub text: String,
    /// Short description shown alongside the item in the completion menu.
    pub detail: String,
}

impl Item {
    /// Creates a completion item with `text` and `detail`.
    pub fn new(text: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            detail: detail.into(),
        }
    }
}

/// Result of a completion request at a cursor position.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Completions {
    /// Byte range in the input line to replace with a chosen item's `text`.
    pub replace: Range<usize>,
    /// Matching completion items in display order.
    pub items: Vec<Item>,
}

impl Completions {
    /// Empty completion result at `cursor`.
    pub fn empty(cursor: usize) -> Self {
        Self {
            replace: cursor..cursor,
            items: Vec::new(),
        }
    }
}

/// Summary of a game object for completion and object-reference resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectSummary {
    pub slot: ObjectId,
    pub name: String,
    pub zone: ZoneName,
    /// True if this object represents a triggered ability on the stack.
    pub triggered: bool,
}

/// One candidate of the open decision for completion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateItem {
    pub index: usize,
    pub label: String,
}

/// Whether a replay checkpoint refers to a human decision or a turn start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CheckpointKind {
    Decision,
    Turn,
}

/// One replay checkpoint for `rewind decision` or `rewind turn` completion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointItem {
    pub kind: CheckpointKind,
    pub index: u32,
    pub detail: String,
}

/// Supplies live game, replay, card store, and save state to the completer and highlighter.
///
/// The client overlay, the socket server, offline save mode, and tests each implement this trait.
pub trait CompletionContext {
    /// The current game view, if a game is loaded.
    fn view(&self) -> Option<&PlayerView> {
        None
    }

    /// Additional objects in hidden zones that edit commands may inspect and modify.
    fn hidden_objects(&self) -> Vec<ObjectSummary> {
        Vec::new()
    }

    /// Player names in the current game (`you`, `opponent`, `opponent-2`, ...).
    fn players(&self) -> Vec<String> {
        if let Some(view) = self.view() {
            view.players
                .sides()
                .map(|(side, _)| side_name(side))
                .collect()
        } else {
            vec!["you".to_owned(), "opponent".to_owned()]
        }
    }

    /// Known counter kinds (defaults to [`DEFAULT_COUNTER_KINDS`]).
    fn counter_kinds(&self) -> Vec<String> {
        DEFAULT_COUNTER_KINDS
            .iter()
            .map(|&name| name.to_owned())
            .collect()
    }

    /// Candidates of the currently open decision, by index and label.
    fn candidates(&self) -> Vec<CandidateItem> {
        let Some(view) = self.view() else {
            return Vec::new();
        };
        let Status::Deciding { decision } = &view.status else {
            return Vec::new();
        };
        decision
            .candidates
            .iter()
            .enumerate()
            .map(|(index, cand)| CandidateItem {
                index,
                label: default_candidate_label(&cand.option, view),
            })
            .collect()
    }

    /// Card names from the card store matching `prefix` (case-insensitive).
    fn card_names(&self, _prefix: &str) -> Vec<String> {
        Vec::new()
    }

    /// Available save file names.
    fn save_files(&self) -> Vec<String> {
        Vec::new()
    }

    /// Decision and turn checkpoints from the current replay.
    fn checkpoints(&self) -> Vec<CheckpointItem> {
        Vec::new()
    }

    /// Optional completions for free-text arguments such as `fixture <name>` or `do <action>`.
    fn text_suggestions(&self, _command: &str, _arg_name: &str, _prefix: &str) -> Vec<Item> {
        Vec::new()
    }

    /// Resolves whether `obj_ref` names at least one object matching `filter`.
    fn resolve_object(&self, obj_ref: &ObjectRef, filter: ObjectFilter) -> bool {
        let objects = collect_objects(self, filter);
        match obj_ref {
            ObjectRef::Id(id) => objects.iter().any(|obj| obj.slot == *id),
            ObjectRef::Name(name) => objects
                .iter()
                .any(|obj| obj.name.eq_ignore_ascii_case(name)),
            ObjectRef::Indexed { name, index } => {
                let count = objects
                    .iter()
                    .filter(|obj| obj.name.eq_ignore_ascii_case(name))
                    .count();
                *index >= 1 && *index <= count
            }
        }
    }

    /// Resolves whether `name` matches a player in this context.
    fn resolve_player(&self, name: &str) -> bool {
        self.players()
            .iter()
            .any(|player| player.eq_ignore_ascii_case(name))
    }

    /// Resolves whether `name` matches a known counter kind.
    fn resolve_counter_kind(&self, name: &str) -> bool {
        self.counter_kinds()
            .iter()
            .any(|kind| kind.eq_ignore_ascii_case(name))
    }

    /// Resolves whether `text` matches an open decision candidate by index or label.
    fn resolve_candidate(&self, text: &str) -> bool {
        let candidates = self.candidates();
        if let Ok(idx) = text.parse::<usize>()
            && candidates.iter().any(|cand| cand.index == idx)
        {
            return true;
        }
        candidates
            .iter()
            .any(|cand| cand.label.eq_ignore_ascii_case(text))
    }

    /// Resolves whether `name` matches a card in the card store.
    fn resolve_card(&self, name: &str) -> bool {
        self.card_names(name)
            .iter()
            .any(|card| card.eq_ignore_ascii_case(name))
    }

    /// Resolves whether `name` matches a save file.
    fn resolve_save(&self, name: &str) -> bool {
        self.save_files()
            .iter()
            .any(|save| save.eq_ignore_ascii_case(name))
    }

    /// Resolves whether `index` matches a replay checkpoint of `kind`.
    fn resolve_checkpoint(&self, kind: Option<CheckpointKind>, index: u32) -> bool {
        self.checkpoints()
            .iter()
            .any(|cp| cp.index == index && kind.is_none_or(|k| cp.kind == k))
    }
}

/// An empty [`CompletionContext`] with no game, replay, or card store.
#[derive(Clone, Copy, Debug, Default)]
pub struct EmptyContext;

impl CompletionContext for EmptyContext {}

/// Formats a [`Side`] as its console player identifier.
pub fn side_name(side: Side) -> String {
    match side.index() {
        0 => "you".to_owned(),
        1 => "opponent".to_owned(),
        k => format!("opponent-{k}"),
    }
}

/// Wraps `text` in double quotes if it contains whitespace, quotes, or semicolons.
pub fn quote_if_needed(text: &str) -> String {
    let needs_quotes = text.is_empty()
        || text
            .chars()
            .any(|c| c.is_ascii_whitespace() || c == '"' || c == ';');
    if !needs_quotes {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        if ch == '"' || ch == '\\' {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
    out
}

/// Computes the longest common prefix of all completion items' `text`.
pub fn longest_common_prefix(items: &[Item]) -> String {
    let Some(first) = items.first() else {
        return String::new();
    };
    let mut prefix: Vec<char> = first.text.chars().collect();
    for item in &items[1..] {
        let mut common = 0;
        for (a, b) in prefix.iter().zip(item.text.chars()) {
            if *a == b {
                common += 1;
            } else {
                break;
            }
        }
        prefix.truncate(common);
        if prefix.is_empty() {
            break;
        }
    }
    prefix.into_iter().collect()
}

/// Grammar-driven completer backed by a [`Registry`].
pub struct Completer<'a, C = ()> {
    registry: &'a Registry<C>,
}

impl<'a, C> Completer<'a, C> {
    /// Creates a completer for `registry`.
    pub fn new(registry: &'a Registry<C>) -> Self {
        Self { registry }
    }

    /// Whether `line` starts with a registered command, so that it is worth suggesting again.
    pub fn knows(&self, line: &str) -> bool {
        self.registry.match_tokens(&tokenize(line)).is_some()
    }

    /// Computes completions for `line` at byte offset `cursor`.
    pub fn complete(&self, line: &str, cursor: usize, ctx: &dyn CompletionContext) -> Completions {
        let cursor = cursor.min(line.len());
        let (seg_offset, segment) = segment_at_cursor(line, cursor);
        let rel_cursor = cursor - seg_offset;
        let before_cursor = &segment[..rel_cursor];
        let tokens = tokenize(before_cursor);

        let trailing_space =
            before_cursor.is_empty() || before_cursor.ends_with(char::is_whitespace);
        let (completed_tokens, current_token): (&[Token], Option<&Token>) =
            if trailing_space && !tokens.last().is_some_and(|t| t.unclosed) {
                (&tokens, None)
            } else {
                let split = tokens.len().saturating_sub(1);
                (&tokens[..split], tokens.last())
            };

        let replace = current_token.map_or(cursor..cursor, |tok| {
            (seg_offset + tok.span.start)..(seg_offset + tok.span.end)
        });
        let prefix = current_token.map_or("", |tok| tok.value.as_str());
        let raw_prefix = current_token.map_or("", |tok| &before_cursor[tok.span.clone()]);

        // Position 0: complete verbs.
        if completed_tokens.is_empty() {
            let items = self.complete_verbs(prefix);
            return Completions { replace, items };
        }

        // Position 1: if token 0 has subverbs, offer them (and also allow direct args if token 0
        // is itself a standalone command, such as `version` vs `version use`).
        if completed_tokens.len() == 1 && self.registry.has_subverbs(&completed_tokens[0].value) {
            let mut items = self.complete_subverbs(&completed_tokens[0].value, prefix);
            if let Some((spec, 1)) = self.registry.match_tokens(completed_tokens) {
                items.extend(self.complete_for_spec(spec, &[], prefix, raw_prefix, ctx));
            }
            return Completions { replace, items };
        }

        let Some((spec, consumed)) = self.registry.match_tokens(completed_tokens) else {
            return Completions::empty(cursor);
        };

        let items =
            self.complete_for_spec(spec, &completed_tokens[consumed..], prefix, raw_prefix, ctx);
        Completions { replace, items }
    }

    fn complete_verbs(&self, prefix: &str) -> Vec<Item> {
        let mut seen = Vec::new();
        let mut items = Vec::new();
        for spec in self.registry.specs() {
            let verb = spec.verb();
            if seen.contains(&verb) {
                continue;
            }
            seen.push(verb);
            if starts_with_ignore_ascii_case(verb, prefix) {
                let detail = if spec.subverb().is_some() && self.registry.get(verb).is_none() {
                    let subs: Vec<&str> = self
                        .registry
                        .subverbs(verb)
                        .into_iter()
                        .filter_map(CommandSpec::subverb)
                        .collect();
                    format!("subcommands: {}", subs.join(", "))
                } else {
                    spec.summary.to_owned()
                };
                items.push(Item::new(verb, detail));
            }
        }
        items
    }

    fn complete_subverbs(&self, verb: &str, prefix: &str) -> Vec<Item> {
        self.registry
            .subverbs(verb)
            .into_iter()
            .filter_map(|spec| {
                let sub = spec.subverb()?;
                starts_with_ignore_ascii_case(sub, prefix).then(|| Item::new(sub, spec.summary))
            })
            .collect()
    }

    fn complete_for_spec(
        &self,
        spec: &CommandSpec,
        prior_args: &[Token],
        prefix: &str,
        raw_prefix: &str,
        ctx: &dyn CompletionContext,
    ) -> Vec<Item> {
        // Walk prior tokens to see whether we expect a flag value and how many positional args
        // have been supplied.
        let mut positional_count = 0usize;
        let mut expect_flag_value: Option<ArgKind> = None;
        let mut used_flags: Vec<&str> = Vec::new();

        for tok in prior_args {
            if expect_flag_value.is_some() {
                expect_flag_value = None;
                continue;
            }
            if !tok.quoted
                && let Some(flag_name) = tok.value.strip_prefix("--")
            {
                if let Some(flag_spec) = spec.flags.iter().find(|f| f.name == flag_name) {
                    used_flags.push(flag_spec.name);
                    expect_flag_value = flag_spec.value;
                }
                continue;
            }
            positional_count += 1;
        }

        if let Some(kind) = expect_flag_value {
            return self.complete_arg_kind(spec, "value", kind, prefix, raw_prefix, ctx);
        }

        // Complete flags when the current token starts with `-`.
        if raw_prefix.starts_with('-') {
            let flag_prefix = prefix.trim_start_matches('-');
            return spec
                .flags
                .iter()
                .filter(|f| {
                    !used_flags.contains(&f.name)
                        && starts_with_ignore_ascii_case(f.name, flag_prefix)
                })
                .map(|f| Item::new(format!("--{}", f.name), f.summary))
                .collect();
        }

        // Complete the next positional argument if one exists.
        if let Some(arg_spec) = spec.args.get(positional_count) {
            return self.complete_arg_kind(
                spec,
                arg_spec.name,
                arg_spec.kind,
                prefix,
                raw_prefix,
                ctx,
            );
        }

        // All positional arguments filled: offer remaining flags.
        spec.flags
            .iter()
            .filter(|f| !used_flags.contains(&f.name))
            .map(|f| Item::new(format!("--{}", f.name), f.summary))
            .collect()
    }

    fn complete_arg_kind(
        &self,
        spec: &CommandSpec,
        arg_name: &str,
        kind: ArgKind,
        prefix: &str,
        raw_prefix: &str,
        ctx: &dyn CompletionContext,
    ) -> Vec<Item> {
        match kind {
            ArgKind::Keyword(allowed) => allowed
                .iter()
                .filter(|kw| starts_with_ignore_ascii_case(kw, prefix))
                .map(|&kw| Item::new(kw, arg_name))
                .collect(),
            ArgKind::Int { min, max } => complete_int(min, max, prefix),
            ArgKind::Object(filter) => complete_objects(ctx, filter, prefix, raw_prefix),
            ArgKind::Player => ctx
                .players()
                .into_iter()
                .filter(|p| starts_with_ignore_ascii_case(p, prefix))
                .map(|p| Item::new(p, "player"))
                .collect(),
            ArgKind::Zone => ZONE_NAMES
                .iter()
                .filter(|(name, _)| starts_with_ignore_ascii_case(name, prefix))
                .map(|(name, _)| Item::new(*name, "zone"))
                .collect(),
            ArgKind::CounterKind => ctx
                .counter_kinds()
                .into_iter()
                .filter(|k| starts_with_ignore_ascii_case(k, prefix))
                .map(|k| Item::new(quote_if_needed(&k), "counter"))
                .collect(),
            ArgKind::Candidate => complete_candidates(ctx, prefix),
            ArgKind::Card => ctx
                .card_names(prefix)
                .into_iter()
                .filter(|name| starts_with_ignore_ascii_case(name, prefix))
                .map(|name| Item::new(quote_if_needed(&name), "card"))
                .collect(),
            ArgKind::Save => ctx
                .save_files()
                .into_iter()
                .filter(|save| starts_with_ignore_ascii_case(save, prefix))
                .map(|save| Item::new(quote_if_needed(&save), "save"))
                .collect(),
            ArgKind::Checkpoint => complete_checkpoints(spec.name, ctx, prefix),
            ArgKind::Text => {
                if spec.name == "help" {
                    self.registry
                        .specs()
                        .filter(|s| starts_with_ignore_ascii_case(s.name, prefix))
                        .map(|s| Item::new(quote_if_needed(s.name), s.summary))
                        .collect()
                } else {
                    ctx.text_suggestions(spec.name, arg_name, prefix)
                }
            }
        }
    }
}

fn segment_at_cursor(line: &str, cursor: usize) -> (usize, &str) {
    let segments = split_commands(line);
    for (offset, seg) in &segments {
        let end = offset + seg.len();
        if cursor >= *offset && cursor <= end {
            return (*offset, *seg);
        }
    }
    (0, line)
}

fn starts_with_ignore_ascii_case(haystack: &str, prefix: &str) -> bool {
    haystack.len() >= prefix.len()
        && haystack.is_char_boundary(prefix.len())
        && haystack[..prefix.len()].eq_ignore_ascii_case(prefix)
}

fn complete_int(min: i64, max: i64, prefix: &str) -> Vec<Item> {
    let detail = format!("integer ({min}..={max})");
    let candidates = [0, 1, 5, 10, 20];
    let mut items: Vec<Item> = candidates
        .into_iter()
        .filter(|&n| n >= min && n <= max)
        .map(|n| n.to_string())
        .filter(|s| s.starts_with(prefix))
        .map(|s| Item::new(s, detail.clone()))
        .collect();
    if items.is_empty() && min <= max {
        let fallback = min.to_string();
        if fallback.starts_with(prefix) {
            items.push(Item::new(fallback, detail));
        }
    }
    items
}

fn complete_objects(
    ctx: &dyn CompletionContext,
    filter: ObjectFilter,
    prefix: &str,
    raw_prefix: &str,
) -> Vec<Item> {
    let objects = collect_objects(ctx, filter);
    if raw_prefix.starts_with('@') || prefix.starts_with('@') {
        let id_prefix = prefix.trim_start_matches('@');
        return objects
            .iter()
            .filter_map(|obj| {
                let id_str = obj.slot.0.to_string();
                id_str.starts_with(id_prefix).then(|| {
                    Item::new(
                        format!("@{}", obj.slot.0),
                        format!("{} ({:?})", obj.name, obj.zone),
                    )
                })
            })
            .collect();
    }

    let mut totals: HashMap<String, usize> = HashMap::new();
    for obj in &objects {
        *totals.entry(obj.name.to_ascii_lowercase()).or_insert(0) += 1;
    }

    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut items = Vec::new();
    for obj in &objects {
        let key = obj.name.to_ascii_lowercase();
        let idx = seen.entry(key.clone()).or_insert(0);
        *idx += 1;
        let label = if totals[&key] > 1 {
            format!("{}#{}", obj.name, *idx)
        } else {
            obj.name.clone()
        };
        if starts_with_ignore_ascii_case(&label, prefix) {
            items.push(Item::new(
                quote_if_needed(&label),
                format!("@{} ({:?})", obj.slot.0, obj.zone),
            ));
        }
    }
    items
}

fn complete_candidates(ctx: &dyn CompletionContext, prefix: &str) -> Vec<Item> {
    ctx.candidates()
        .into_iter()
        .filter(|cand| {
            starts_with_ignore_ascii_case(&cand.label, prefix)
                || cand.index.to_string().starts_with(prefix)
        })
        .map(|cand| Item::new(quote_if_needed(&cand.label), format!("#{}", cand.index)))
        .collect()
}

fn complete_checkpoints(
    command_name: &str,
    ctx: &dyn CompletionContext,
    prefix: &str,
) -> Vec<Item> {
    let filter_kind = match command_name {
        "rewind decision" => Some(CheckpointKind::Decision),
        "rewind turn" => Some(CheckpointKind::Turn),
        _ => None,
    };
    ctx.checkpoints()
        .into_iter()
        .filter(|cp| filter_kind.is_none_or(|k| cp.kind == k))
        .filter(|cp| cp.index.to_string().starts_with(prefix))
        .map(|cp| Item::new(cp.index.to_string(), cp.detail))
        .collect()
}

/// Collects objects from `ctx` matching `filter`, preserving view order.
pub(crate) fn collect_objects<C: CompletionContext + ?Sized>(
    ctx: &C,
    filter: ObjectFilter,
) -> Vec<ObjectSummary> {
    let mut out = Vec::new();
    if let Some(view) = ctx.view() {
        match filter {
            ObjectFilter::Stack | ObjectFilter::StackTrigger => {
                for (pos, item) in view.stack_with_resolving().enumerate() {
                    match item {
                        StackItem::Spell { slot, .. } if filter == ObjectFilter::Stack => {
                            let name = view
                                .objects
                                .iter()
                                .find(|o| o.slot == *slot)
                                .and_then(|o| o.name.clone())
                                .unwrap_or_else(|| format!("Spell #{}", pos + 1));
                            out.push(ObjectSummary {
                                slot: *slot,
                                name,
                                zone: ZoneName::Stack,
                                triggered: false,
                            });
                        }
                        StackItem::Ability {
                            source,
                            name,
                            triggered,
                            ..
                        } => {
                            if filter == ObjectFilter::Stack || *triggered {
                                out.push(ObjectSummary {
                                    slot: source.unwrap_or(ObjectId(pos as u16)),
                                    name: name.clone(),
                                    zone: ZoneName::Stack,
                                    triggered: *triggered,
                                });
                            }
                        }
                        StackItem::Spell { .. } => {}
                    }
                }
            }
            ObjectFilter::Battlefield => {
                for obj in &view.objects {
                    if obj.zone == ZoneName::Battlefield
                        && let Some(name) = &obj.name
                    {
                        out.push(ObjectSummary {
                            slot: obj.slot,
                            name: name.clone(),
                            zone: obj.zone,
                            triggered: false,
                        });
                    }
                }
            }
            ObjectFilter::Any | ObjectFilter::Editable => {
                for obj in &view.objects {
                    if let Some(name) = &obj.name {
                        out.push(ObjectSummary {
                            slot: obj.slot,
                            name: name.clone(),
                            zone: obj.zone,
                            triggered: false,
                        });
                    }
                }
            }
        }
    }

    if matches!(filter, ObjectFilter::Any | ObjectFilter::Editable) {
        for hidden in ctx.hidden_objects() {
            if !out.iter().any(|existing| existing.slot == hidden.slot) {
                out.push(hidden);
            }
        }
    }

    out
}

fn default_candidate_label(option: &Candidate, view: &PlayerView) -> String {
    let slot_name = |slot: ObjectId| -> String {
        view.objects
            .iter()
            .find(|o| o.slot == slot)
            .and_then(|o| o.name.clone())
            .unwrap_or_else(|| format!("@{}", slot.0))
    };
    match option {
        Candidate::Pass => "Pass".to_owned(),
        Candidate::Play => "Play".to_owned(),
        Candidate::Draw => "Draw".to_owned(),
        Candidate::Keep => "Keep".to_owned(),
        Candidate::Mulligan => "Mulligan".to_owned(),
        Candidate::FreeMulligan => "Free mulligan".to_owned(),
        Candidate::Yes => "Yes".to_owned(),
        Candidate::No => "No".to_owned(),
        Candidate::Done => "Done".to_owned(),
        Candidate::Companion => "Companion".to_owned(),
        Candidate::CancelDelayed { index } => format!("Pay to stop {index}"),
        Candidate::EndEffect { index } => format!("Pay to end {index}"),
        Candidate::Object { slot } => slot_name(*slot),
        Candidate::PlayLand { slot, .. } => format!("Play {}", slot_name(*slot)),
        Candidate::Cast { slot, .. } => format!("Cast {}", slot_name(*slot)),
        Candidate::Activate { slot, .. } => format!("Activate {}", slot_name(*slot)),
        Candidate::Attack { slot } => format!("Attack with {}", slot_name(*slot)),
        Candidate::AttackAll { slot } => format!("Attack with all {}", slot_name(*slot)),
        Candidate::Block { slot } => format!("Block with {}", slot_name(*slot)),
        Candidate::Lethal { slot } => format!("Lethal to {}", slot_name(*slot)),
        Candidate::TurnFaceUp { slot } => format!("Turn {} face up", slot_name(*slot)),
        Candidate::PlotTop { slot } => format!("Plot {}", slot_name(*slot)),
        Candidate::Unlock { slot, door } => format!("Unlock {door:?} of {}", slot_name(*slot)),
        Candidate::Lock { slot, door } => format!("Lock {door:?} of {}", slot_name(*slot)),
        Candidate::Mana { slot, color } => format!("Tap {} for {color:?}", slot_name(*slot)),
        Candidate::Pool { color } => format!("Spend {color:?}"),
        Candidate::PayLifeForMana { life, color } => format!("Pay {life} life for {color:?}"),
        Candidate::Number { n } => n.to_string(),
        Candidate::Plan { index } => format!("Plan {index}"),
        Candidate::Player { player } => side_name(*player),
        Candidate::Defender { planeswalker } => {
            planeswalker.map_or_else(|| "Defending player".to_owned(), slot_name)
        }
        Candidate::Trigger { source, .. } => source.map_or_else(
            || "Trigger".to_owned(),
            |s| format!("Trigger {}", slot_name(s)),
        ),
        Candidate::Ability { place } => format!("Ability #{place}"),
    }
}
