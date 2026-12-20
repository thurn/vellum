//! Mutants: a card's definition with one node
//! replaced by a neighbouring value.
//!
//! The neighbours of a node are the values a card writer could plausibly have written in its
//! place: another variant of an enum field (`Regeneration`, a `Players` value, a destination
//! zone, an owner for a controller), an amount one higher or one lower, an optional target
//! made required and the reverse, a "may" or an "unless" removed, an `If` condition negated,
//! one element dropped from a `Sequence` and a filter widened to `Filter::Any`.
//!
//! A node no game can read makes no mutant, since no scenario could kill it: a delay that
//! carries no number, the link of a card nothing of which reads it, and a granted spell
//! ability, which is never cast. A mutant that survives is then a real gap, or a pair of
//! definitions that `EQUIVALENT` argues always do the same.
//!
//! A mutant that the definition check ([`CardDef::check`]) refuses makes no mutant either: no
//! card could be written that way, and the engine may assume what the check guarantees, such
//! as a fateseal of exactly one card.
//!
//! A node the code makes no mutant for lands unchecked, so [`unmutated`] lists each one: every
//! place that asks for the neighbours of one node passes them through [`site`], each
//! instruction, ability and face then records a site with no neighbour for each node of its own
//! that its code did not ask about ([`covered`]), and a walk of the definition
//! ([`CardDef::walk`]) counts the nodes the code never reached.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Debug;

use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, Effect, Face, KeywordEffect, Modal, Mode, Node,
    Objects,
};

mod abilities;
mod continuous;
mod costs;
mod effects;
mod faces;
mod modified;
mod operands;
mod roles;
mod targets;
#[cfg(test)]
mod tests;

use abilities::{ability_neighbours, placed, preserve};

/// A card's definition with one node replaced.
pub(super) struct Mutant {
    /// Where the node is: "ability 0, step 1", "ability 2, target 0".
    pub node: String,
    /// What replaced it: "drop step 1", "`Regeneration::Allowed`".
    pub neighbour: String,
    pub kind: Kind,
    pub def: &'static CardDef,
}

/// One node whose neighbours the mutation code asked for.
struct Site {
    /// Where the node is, as a [`Mutant::node`] says it.
    node: String,
    /// The node's vocabulary type and variant ([`what`]).
    what: String,
    found: roles::Coverage,
}

thread_local! {
    /// The sites recorded while [`unmutated`] runs [`mutants`], or `None` when nothing records.
    static SITES: RefCell<Option<Vec<Site>>> = const { RefCell::new(None) };
    /// What each recorded node starts with: a token's name, while its own mutants are made.
    static PREFIX: RefCell<String> = const { RefCell::new(String::new()) };
    /// The node being looked at, for a helper such as `operands::players` that is given a
    /// value but not where it is ([`here`]).
    static HERE: RefCell<String> = const { RefCell::new(String::new()) };
}

fn recording() -> bool {
    SITES.with_borrow(Option::is_some)
}

/// Records that the mutation code asked for the neighbours of one node, and how many it got.
pub(super) fn site<T>(node: &str, what: &str, found: Neighbours<T>) -> Neighbours<T> {
    record(node, || what.to_owned(), found.len());
    found
}

fn record(node: &str, what: impl FnOnce() -> String, found: impl Into<roles::Coverage>) {
    SITES.with_borrow_mut(|sites| {
        if let Some(sites) = sites {
            let node = PREFIX.with_borrow(|prefix| format!("{prefix}{node}"));
            sites.push(Site {
                node,
                what: what(),
                found: found.into(),
            });
        }
    });
}

/// A value's `what`: its type's name `ty`, `::`, and its `Debug` text up to its first `(`,
/// `{` or space, as `Players::ThatPlayer`. A struct is named by its type alone.
fn what<V: Debug>(ty: &str, value: &V) -> String {
    let text = format!("{value:?}");
    let head = text.split(['(', '{', ' ']).next().unwrap_or_default();
    if head == ty {
        ty.to_owned()
    } else {
        format!("{ty}::{head}")
    }
}

/// The current node path set by [`at`].
pub(super) fn current_node() -> String {
    HERE.with_borrow(Clone::clone)
}

/// [`site`] for `value`, of the vocabulary type `ty`, at the node [`at`] names.
pub(super) fn here<T, V: Debug>(ty: &str, value: &V, found: Neighbours<T>) -> Neighbours<T> {
    if !recording() {
        return found;
    }
    let node = HERE.with_borrow(Clone::clone);
    site(&node, &what(ty, value), found)
}

/// Records `value`, of the vocabulary type `ty`, at the node [`at`] names, with `found`
/// neighbours.
pub(super) fn noted<V: Debug>(ty: &str, value: &V, found: usize) {
    if recording() {
        HERE.with_borrow(|node| record(node, || what(ty, value), found));
    }
}

/// Runs `f` with `node` as the node [`here`] records at.
pub(super) fn at<R>(node: &str, f: impl FnOnce() -> R) -> R {
    if !recording() {
        return f();
    }
    let outer = HERE.replace(node.to_owned());
    let out = f();
    HERE.set(outer);
    out
}

/// How many sites have been recorded so far, for [`cover`].
fn recorded_count() -> usize {
    SITES.with_borrow(|sites| sites.as_ref().map_or(0, Vec::len))
}

/// The `what` of a node a walk meets, as its site records it.
fn node_what(node: Node<'_>) -> String {
    match node {
        Node::Filter(v) => what("Filter", v),
        Node::Amount(v) => what("Amount", v),
        Node::Condition(v) => what("Condition", v),
        Node::Objects(v) => what("Objects", v),
        Node::Players(v) => what("Players", v),
        Node::PlacedCounter(v) => what("CounterKind", &v),
    }
}

/// Records a site with no neighbour, at the node [`at`] names, for each node in `nodes` (each a
/// `what`) that no site recorded since the `since`th has. A node held by an instruction whose
/// neighbour code does not ask for its neighbours is then reported as a node no mutant changes,
/// not as one the mutation code never reached.
fn cover(since: usize, nodes: Vec<String>) {
    let mut left = nodes;
    SITES.with_borrow(|sites| {
        for site in sites.iter().flatten().skip(since) {
            if let Some(i) = left.iter().position(|w| *w == site.what) {
                left.swap_remove(i);
            }
        }
    });
    for what in left {
        HERE.with_borrow(|node| record(node, || what, 0));
    }
}

/// Runs `f`, which asks for the neighbours of the part of a definition that `walk` walks, with
/// `node` as the node [`here`] records at, and then records a site with no neighbour for each
/// node of the walk that no site recorded while `f` ran ([`cover`]). A part of an ability or a
/// face whose neighbour code does not reach one of its nodes then reports that node as one no
/// mutant changes, not as one the mutation code never reached.
fn covered<R>(node: &str, walk: impl FnOnce(&mut dyn FnMut(Node<'_>)), f: impl FnOnce() -> R) -> R {
    if !recording() {
        return f();
    }
    at(node, || {
        let since = recorded_count();
        let out = f();
        let mut nodes = Vec::new();
        walk(&mut |part| nodes.push(node_what(part)));
        cover(since, nodes);
        out
    })
}

/// Calls `visit` with each node of `face` that [`CardDef::walk`] meets outside its abilities:
/// its cast condition, the conditions of its alternative costs, and the parts of its
/// additional cost and of its casting options.
fn face_walk(face: &Face, visit: &mut dyn FnMut(Node<'_>)) {
    if let Some(condition) = face.cast_condition {
        condition.walk(visit);
    }
    for option in face.casting {
        if let vellum_card::CastingOption::Alternative {
            condition: Some(condition),
            ..
        } = option
        {
            condition.walk(visit);
        }
    }
    let options = face.casting.iter().flat_map(|option| option.parts());
    for part in face.additional_cost.iter().chain(options) {
        part.walk(visit);
    }
}

/// Runs `f` with each node it records starting with `prefix`.
fn within<R>(prefix: &str, f: impl FnOnce() -> R) -> R {
    if !recording() {
        return f();
    }
    let outer = PREFIX.replace(prefix.to_owned());
    let out = f();
    PREFIX.set(outer);
    out
}

/// Each `what` that has no neighbour any two-player game can tell from the card, with the
/// reason, as [`super::EQUIVALENT`] gives its reasons. [`unmutated`] leaves these out.
pub(super) const NO_NEIGHBOUR: &[(&str, &str)] = &[];

/// The kinds of node a walk meets ([`Node`]), each with the type name its sites record.
const WALKED: [(&str, &str); 6] = [
    ("Filter", "Filter"),
    ("Amount", "Amount"),
    ("Condition", "Condition"),
    ("Objects", "Objects"),
    ("Players", "Players"),
    ("PlacedCounter", "CounterKind"),
];

/// Each node of `def` that no mutant changes: `"<node>: <what>"` for each site that got no
/// neighbour and is not in [`NO_NEIGHBOUR`], then `"unvisited: <kind> x<n>"` for each kind of
/// which the walk of `def` and its tokens meets `n` more nodes than the mutation code recorded.
pub(super) fn unmutated(def: &'static CardDef) -> Vec<String> {
    unmutated_except(def, NO_NEIGHBOUR)
}

/// [`unmutated`], leaving out each `what` that `no_neighbour` lists.
fn unmutated_except(def: &'static CardDef, no_neighbour: &[(&str, &str)]) -> Vec<String> {
    lines(def, &sites(def), no_neighbour)
}

/// [`unmutated_except`]'s lines for `def`, given the sites recorded while its mutants were made.
fn lines(def: &'static CardDef, sites: &[Site], no_neighbour: &[(&str, &str)]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for site in sites {
        let line = format!("{}: {}", site.node, site.what);
        if matches!(site.found, roles::Coverage::Count(0))
            && !no_neighbour.iter().any(|&(what, _)| what == site.what)
            && !out.contains(&line)
        {
            out.push(line);
        }
    }
    let mut walked: BTreeMap<&str, usize> = BTreeMap::new();
    for made in std::iter::once(def).chain(def.tokens.iter().copied()) {
        made.walk(&mut |node| {
            let kind = match node {
                Node::Filter(_) => "Filter",
                Node::Amount(_) => "Amount",
                Node::Condition(_) => "Condition",
                Node::Objects(_) => "Objects",
                Node::Players(_) => "Players",
                Node::PlacedCounter(_) => "PlacedCounter",
            };
            *walked.entry(kind).or_default() += 1;
        });
    }
    for (kind, ty) in WALKED {
        let met = walked.get(kind).copied().unwrap_or_default();
        let prefix = format!("{ty}::");
        let recorded = sites
            .iter()
            .filter(|site| site.what == ty || site.what.starts_with(&prefix))
            .count();
        if met > recorded {
            out.push(format!("unvisited: {kind} x{}", met - recorded));
        }
    }
    out
}

/// The sites recorded while the mutants of `def` are made.
fn sites(def: &'static CardDef) -> Vec<Site> {
    struct Stop;
    impl Drop for Stop {
        fn drop(&mut self) {
            SITES.set(None);
        }
    }
    SITES.set(Some(Vec::new()));
    let stop = Stop;
    let valid = mutants(def);
    let mut sites = SITES.take().unwrap_or_default();
    roles::count_triggers(&mut sites, &valid);
    drop(stop);
    sites
}

fn leak<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

fn leak_slice<T>(values: Vec<T>) -> &'static [T] {
    Vec::leak(values)
}

/// A node's neighbours, each with its name.
type Neighbours<T> = Vec<(String, T)>;

/// Every mutant of `def`, including single changes to the tokens and emblems it makes.
pub(super) fn mutants(def: &'static CardDef) -> Vec<Mutant> {
    let mut out = own_mutants(def);
    for (k, &token) in def.tokens.iter().enumerate() {
        let made = within(&format!("{}: ", token.name), || own_mutants(token));
        for mutant in made {
            out.push(Mutant {
                node: format!("{}: {}", token.name, mutant.node),
                neighbour: mutant.neighbour,
                kind: mutant.kind,
                def: making(def, k, mutant.def),
            });
        }
    }
    out.retain(|mutant| mutant.def.check().is_ok());
    out
}

/// `def` with its `k`th token or emblem replaced by `made`: in [`CardDef::tokens`], so a game's
/// table holds it, and in every instruction that creates the old one, which names it by
/// pointer ([`Effect::CreateTokens`], [`Effect::GetEmblem`]).
pub(super) fn making(def: &'static CardDef, k: usize, made: &'static CardDef) -> &'static CardDef {
    let old = def.tokens[k];
    let mut tokens = def.tokens.to_vec();
    tokens[k] = made;
    let faces: Vec<Face> = def
        .faces
        .iter()
        .map(|face| {
            with(
                face,
                swapped(face.abilities, old, made),
                swapped(face.grants, old, made),
            )
        })
        .collect();
    leak(CardDef {
        name: def.name,
        shape: def.shape,
        faces: leak_slice(faces),
        tokens: leak_slice(tokens),
    })
}

/// `list` with each ability that creates `old` creating `made` instead, in its effect or in
/// one of its modes.
fn swapped(
    list: &'static [Ability],
    old: &'static CardDef,
    made: &'static CardDef,
) -> &'static [Ability] {
    let mut changed = false;
    let abilities: Vec<Ability> = list
        .iter()
        .map(|&ability| {
            if let Some(modal) = ability.modes() {
                let modes: Vec<Option<Effect>> = modal
                    .modes
                    .iter()
                    .map(|mode| replaced(mode.effect, old, made))
                    .collect();
                if modes.iter().all(Option::is_none) {
                    return ability;
                }
                changed = true;
                let modes = modes
                    .into_iter()
                    .zip(modal.modes)
                    .map(|(effect, &mode)| match effect {
                        Some(effect) => Mode {
                            effect: leak(effect),
                            ..mode
                        },
                        None => mode,
                    })
                    .collect();
                return ability.with_modes(leak(Modal {
                    modes: leak_slice(modes),
                    ..*modal
                }));
            }
            match ability.body() {
                Behavior::Data(effect) => match replaced(effect, old, made) {
                    Some(effect) => {
                        changed = true;
                        ability.effect(leak(effect))
                    }
                    None => ability,
                },
                Behavior::Custom(_) => ability,
            }
        })
        .collect();
    if changed { leak_slice(abilities) } else { list }
}

/// `effect` with each instruction that creates `old` creating `made` instead, or `None` if
/// none does. It walks the same children as [`Effect::any`].
fn replaced(
    effect: &'static Effect,
    old: &'static CardDef,
    made: &'static CardDef,
) -> Option<Effect> {
    rewrite(effect, &|effect| match *effect {
        Effect::CreateTokens {
            player,
            token,
            count,
            arrival,
        } if std::ptr::eq(token, old) => Some(Effect::CreateTokens {
            player,
            token: made,
            count,
            arrival,
        }),
        Effect::GetEmblem { player, emblem } if std::ptr::eq(emblem, old) => {
            Some(Effect::GetEmblem {
                player,
                emblem: made,
            })
        }
        Effect::Keyword(keyword) => match *keyword {
            KeywordEffect::Incubate {
                player,
                count,
                token,
            } if std::ptr::eq(token, old) => Some(Effect::Keyword(leak(KeywordEffect::Incubate {
                player,
                count,
                token: made,
            }))),
            KeywordEffect::CreateAttached { player, token, to } if std::ptr::eq(token, old) => {
                Some(Effect::Keyword(leak(KeywordEffect::CreateAttached {
                    player,
                    token: made,
                    to,
                })))
            }
            _ => None,
        },
        _ => None,
    })
}

/// Replaces matching instructions, copying only the branches that contain them.
fn rewrite(
    effect: &'static Effect,
    replace: &impl Fn(&Effect) -> Option<Effect>,
) -> Option<Effect> {
    if let Some(changed) = replace(effect) {
        return Some(changed);
    }
    let inner = |child: &'static Effect| rewrite(child, replace).map(leak);
    match *effect {
        Effect::Sequence(effects) => {
            let steps: Vec<Option<&'static Effect>> = effects.iter().map(inner).collect();
            steps.iter().any(Option::is_some).then(|| {
                Effect::Sequence(leak_slice(
                    steps
                        .iter()
                        .zip(effects)
                        .map(|(changed, step)| changed.map_or(*step, |c| *c))
                        .collect(),
                ))
            })
        }
        Effect::If {
            condition,
            then,
            otherwise,
        } => {
            let (new_then, new_otherwise) = (inner(then), otherwise.and_then(inner));
            (new_then.is_some() || new_otherwise.is_some()).then(|| Effect::If {
                condition,
                then: new_then.unwrap_or(then),
                otherwise: new_otherwise.or(otherwise),
            })
        }
        Effect::May { player, effect } => {
            inner(effect).map(|effect| Effect::May { player, effect })
        }
        Effect::Unless {
            effect,
            player,
            cost,
        } => inner(effect).map(|effect| Effect::Unless {
            effect,
            player,
            cost,
        }),
        Effect::ForEachPlayer { players, effect } => {
            inner(effect).map(|effect| Effect::ForEachPlayer { players, effect })
        }
        Effect::ForEachObject { objects, effect } => {
            inner(effect).map(|effect| Effect::ForEachObject { objects, effect })
        }
        Effect::Repeat { player, body, stop } => {
            inner(body).map(|body| Effect::Repeat { player, body, stop })
        }
        _ => None,
    }
}

/// The mutants of `def`'s own faces and their abilities.
fn own_mutants(def: &'static CardDef) -> Vec<Mutant> {
    let mut out = Vec::new();
    let reads_link = reads_link(def);
    for (f, face) in def.faces.iter().enumerate() {
        let face_name = if f == 0 {
            String::new()
        } else {
            format!("{}: ", face.name)
        };
        let found = covered(
            &format!("{face_name}face"),
            |visit| face_walk(face, visit),
            || faces::neighbours(face, &face_name),
        );
        for (node, kind, neighbour, changed) in found {
            out.push(Mutant {
                node: format!("{face_name}{node}"),
                neighbour,
                kind,
                def: with_face(def, f, changed),
            });
        }
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.permits_cast_while_searching() {
                let mut abilities = face.abilities.to_vec();
                abilities[index] = ability.in_zones(vellum_card::ZoneSet::BATTLEFIELD);
                out.push(Mutant {
                    node: format!("{face_name}ability {index}, search permission"),
                    neighbour: "no permission to cast during a search".to_owned(),
                    kind: Kind::SearchCast,
                    def: with_face(def, f, with(face, leak_slice(abilities), face.grants)),
                });
            }
            if let Some(changed) = every_time(face, index, ability) {
                out.push(Mutant {
                    node: format!("{face_name}ability {index}, trigger frequency"),
                    neighbour: "every time".to_owned(),
                    kind: Kind::TriggerFrequency,
                    def: with_face(def, f, changed),
                });
            }
        }
        for (granted, list) in [(false, face.abilities), (true, face.grants)] {
            for (i, ability) in list.iter().enumerate() {
                // A spell is cast from its face's own spell ability (`Face::spell_ability_with`),
                // never from one granted to it, so a granted spell ability is never cast: it
                // chooses no target and never resolves. On an Aura it is only an enchant
                // ability, and what that may enchant reads no part a mutant would change.
                if granted && ability.kind() == AbilityKind::Spell {
                    let at = format!("{face_name}granted ability {i}");
                    covered(&at, |visit| ability.walk(visit), || ());
                    continue;
                }
                let what = if granted {
                    "granted ability"
                } else {
                    "ability"
                };
                let at = format!("{face_name}{what} {i}");
                let found = covered(
                    &at,
                    |visit| ability.walk(visit),
                    || ability_neighbours(ability, list, (!granted).then_some(face), &at, &placed(def, f, granted, i)),
                );
                for (node, kind, neighbour, changed) in found {
                    if !reads_link && neighbour.starts_with(LINKED) {
                        continue;
                    }
                    let mut abilities = list.to_vec();
                    abilities[i] = changed;
                    let abilities = leak_slice(abilities);
                    let face = if granted {
                        with(face, face.abilities, abilities)
                    } else {
                        with(face, abilities, face.grants)
                    };
                    out.push(Mutant {
                        node,
                        neighbour,
                        kind,
                        def: with_face(def, f, face),
                    });
                }
            }
        }
    }
    out
}

/// A scheduled trigger with no saved resolution data can instead be a standing
/// listener. Remove its scheduling instructions so they still reference only
/// delayed listeners. Triggers that read a carried object or amount need their
/// scheduling effect's context and have no standing equivalent in the vocabulary.
fn every_time(face: &Face, index: usize, ability: &Ability) -> Option<Face> {
    let trigger = ability.trigger().filter(|trigger| trigger.delayed)?;
    let uses_schedule = |effect: &Effect| matches!(effect, Effect::Delay { ability, .. } if ability.index() == index);
    let bodies = face
        .abilities
        .iter()
        .chain(face.grants)
        .filter_map(|ability| match ability.body() {
            Behavior::Data(effect) => Some(effect),
            Behavior::Custom(_) => None,
        });
    if bodies.clone().any(|effect| {
        effect.any(&|e| {
            uses_schedule(e)
                && matches!(
                    e,
                    Effect::Delay {
                        carrying: Some(_),
                        ..
                    } | Effect::Delay {
                        object: Some(_),
                        ..
                    }
                )
        })
    }) || !bodies.clone().any(|effect| effect.any(&uses_schedule))
    {
        return None;
    }
    let standing = vellum_card::Trigger {
        delayed: false,
        next_turn: false,
        ..*trigger
    };
    let changed = preserve(ability, Ability::triggered(leak(standing)));
    let strip = |ability: Ability| match ability.body() {
        Behavior::Data(effect) => rewrite(effect, &|e| uses_schedule(e).then_some(Effect::NOTHING))
            .map_or(ability, |effect| ability.effect(leak(effect))),
        Behavior::Custom(_) => ability,
    };
    let mut abilities = face.abilities.to_vec();
    abilities[index] = changed;
    Some(with(
        face,
        leak_slice(abilities.into_iter().map(strip).collect()),
        leak_slice(face.grants.iter().copied().map(strip).collect()),
    ))
}

/// The name a [`PutOnto::linked`] neighbour starts with.
const LINKED: &str = "linked ";

/// Whether something of `def` reads which objects it put onto the battlefield
/// ([`PutOnto::linked`]): an [`Objects::PutOntoBattlefieldWithThis`] or a target that must have
/// been put onto the battlefield with it ([`TargetSpec::put_with_this`]). The game remembers
/// the link for the abilities of the object that made it alone, so a card with neither has
/// nothing that tells `linked true` from `linked false`, and no such mutant is made.
fn reads_link(def: &CardDef) -> bool {
    let mut reads = false;
    def.walk(&mut |node| {
        reads |= matches!(node, Node::Objects(Objects::PutOntoBattlefieldWithThis));
    });
    let abilities = def
        .faces
        .iter()
        .flat_map(|f| f.abilities.iter().chain(f.grants));
    reads
        || abilities
            .flat_map(Ability::targets)
            .any(|spec| spec.put_with_this)
}

fn with_face(def: &CardDef, index: usize, face: Face) -> &'static CardDef {
    let mut faces: Vec<Face> = def
        .faces
        .iter()
        .map(|f| with(f, f.abilities, f.grants))
        .collect();
    faces[index] = face;
    // A card with bestow lists its bestowed face after its printed one, made of it
    // (`Face::bestowed`): a change to the printed face changes the bestowed one too, and one
    // that drops the bestow leaves a bestowed face that no cast can choose.
    if index == 0 && faces.get(1).is_some_and(Face::is_bestowed) {
        faces[1] = if faces[0].has_bestow() {
            faces[0].bestowed()
        } else {
            Face {
                casting: faces[0].casting,
                ..faces[1]
            }
        };
    }
    leak(CardDef {
        name: def.name,
        shape: def.shape,
        faces: leak_slice(faces),
        tokens: def.tokens,
    })
}

/// `face` with these abilities and granted abilities.
fn with(face: &Face, abilities: &'static [Ability], grants: &'static [Ability]) -> Face {
    Face {
        abilities,
        grants,
        ..*face
    }
}

// Use the same variants for construction and for the witness test's whole set.
macro_rules! mutation_kinds {
    ($($kind:ident),+ $(,)?) => {
        /// The field or instruction operation that changed.
        #[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
        pub(super) enum Kind {
            $($kind),+
        }

        impl Kind {
            #[cfg(test)]
            pub(super) const ALL: &'static [Self] = &[$(Self::$kind),+];
        }
    };
}

mutation_kinds! {
    AbilityCondition,
    ActivatedGeneric,
    AdditionalCost,
    Amount,
    CastingOption,
    CastingOptionPart,
    ChoiceOptional,
    ChoiceVisibility,
    CopyException,
    CopyTargets,
    CostPart,
    DamageRecipients,
    Destination,
    EffectCondition,
    EffectObjects,
    EffectPlayers,
    FreeCast,
    Keyword,
    ManaProduct,
    May,
    ModifyDuration,
    ModifyModification,
    PlacedCounter,
    Prevention,
    PreventionSource,
    PutController,
    PutLink,
    PutTapped,
    Regeneration,
    ReplacementBody,
    ReplacementCondition,
    ReplacementEvent,
    ReplacementRewrite,
    RuleGoverned,
    RulePlayers,
    RuleWhen,
    SearchCast,
    SearchFilter,
    SequenceStep,
    StaticAffected,
    StaticCondition,
    StaticModification,
    TargetFilter,
    TargetOptional,
    TextChangeDuration,
    TriggerCondition,
    TriggerEvent,
    TriggerFrequency,
    TriggerPlayer,
    TriggerSubject,
    Unless,
}
