//! Generated specs: every card's moments, read from its definition and its scenarios rather
//! than written by hand.
//!
//! Two sources give the candidate moments:
//!
//! - **The card's definition.** A permanent with activated abilities other than mana
//!   abilities gets a stop in its controller's second main phase and on the opponent's end
//!   step, a board with every land tapped (which abilities stay offered), each ability
//!   activated, and the permanent bounced in response to one.
//! - **The card's scenarios** ([`super::scenarios`]). Each is cut at each cast or
//!   activation of the card (played out once shown), at each question its resolution or casting
//!   asks (with a yes or no flipped as well), and at its end.
//!
//! Each candidate is played headless from both seats to its first live decision, and what
//! holds there is recorded in the fixture conditions' words ([`snapshot`]). A candidate whose
//! script cannot be played is dropped and reported; a question that is not the card's is
//! dropped; a candidate that records the same as an earlier one of its scenario is dropped.
//!
//! Labels are short and general: what made the moment, not prose.

use vellum_card_names::names::ISLAND;
use vellum_engine::TurnStep;
use vellum_engine::card::{CardDef, Governed, Keywords, Purpose};
use vellum_scenario::{Action, P0, Permanent, Scenario, Setup};
use vellum_session::prompt::{PartName, ShapeBody};
use vellum_session::protocol::{
    Candidate as ViewCandidate, Combat, DesignationView, ObjectView, PlayerView, StackItem, Status,
    ViewDigest, ZoneName,
};
use vellum_session::script::Subject;

use super::describe::{Reached, play_to_decision_from};
use super::start::{Position, is_faulted};
use super::{Moment, Unreached, View};
use crate::Catalog;
use definition::{activated, from_definition};
use scenarios::from_scenario;

mod definition;
mod review;
mod scenarios;
mod snapshot;

pub use definition::ability_labels;
pub use review::{Checkpoint, ReviewSet, checkpoints};
pub(super) use scenarios::{heading, label_of, playground_action, targets_left, with_libraries};
pub use snapshot::snapshot;

/// One card's generated moments, and the candidates dropped because their scripts could not
/// be played, each with why; and every candidate as played from each seat.
pub struct Generated {
    pub moments: Vec<Moment>,
    pub dropped: Vec<(String, String)>,
    pub played: Vec<Played>,
}

/// One candidate played from one seat to its first live decision: how long that took, the
/// panic that stopped it, if one did (`script-check` reports each as a check), and a digest of
/// what the play produced.
pub struct Played {
    pub name: String,
    pub view: View,
    /// Zero for a candidate that repeats an earlier one of the card and so was not played.
    pub seconds: f64,
    /// The failure reported by script-check, including a terminal decision stall.
    pub panic: Option<String>,
    /// FNV-1a over the JSON of every view the seat was shown, or just the reason a play
    /// stopped short. Playing is deterministic, so a script check of this candidate and seat can only
    /// change its verdict when this digest changes: `specs-check --digests` prints it, and
    /// Ignite reruns the check only then (`ignite/checks/script.toml`).
    pub digest: u64,
}

/// [`Played::digest`]: the views shown or the reason the play did not reach its decision.
fn digest(traced: &Result<Vec<PlayerView>, Unreached>) -> u64 {
    let mut digest = ViewDigest::default();
    match traced {
        Ok(views) => digest.add_views(views),
        Err(Unreached::Panicked(why)) => digest.add(format!("panicked: {why}").as_bytes()),
        Err(Unreached::DecisionBudget) => {
            digest.add(Unreached::DecisionBudget.to_string().as_bytes());
        }
        Err(Unreached::Failed(why)) => digest.add(format!("failed: {why}").as_bytes()),
    }
    digest.finish()
}

/// What made a candidate, which decides whether it is kept once recorded.
#[derive(Clone, PartialEq, Eq)]
enum Kind {
    /// From the definition: always kept.
    Probe,
    /// A scenario's cast or activation of the card, played out once shown: kept unless an
    /// earlier one of the same label stopped at the same question.
    Play,
    /// A question in a scenario: kept if the card's resolution or casting asks it, unless an
    /// earlier moment stopped at the same question.
    Ask,
    /// The other answer to the question at this index: kept if the card asks it, unless an
    /// earlier moment gave the same answer to the same question.
    Flip(usize),
    /// A whole scenario from its start, played out once shown: always kept.
    Whole,
    /// A scenario's activation of the card, the card bounced in response: kept unless an
    /// earlier one of the same label stopped at the same question.
    Bounced,
    /// What follows a scenario's end or flipped answer where the human holds priority on their
    /// turn with the stack empty (they pass, or the game goes on to their next turn): kept
    /// unless an earlier moment ended the same.
    FollowOn,
    /// The board just before a scenario's cast of a card with more than one way to play it
    /// (an alternative or additional cost, cycling), the human live with more than one of them
    /// offered: the first one kept.
    Ways,
}

struct Candidate {
    name: String,
    title: String,
    board: Scenario,
    play: Vec<Action>,
    kind: Kind,
    /// The scenario it is cut from, by its name: the page's heading over its moments. Empty
    /// for the definition's moments.
    group: &'static str,
    /// The card whose cast or activation last came before it, which a question is asked
    /// for: one question asked for two causes is two moments.
    cause: Option<&'static str>,
}

/// The name of each face of the card. A question names the face that is up, so a back face's
/// question doesn't name `def.name`.
fn face_names(def: &'static CardDef) -> impl Iterator<Item = &'static str> {
    def.face_ixs().map(|face| def.face_name(face))
}

/// What a recorded seat's decision is: its kind, what it asks, what asks it.
fn question_of(recorded: &[String]) -> Vec<&str> {
    // Before the first turn, how many cards an opening hand offers to act with is part of the
    // question: one card and two lay out differently.
    let before_the_game = recorded.iter().any(|c| c == "turn 0");
    // The number of options distinguishes a lone legal mode from a choice, and
    // one counter kind from several on the same permanent.
    let mode_choices = recorded
        .iter()
        .any(|c| c.starts_with("mode choices remaining ") || c == "prompt remove-counter-kind");
    let modes = recorded.iter().any(|c| c == "prompt modes");
    recorded
        .iter()
        .map(String::as_str)
        .filter(|c| {
            [
                "decision ",
                "prompt ",
                "resolving ",
                "casting ",
                "asking about ",
                "mana choices remaining ",
                "mode choices remaining ",
            ]
            .iter()
            .any(|p| c.starts_with(p))
                || (modes && *c == "1 candidates")
                || ((before_the_game || mode_choices) && c.ends_with(" candidates"))
        })
        .collect()
}

/// A record with its turn number left out: two moments that end the same way a turn apart
/// show the same thing. Its step stays: stopping in another step is another moment.
fn timeless(recorded: &[String]) -> Vec<&str> {
    recorded
        .iter()
        .map(String::as_str)
        .filter(|c| !c.starts_with("turn "))
        .collect()
}

pub fn generate(
    catalog: &'static Catalog,
    def: &'static CardDef,
    scenarios: &'static [Scenario],
) -> Generated {
    let mut candidates = from_definition(def);
    for scenario in scenarios {
        from_scenario(catalog, def, scenario, &mut candidates);
    }
    let mut played = Vec::new();
    let mut plays = Vec::new();
    let mut recorded = match record(catalog, def, &candidates, &mut plays, &mut played) {
        Ok(records) => records,
        Err(stall) => return stalled(stall),
    };
    // Run the preliminary selection only for cards whose activated abilities can add follow-ons,
    // and reuse it when no follow-ons were produced.
    let mut dropped = Vec::new();
    let kept = if activated(def.front()).is_empty() {
        select(def, &candidates, &recorded, &mut dropped)
    } else {
        let kept = select(def, &candidates, &recorded, &mut dropped);
        let follow: Vec<Candidate> = (0..candidates.len())
            .filter(|&i| kept[i])
            .filter_map(|i| Some((&candidates[i], recorded[i].as_ref().ok()?)))
            .flat_map(|(c, r)| follow_ons(c, r))
            .collect();
        if follow.is_empty() {
            kept
        } else {
            match record(catalog, def, &follow, &mut plays, &mut played) {
                Ok(records) => recorded.extend(records),
                Err(stall) => return stalled(stall),
            }
            candidates.extend(follow);
            dropped.clear();
            select(def, &candidates, &recorded, &mut dropped)
        }
    };
    // Each scenario's moments together, the follow-ons after the rest, in the order the
    // scenarios first appear: the definition's first.
    let mut first_group: std::collections::HashMap<&'static str, usize> =
        std::collections::HashMap::new();
    for (i, c) in candidates.iter().enumerate() {
        first_group.entry(c.group).or_insert(i);
    }
    let mut order: Vec<usize> = (0..candidates.len()).filter(|&i| kept[i]).collect();
    order.sort_by_key(|&i| first_group.get(candidates[i].group).copied());
    let moments = order
        .into_iter()
        .map(|i| (&candidates[i], &recorded[i]))
        .filter_map(|(c, r)| {
            let r = r.as_ref().ok()?;
            let title = match c.kind {
                Kind::Ask => format!("{}{}", c.title, question(&r.conditions[0])),
                _ => c.title.clone(),
            };
            Some(moment(c, title, Some(&r.conditions)))
        })
        .collect();
    Generated {
        moments,
        dropped,
        played,
    }
}

#[derive(Clone)]
struct Recorded {
    conditions: [Vec<String>; 2],
    /// Some decisions are made in a turn step without a source on the stack.
    /// One seat can still be assigning creatures while the other replay has reached
    /// the next player's choices. Compare both to keep the intervening assignments.
    step_choices: [Option<usize>; 2],
    /// The question is about this card, though another card's spell or ability is resolving.
    about_card: bool,
    /// Two looks can ask the same question and offer the same cards but require different
    /// numbers of them, so keep a live picker for each required count.
    split_pick_count: Option<u16>,
    /// The zones the choices of an exile cost lie in. A craft that takes permanents, one that
    /// takes graveyard cards and one that takes either ask one question in three layouts.
    cost_zones: Vec<ZoneName>,
    /// The names of what can be sacrificed, where some of it lies behind another permanent.
    attached_sacrifices: Vec<String>,
}

impl Recorded {
    fn same_question(&self, other: &Self) -> bool {
        self.step_choices == other.step_choices
            && self.split_pick_count == other.split_pick_count
            && self.cost_zones == other.cost_zones
            && self.attached_sacrifices == other.attached_sacrifices
            && question_of(&self.conditions[0]) == question_of(&other.conditions[0])
    }
}

/// Whether the open question is this card's though another's spell or ability asks it. Cipher
/// grants the trigger to the creature, and the offer names the encoded card. Replacements of a
/// draw that one permanent made are chosen between as the spell that draws resolves. A die is
/// ignored or changed while whatever rolled it resolves.
fn is_about_card(view: &PlayerView, def: &'static CardDef) -> bool {
    let Status::Deciding { decision } = &view.status else {
        return false;
    };
    matches!(
        decision.prompt.purpose,
        Purpose::CastEncodedCopy
            | Purpose::Replace
            | Purpose::IgnoreDie
            | Purpose::AdjustDie
            | Purpose::DieDirection
            | Purpose::ExchangeDie
            | Purpose::ExchangeBaseStat
    ) && view.objects.iter().any(|o| {
        decision.prompt.about.contains(&o.slot)
            && o.name
                .as_deref()
                .is_some_and(|name| face_names(def).any(|face| face == name))
    })
}

fn in_sector(object: &ObjectView) -> bool {
    object
        .designations
        .iter()
        .any(|d| matches!(d, DesignationView::Sector { .. }))
}

/// Keep the live decision for a permanent that may stay tapped or limits its
/// own blockers, and blocks chosen for another player, whose creatures the player then
/// selects. A second candidate changes what the player can select.
fn step_choices(view: &PlayerView, def: &'static CardDef) -> Option<usize> {
    let Status::Deciding { decision } = &view.status else {
        return None;
    };
    let prompt = &decision.prompt;
    let involved = match prompt.purpose {
        // An ability asks for its targets and costs before it resolves. Its
        // source is on the stack, while the marked objects are the choices.
        Purpose::TapCost | Purpose::Target
            if prompt.is(Purpose::TapCost)
                || (prompt.part == PartName::Count
                    && matches!(prompt.body, ShapeBody::Pick { most: 2.., .. })) =>
        {
            matches!(view.stack.last(), Some(StackItem::Ability { name, .. })
                if face_names(def).any(|face| face == name))
        }
        // Each assignment shows the previous creature's new badge. The same three
        // options remain available even when every creature is in one sector.
        Purpose::Sector if !prompt.about.is_empty() => {
            return view
                .objects
                .iter()
                .any(|o| Some(o.slot) == decision.source && o.name.as_deref() == Some(def.name))
                .then(|| view.objects.iter().filter(|o| in_sector(o)).count());
        }
        Purpose::KeepTapped => view.objects.iter().any(|o| {
            o.name.as_deref() == Some(def.name)
                && prompt
                    .marks
                    .iter()
                    .any(|m| m.on == Subject::Object { slot: o.slot })
        }),
        Purpose::Block if decision.acting_for.is_some() => true,
        Purpose::Block if def.front().keywords.contains(Keywords::SPACE_SCULPTOR) => view
            .objects
            .iter()
            .any(|o| matches!(o.combat, Some(Combat::Attacking { .. })) && in_sector(o)),
        Purpose::Block => {
            def.front().abilities.iter().any(|a| {
                a.rule()
                    .is_some_and(|r| matches!(r.what, Governed::BlockedBy { .. }))
            }) && view.objects.iter().any(|o| {
                o.name.as_deref() == Some(def.name)
                    && matches!(o.combat, Some(Combat::Attacking { .. }))
            })
        }
        _ => false,
    };
    involved.then_some(prompt.marks.len())
}

fn split_pick_count(view: &PlayerView) -> Option<u16> {
    let Status::Deciding { decision } = &view.status else {
        return None;
    };
    let ShapeBody::Split { piles } = &decision.prompt.body else {
        return None;
    };
    piles.first().and_then(|pile| pile.exactly)
}

fn cost_zones(view: &PlayerView) -> Vec<ZoneName> {
    let Status::Deciding { decision } = &view.status else {
        return Vec::new();
    };
    if decision.prompt.purpose != Purpose::ExileCost {
        return Vec::new();
    }
    let marked = |slot| (decision.prompt.marks.iter()).any(|m| m.on == Subject::Object { slot });
    let mut zones = Vec::new();
    for object in view.objects.iter().filter(|o| marked(o.slot)) {
        if !zones.contains(&object.zone) {
            zones.push(object.zone);
        }
    }
    zones.sort_unstable_by_key(|&zone| zone as u8);
    zones
}

/// The permanents the open decision can sacrifice, or none when it asks for no sacrifice.
pub(super) fn sacrifices(view: &PlayerView) -> Vec<&ObjectView> {
    let Status::Deciding { decision } = &view.status else {
        return Vec::new();
    };
    if decision.prompt.purpose != Purpose::Sacrifice {
        return Vec::new();
    }
    (decision.candidates.iter())
        .filter_map(|candidate| match candidate.option {
            ViewCandidate::Object { slot } => view.objects.iter().find(|o| o.slot == slot),
            _ => None,
        })
        .collect()
}

/// Keep a sacrifice that can take an Aura, Equipment or Role behind another permanent once for
/// each set of candidates: whether the permanent in front is one too changes what a press on it
/// does. Empty when nothing that can be sacrificed is attached.
fn attached_sacrifices(view: &PlayerView) -> Vec<String> {
    let candidates = sacrifices(view);
    if candidates.iter().all(|o| o.attached_to.is_none()) {
        return Vec::new();
    }
    let mut names: Vec<String> = candidates.iter().filter_map(|o| o.name.clone()).collect();
    names.sort_unstable();
    names
}

/// A play of a card's candidates, kept for the later candidates that repeat it.
struct Play {
    setup: Setup,
    actions: &'static [Action],
    /// The actions played out once the moment is shown.
    shown: Vec<Action>,
    /// Each seat's digest and panic, in the order of [`View::ALL`].
    seats: [(u64, Option<String>); 2],
    recorded: Result<Recorded, String>,
}

impl Play {
    /// Whether playing `c` would play this again. A play is made from its starting position and
    /// its actions alone, and is shown from where the set-up actions end.
    fn repeats(&self, c: &Candidate) -> bool {
        self.actions == c.board.actions && self.shown == c.play && self.setup == c.board.setup
    }
}

/// A later candidate or the other seat can repeat the same loop. Report just the
/// failing check and publish no partial set of moments for this card.
fn stalled(play: Played) -> Generated {
    Generated {
        moments: Vec::new(),
        dropped: vec![(play.name.clone(), Unreached::DecisionBudget.to_string())],
        played: vec![play],
    }
}

/// Each candidate played from both seats to its first live decision, and what held there; each
/// seat's play goes to `played`.
///
/// A candidate that repeats one of `plays` takes its result and is not played. The scenarios
/// generated for a card often share a position and their first actions, so cutting each of them
/// at every question gave the same play again under another name: 39% of the plays of 40 cards.
fn record(
    catalog: &'static Catalog,
    def: &'static CardDef,
    candidates: &[Candidate],
    plays: &mut Vec<Play>,
    played: &mut Vec<Played>,
) -> Result<Vec<Result<Recorded, String>>, Played> {
    candidates
        .iter()
        .map(|c| {
            // A test's injected panic belongs to the scenario it names, not to its repeats.
            let faulted = is_faulted(&c.board);
            if !faulted && let Some(earlier) = plays.iter().find(|p| p.repeats(c)) {
                for (view, (digest, panic)) in View::ALL.into_iter().zip(&earlier.seats) {
                    played.push(Played {
                        name: c.name.clone(),
                        view,
                        seconds: 0.0,
                        panic: panic.clone(),
                        digest: *digest,
                    });
                }
                return Ok(earlier.recorded.clone());
            }
            let m: &'static Moment = Box::leak(Box::new(moment(c, c.title.clone(), None)));
            let starting = match Position::of(catalog, &m.board) {
                Ok(pos) => pos,
                Err(why) => {
                    let err: Result<Vec<PlayerView>, Unreached> =
                        Err(Unreached::Failed(why.clone()));
                    let d = digest(&err);
                    for view in View::ALL {
                        played.push(Played {
                            name: c.name.clone(),
                            view,
                            seconds: 0.0,
                            panic: None,
                            digest: d,
                        });
                    }
                    return Ok(Err(why));
                }
            };
            let mut play = |view, position| {
                let started = std::time::Instant::now();
                let traced = play_to_decision_from(catalog, m, view, Some(position))
                    .map(Reached::into_views);
                let check = Played {
                    name: c.name.clone(),
                    view,
                    seconds: started.elapsed().as_secs_f64(),
                    panic: match &traced {
                        Err(Unreached::Panicked(why)) => Some(why.clone()),
                        Err(why @ Unreached::DecisionBudget) => Some(why.to_string()),
                        _ => None,
                    },
                    digest: digest(&traced),
                };
                if matches!(traced, Err(Unreached::DecisionBudget)) {
                    return Err(check);
                }
                played.push(check);
                Ok(traced
                    .map(|mut views| views.pop().expect("a reached moment has a final view"))
                    .map_err(String::from))
            };
            let yours = play(View::Yours, starting.clone())?;
            let theirs = play(View::Theirs, starting)?;
            let recorded = yours.and_then(|yours| {
                let theirs = theirs?;
                Ok(Recorded {
                    step_choices: [step_choices(&yours, def), step_choices(&theirs, def)],
                    about_card: is_about_card(&yours, def) || is_about_card(&theirs, def),
                    split_pick_count: split_pick_count(&yours),
                    cost_zones: cost_zones(&yours),
                    attached_sacrifices: attached_sacrifices(&yours),
                    conditions: [snapshot(&yours, def), snapshot(&theirs, def)],
                })
            });
            if !faulted {
                let [.., yours, theirs] = &played[..] else {
                    unreachable!("both seats were just played");
                };
                plays.push(Play {
                    setup: c.board.setup,
                    actions: c.board.actions,
                    shown: c.play.clone(),
                    seats: [yours, theirs].map(|p| (p.digest, p.panic.clone())),
                    recorded: recorded.clone(),
                });
            }
            Ok(recorded)
        })
        .collect()
}

/// Before the first turn, a question other than a mulligan belongs to the card's
/// opening-hand action. No stack entry names the source.
fn opening_question(seat: &[String]) -> bool {
    seat.iter().any(|c| c == "turn 0")
        && seat.iter().any(|c| c.starts_with("prompt "))
        && !seat
            .iter()
            .any(|c| c.starts_with("prompt mulligan") || c.starts_with("prompt put-on-bottom"))
}

/// Which candidates are kept, by their kinds' rules; those that could not be played go to
/// `dropped`, with why.
fn select(
    def: &'static CardDef,
    candidates: &[Candidate],
    recorded: &[Result<Recorded, String>],
    dropped: &mut Vec<(String, String)>,
) -> Vec<bool> {
    fn label(c: &Candidate) -> Option<&str> {
        c.title.rsplit(" · ").next()
    }
    let mine: Vec<String> = face_names(def)
        .flat_map(|name| {
            ["resolving", "casting", "asking about"].map(|what| format!("{what} {name}"))
        })
        .collect();
    let asks = |r: &Recorded| {
        r.step_choices.iter().any(Option::is_some)
            || r.about_card
            || r.conditions.iter().flatten().any(|c| mine.contains(c))
            || r.conditions.iter().any(|seat| opening_question(seat))
    };
    let mut ways_labels: Option<(String, String, bool, Vec<String>)> = None;
    let mut kept = vec![false; candidates.len()];
    for (i, c) in candidates.iter().enumerate() {
        let r = match &recorded[i] {
            Ok(r) => r,
            Err(e) => {
                dropped.push((c.name.clone(), e.clone()));
                continue;
            }
        };
        let earlier = |same: &dyn Fn(&Candidate, &Recorded) -> bool| {
            (0..i).any(|j| {
                kept[j]
                    && recorded[j]
                        .as_ref()
                        .is_ok_and(|rj| same(&candidates[j], rj))
            })
        };
        let same_question =
            |cj: &Candidate, rj: &Recorded| cj.cause == c.cause && rj.same_question(r);
        let ended_alike = |_: &Candidate, rj: &Recorded| {
            timeless(&rj.conditions[0]) == timeless(&r.conditions[0])
                && timeless(&rj.conditions[1]) == timeless(&r.conditions[1])
                && rj.split_pick_count == r.split_pick_count
        };
        kept[i] = match c.kind {
            Kind::Probe | Kind::Whole => true,
            // An activation that ends its scenario shows what the whole of it shows.
            Kind::Play | Kind::Bounced => !earlier(&|cj, rj| {
                (cj.kind == c.kind || cj.kind == Kind::Probe)
                    && label(cj) == label(c)
                    && rj.same_question(r)
                    || cj.kind == Kind::Whole && cj.group == c.group && ended_alike(cj, rj)
            }),
            Kind::Ask => {
                asks(r)
                    && !earlier(&|cj, rj| {
                        matches!(cj.kind, Kind::Ask | Kind::Play | Kind::Probe)
                            && same_question(cj, rj)
                    })
            }
            // The other answer to a question the card asks, unless an earlier moment gave it
            // to the same question for the same cause.
            Kind::Flip(j) => recorded[j].as_ref().is_ok_and(|rj| {
                asks(rj)
                    && !(0..i).any(|k| {
                        kept[k]
                            && label(&candidates[k]) == label(c)
                            && candidates[k].cause == c.cause
                            && matches!(candidates[k].kind, Kind::Flip(p)
                            if recorded[p].as_ref().is_ok_and(|rp| {
                                rp.same_question(rj)
                            }))
                    })
            }),
            Kind::FollowOn => !earlier(&ended_alike),
            // More than one way offered, or one that is not a cast, such as ninjutsu, which
            // opens the choice with the cast beside it.
            Kind::Ways => {
                let (ways_to_play, castable, has_keyed, hand_offers) = ways_labels
                    .get_or_insert_with(|| {
                        let hand_offers = definition::hand_activated(def.front())
                            .into_iter()
                            .map(|k| format!("offers {} ability {k}", def.name))
                            .collect();
                        let has_keyed = def
                            .front()
                            .casting
                            .iter()
                            .any(|o| o.cost_keyword().is_some());
                        (
                            format!("ways to play {}", def.name),
                            format!("castable {}", def.name),
                            has_keyed,
                            hand_offers,
                        )
                    });
                let hand_way = hand_offers.iter().any(|l| r.conditions[0].contains(l));
                // A card with a keyed casting option (sneak, jump-start, harmonize) can have
                // only that one way castable where it is, such as from the graveyard or in the
                // declare blockers step. The cast is then offered alone, and the moment shows
                // that offer.
                let keyed_window = *has_keyed && r.conditions[0].contains(castable);
                (r.conditions[0].contains(ways_to_play) || hand_way || keyed_window)
                    && !earlier(&|cj, _| cj.kind == Kind::Ways)
            }
        };
    }
    kept
}

/// What follows a scenario's moment where the human holds priority on their turn with the
/// stack empty: they pass (where does the card stop them next?), and the game goes on to their
/// next turn (what does it offer once their permanents untap?).
fn follow_ons(c: &Candidate, r: &Recorded) -> Vec<Candidate> {
    if !matches!(c.kind, Kind::Whole | Kind::Flip(_)) {
        return Vec::new();
    }
    let yours = &r.conditions[0];
    let holds = |c: &str| yours.iter().any(|y| y == c);
    if !holds("decision priority")
        || !holds("your turn")
        || yours.iter().any(|y| y.starts_with("stack "))
    {
        return Vec::new();
    }
    let Some(turn) = yours
        .iter()
        .find_map(|y| y.strip_prefix("turn ")?.parse::<u16>().ok())
    else {
        return Vec::new();
    };
    let setup = leak([c.board.actions, &c.play[..]].concat());
    let base = c.board.actions(setup);
    let next = |name: &str, title: &str, play: Vec<Action>| Candidate {
        name: format!("{}-{name}", c.name),
        title: if c.kind == Kind::Whole {
            title.to_owned()
        } else {
            format!("{}, {}", c.title, title.to_lowercase())
        },
        board: base,
        play,
        kind: Kind::FollowOn,
        group: c.group,
        cause: c.cause,
    };
    vec![
        next("pass", "Then pass", vec![Action::pass(P0)]),
        next(
            "next-turn",
            "Next turn",
            vec![Action::AdvanceTo {
                turn: turn + 2,
                step: TurnStep::PrecombatMain,
            }],
        ),
    ]
}

/// A question's label, from what was recorded at it: "Ask: move", or its kind.
fn question(recorded: &[String]) -> String {
    recorded
        .iter()
        .find_map(|c| c.strip_prefix("prompt "))
        .or_else(|| recorded.iter().find_map(|c| c.strip_prefix("decision ")))
        .map_or_else(|| "Question".to_owned(), |q| format!("Ask: {q}"))
}

fn leak<T>(items: Vec<T>) -> &'static [T] {
    Box::leak(items.into_boxed_slice())
}

fn moment(c: &Candidate, title: String, recorded: Option<&[Vec<String>; 2]>) -> Moment {
    let strs = |v: &Vec<String>| -> &'static [&'static str] {
        leak(
            v.iter()
                .map(|s| &*Box::leak(s.clone().into_boxed_str()))
                .collect(),
        )
    };
    let mut m = Moment::new(
        Box::leak(c.name.clone().into_boxed_str()),
        Box::leak(title.into_boxed_str()),
        c.board,
    )
    .play(leak(c.play.clone()));
    m.group = c.group;
    m.recorded = recorded.map(|[y, t]| [strs(y), strs(t)]);
    m
}

/// Reuse the definition's prepared ability boards, without its stop and failure probes.
pub(super) fn playground_probes(def: &'static CardDef) -> Vec<Moment> {
    from_definition(def)
        .into_iter()
        .filter(|c| c.name.starts_with("ability-"))
        .map(|mut c| {
            c.name = format!("playground-{}", c.name);
            moment(&c, c.title.clone(), None)
        })
        .collect()
}

/// Supply printed casting resources to a play-from-hand fallback. The engine still owns
/// affordability and payment; this only builds a testing position.
pub(super) fn fund_cast(catalog: &'static Catalog, def: &CardDef, mut board: Scenario) -> Scenario {
    let cost = def.front().cost;
    let mut permanents: Vec<Permanent> = board.setup.players[0].all_permanents().collect();
    let basics = ["Plains", "Island", "Swamp", "Mountain", "Forest", "Wastes"];
    for (name, count) in basics.into_iter().zip(cost.symbols) {
        if catalog.cards.cards().iter().any(|d| d.name == name) {
            permanents.extend(std::iter::repeat_n(
                Permanent::new(name),
                usize::from(count),
            ));
        }
    }
    // A hybrid symbol such as {R/W} is paid with either color, and the Islands below can pay
    // neither pair of a card that has no blue in its cost, so fund it with its first color.
    for (pair, colors) in vellum_engine::card::Hybrid::PAIRS.into_iter().enumerate() {
        let basic = basics[colors.trailing_zeros() as usize];
        if catalog.cards.cards().iter().any(|d| d.name == basic) {
            permanents.extend(std::iter::repeat_n(
                Permanent::new(basic),
                usize::from(cost.hybrid.count(pair)),
            ));
        }
    }
    // Each symbol such as {2/W} is paid with its color too.
    for (color, basic) in basics.into_iter().enumerate().take(5) {
        if catalog.cards.cards().iter().any(|d| d.name == basic) {
            permanents.extend(std::iter::repeat_n(
                Permanent::new(basic),
                usize::from(cost.hybrid.monocolored().count(color)),
            ));
        }
    }
    permanents.extend(std::iter::repeat_n(
        Permanent::new(ISLAND),
        usize::from(cost.generic) + 2,
    ));
    board = board.replace_permanents(P0, leak(permanents));
    board
}
