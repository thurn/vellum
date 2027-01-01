//! The question which permission a card is played from a graveyard under, or cast from the top of a
//! library under, where several let its player do so.
//!
//! See [CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013): "A player can begin to cast a
//! spell only if a rule or effect allows that player to cast it". The player chooses which of several
//! such effects they use. They are asked only where the open permissions differ: in what they say of
//! the card, or in what else each could still be used for. The question comes before the card moves,
//! since a permission may be for only some cards of the zone, and so before anything else of the
//! spell is announced or the land asks anything.
//!
//! The choices are permanents, one for each kind of permission, and beside them the rule change that
//! is relied on without a question ([`super::rule`]), which an effect or an emblem may make and so has
//! no permanent to show: declining every permanent uses it. Two rule changes are never told apart
//! here, and one that asks for life or changes the spell's types is left out, because what the player
//! can pay was found for the permission relied on without a question.
//!
//! From the top of a library the choice is between the permissions for one cast each turn
//! ([`library_permitters`]), and no rule change is offered beside them.
//!
//! Implements: none. Asks which permission its parent module finds is used (see CR 601.3).

use vellum_card::{Ability, Castings, EachTurnSays, FaceIx, Words};

use super::{Under, accepting, among_all, each_type, own_counters, relied_on, rule, shared, terms};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::casting::land::face::{land_face, own_permission};
use crate::casting::land::{permitted_lands, play_land, rule_lands};
use crate::casting::legal::library_permitters;
use crate::casting::steps::begin_cast;
use crate::continuous::rule_change;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{Pending, RuleId, State, Zone};
use crate::table::{Capability, GameTable};

/// A card in a graveyard or a library that a player is about to play: its slot, the face it is played with, and
/// what the spell is cast for, or `None` for a land.
type Played<L> = (<L as Layout>::Slot, FaceIx, Option<Castings>);

/// The permissions a card may be played under that differ from each other.
struct Choices<L: Layout> {
    /// One permanent for each kind of permission that permanents give.
    permanents: Vec<L::Slot>,
    /// Whether a rule change lets the player play it too.
    by_rule: bool,
}

impl<L: Layout> Choices<L> {
    const NONE: Self = Choices {
        permanents: Vec::new(),
        by_rule: false,
    };

    /// `permanents`, and a rule change if `by_rule`. Beside a rule change that is `plain`, one that
    /// says nothing of the card and is never used up, a permanent's permission that says nothing
    /// either has no use.
    fn among(
        s: &State<L>,
        t: &GameTable,
        mut permanents: Vec<L::Slot>,
        by_rule: bool,
        plain: bool,
    ) -> Self {
        if by_rule && plain {
            permanents.retain(|&slot| says_something(s, t, slot));
        }
        Choices {
            permanents,
            by_rule,
        }
    }

    fn differ(&self) -> bool {
        self.permanents.len() + usize::from(self.by_rule) > 1
    }
}

/// Whether the permission of the permanent in `slot` says something of the card played under it.
fn says_something<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.abilities(t, slot).any(|(_, ability)| {
        (ability.graveyard_play()).is_some_and(|play| !play.changed.is_empty())
            || ability.marks_graveyard_cast()
                && !matches!(ability.graveyard_cast_says(), EachTurnSays::Among(_))
    })
}

/// Adds the permanent in `slot` to `kept`, unless the permission `ability` of one there is the same
/// ability, read with the same words and the same number of counters.
fn keep<'t, L: Layout>(
    kept: &mut Vec<(L::Slot, &'t Ability, Words, u32)>,
    (slot, ability, words, counted): (L::Slot, &'t Ability, Words, u32),
) {
    let alike = |&(_, other, read, number): &(L::Slot, &Ability, Words, u32)| {
        std::ptr::eq(other, ability) && read == words && number == counted
    };
    if !kept.iter().any(alike) {
        kept.push((slot, ability, words, counted));
    }
}

/// The rule change that may be chosen for the spell beside a permanent's permission.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn rule_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, at): (L::Slot, FaceIx),
    costs: Castings,
) -> Option<RuleId> {
    let face = s.copiable(slot).turned(t, at).face(t);
    let x = super::least_x(s, t, player, face, costs);
    let own = rule_change::plays_as_held(s, t, player, slot);
    rule(s, t, player, slot, face, x, own)
        .filter(|&(id, life)| life == 0 && terms(t, id).changed.is_empty())
        .map(|(id, _)| id)
}

/// Whether casting the card in `slot`, still in a graveyard, as its face `at` with `costs` uses a way
/// of its own to be cast from there, and so no permission of a rule change or a permanent.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn has_own_way<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    at: FaceIx,
    costs: Castings,
) -> bool {
    let face = s.copiable(slot).turned(t, at).face(t);
    let own_cost = costs.paid(face, t.keyed_grants()).any(|option| {
        option.from_graveyard()
            || crate::casting::legal::uses_self_cast_permission(face, option.option_kind())
    });
    own_cost
        || super::keyed::pays(s, t, player, slot, face, costs)
        || crate::casting::start::permission(s, t, player, slot, at).is_some()
        || (rule_change::plays_as_held(s, t, player, slot)
            && crate::casting::legal::use_self_graveyard_permission(s, t, player, slot, at))
}

/// What the spell of the card in `slot`, cast as its face `at` for `costs`, may be cast under.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn for_spell<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, at): (L::Slot, FaceIx),
    costs: Castings,
) -> Choices<L> {
    if costs.is_free() || costs.added_way().is_some() || has_own_way(s, t, player, slot, at, costs)
    {
        return Choices::NONE;
    }
    let face = s.copiable(slot).turned(t, at).face(t);
    let x = super::least_x(s, t, player, face, costs);
    let relied = relied_on(s, t, player, slot, face, x);
    if relied.is_some_and(|(id, _)| !terms(t, id).changed.is_empty()) || s.turn().active() != player
    {
        return Choices::NONE;
    }
    let mut kept = Vec::new();
    for &permitter in s.battlefield() {
        if let Some((index, ability)) = accepting(s, t, player, permitter, (slot, face, x)) {
            let words = s.ability_words(t, permitter, index);
            let counted =
                (ability.graveyard_cast()).map_or(0, |spells| own_counters(s, permitter, spells));
            keep::<L>(&mut kept, (permitter, ability, words, counted));
        }
    }
    let mut permanents: Vec<L::Slot> = kept.into_iter().map(|(slot, ..)| slot).collect();
    if !among_all::is_foreign(s, t, player, slot) {
        permanents.extend(each_type::spell_permitter(s, t, player, face));
    }
    let by = rule_for(s, t, player, (slot, at), costs);
    let plain = by.is_some_and(|id| {
        let terms = terms(t, id);
        !terms.once && !terms.exiled_instead && terms.enters_with.is_none()
    });
    Choices::among(s, t, permanents, by.is_some(), plain)
}

/// What the land card in `slot` may be played with its face `at` under.
fn for_land<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, at): (L::Slot, FaceIx),
) -> Choices<L> {
    // A permission for this one card, its own or an effect's, is used before any for other cards.
    if own_permission(s, t, player, slot, at).is_some()
        || permitted_lands(s, t, player).contains(slot)
    {
        return Choices::NONE;
    }
    let mut kept = Vec::new();
    for permitter in shared::permitters_of_land(s, t, player, slot) {
        let permission = s.abilities(t, permitter).find(|(_, ability)| {
            ability.plays_among_graveyards().is_some()
                || ability.grants_each_type_from_graveyard()
                || ability.plays_one_among_graveyard().is_some()
                || ability.graveyard_play().is_some()
        });
        if let Some((index, ability)) = permission {
            let words = s.ability_words(t, permitter, index);
            keep::<L>(&mut kept, (permitter, ability, words, 0));
        }
    }
    let permanents = kept.into_iter().map(|(slot, ..)| slot).collect();
    let by_rule = rule_lands(s, t, player, Some(at)).contains(slot);
    Choices::among(s, t, permanents, by_rule, true)
}

fn choices<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, at, costs): Played<L>,
) -> Choices<L> {
    if s.object(slot).zone() == Zone::Library {
        return costs.map_or(Choices::NONE, |costs| Choices {
            permanents: library_permitters(s, t, player, (slot, at), costs),
            by_rule: false,
        });
    }
    costs.map_or_else(
        || for_land(s, t, player, (slot, at)),
        |costs| for_spell(s, t, player, (slot, at), costs),
    )
}

/// Asks `player`, who has priority and takes the action `option`, which permission they play the card
/// under, if it is in a graveyard or a library and the open permissions differ. Says whether it asked.
/// Out of line: only a game with such a permission comes here.
#[cold]
#[inline(never)]
pub(crate) fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    option: Opt<L>,
) -> bool {
    let (slot, face, costs) = if let Opt::Cast { slot, how } = option {
        let (face, costs) = how.parts();
        (slot, Some(face), Some(costs))
    } else if let Opt::PlayLandFace { slot, face } = option {
        (slot, Some(face), None)
    } else if let Opt::PlayLand(slot) = option {
        (slot, None, None)
    } else {
        return false;
    };
    let zone = s.object(slot).zone();
    let permits = zone == Zone::Graveyard && t.can(Capability::CastsFromGraveyard)
        || zone == Zone::Library && t.can(Capability::LibraryTop);
    if !permits {
        return false;
    }
    let Some(face) = face.or_else(|| land_face(s, t, slot)) else {
        return false;
    };
    if !choices(s, t, player, (slot, face, costs)).differ() {
        return false;
    }
    s.ask(Pending::PlayingUnder {
        player,
        slot,
        face,
        costs,
    });
    true
}

/// The question [`ask`] opened: one of the permanents, or [`Opt::Done`] for the rule change.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    card: Played<L>,
) -> Result<Decision<L>, Full> {
    let Choices {
        permanents,
        by_rule,
    } = choices(s, t, player, card);
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    for slot in permanents {
        options.push(Opt::Object(slot))?;
    }
    if by_rule {
        options.push(Opt::Done)?;
    }
    let prompt = Prompt::new(Purpose::PlayPermission).most(1);
    let about = Bitboard::single(card.0);
    Ok(Decision::options(player, DecisionKind::ChooseObject, options, prompt).about(about))
}

/// Plays the card under the permission of `chosen`, or under the rule change for `None`.
#[cold]
#[inline(never)]
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    (slot, face, costs): Played<L>,
    chosen: Option<L::Slot>,
) -> Result<(), Full> {
    let Some(costs) = costs else {
        if let Some(permitter) = chosen {
            s.choose_land_permission(permitter)?;
        }
        return play_land(s, t, sink, player, slot, Some(face));
    };
    let under = if let Some(permitter) = chosen {
        let each_type = s.object(slot).zone() == Zone::Graveyard
            && (s.abilities(t, permitter)).any(|(_, a)| a.grants_each_type_from_graveyard());
        Some(if each_type {
            Under::EachType
        } else {
            Under::Permanent(permitter)
        })
    } else {
        rule_for(s, t, player, (slot, face), costs).map(Under::Rule)
    };
    let option = Opt::cast(slot, face, costs);
    begin_cast(s, t, sink, player, option, None, under)
}
