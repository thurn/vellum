//! Replacements of a zone change, of counters being put, of token creation or of life lost to
//! damage that a resolved spell or ability started, for as long as it said: "if a card would be put
//! into your graveyard from anywhere this turn, exile it instead", or "until end of turn, if a
//! nontoken creature would enter and it wasn't cast, exile it instead."
//!
//! Implements: none. Starts them, and finds those that its parent module applies to a move.
//! [`super::counters`] applies those of counters, and [`super::tokens`] those of tokens. Another kind
//! is about the next objects to enter, and the event that has them ends it ([`enters_with`],
//! [`super::entering::named_copies`]). [`next_resolve`] is about the next spell a player casts.

pub(crate) mod next_resolve;

use vellum_card::{
    Ability, Amount, Duration, Filter, Objects, Replaced, Replacement, Rewrite, SpecIx,
};
use vellum_kernel::query::Copiable;

use super::damage::ability_of;
use super::entering::{entering_player, selected_copy};
use super::{Destination, Move, Then, returned_later};
use crate::bitboard::Bitboard;
use crate::continuous::{self, layers};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::{Entry, Sink};
use crate::state::{Continuous, LastingReplacement, LastingReplacementAt, ObjectRef, State, Zone};
use crate::table::GameTable;

/// [`Effect::ReplaceUntil`](vellum_card::Effect::ReplaceUntil): starts the replacement for the
/// player who controls the spell or ability, who stays "you" in it whatever then becomes of its
/// source.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    replacement: &'static Replacement,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let controller = run.resolution().entry.controller();
    let (card, face, ability) = run.resolution().text();
    let duration = continuous::lasting(duration, controller);
    let part = ability_of(run.game().table, card, face, ability)
        .and_then(|ability| ability.lasting_replacement_part(replacement))
        .expect("the instruction is in the ability it came from");
    // "They enter as copies of the chosen creature".
    let about = if let Rewrite::EnterAsCopyOf(of) = replacement.rewrite {
        let mut named = run.permanents(of);
        let Some(original) = run.state().next_permanent(&mut named) else {
            return Ok(Outcome::NOTHING);
        };
        Some((ObjectRef::from(original), run.state().x_of(original.slot())))
    } else if let Replaced::PutInto(objects, _) = replacement.replaces
        && objects.reads_damaged_by_carried()
    {
        // "A creature dealt damage by the targeted creature", also once that one has left.
        let mut targets = run.permanents(Objects::Target(SpecIx::new(0)));
        let Some(dealer) = run.state().next_permanent(&mut targets) else {
            return Ok(Outcome::NOTHING);
        };
        Some((ObjectRef::from(dealer), L::Count::default()))
    } else {
        None
    };
    // "The next time target player would roll one or more dice this turn", of each player named.
    let whom = (replacement.lasting_players()).map(|&players| run.scene().players(players));
    let (game, resolution) = run.resolving();
    let effect = LastingReplacement {
        face,
        ability,
        part,
        words: resolution.kept_words(game)?,
    };
    if let Some(whom) = whom {
        for player in whom.in_seat_order() {
            let effect = Continuous::ReplacingFor(controller, effect, player);
            continuous::start(game, resolution, effect, duration)?;
        }
        return Outcome::of(Bitboard::EMPTY, whom.count());
    }
    let effect = match about {
        Some((about, x)) => Continuous::ReplacingAbout(controller, effect, about, x),
        None => Continuous::Replacing(controller, effect),
    };
    continuous::start(game, resolution, effect, duration)?;
    Outcome::of(Bitboard::EMPTY, 1)
}

/// The replacement that `at` started, as its card's instruction says it.
pub(super) fn replacement_of<L: Layout>(
    t: &GameTable,
    at: &LastingReplacementAt<L>,
) -> Option<&'static Replacement> {
    ability_of(t, at.source, at.effect.face, at.effect.ability)?
        .lasting_replacement_at(at.effect.part)
}

/// The first effect that waits for the next roll of `player` ([`Rewrite::ExtraDieChooseIgnored`]):
/// its source and when it began, which name it, and the player who controlled its ability.
pub(crate) fn next_roll<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Option<(L::Card, u16, Seat)> {
    if !s.has_lasting_replacements() {
        return None;
    }
    (s.lasting_replacements())
        .find(|at| {
            at.whom == Some(player)
                && replacement_of(t, at)
                    .is_some_and(|r| r.rewrite == Rewrite::ExtraDieChooseIgnored)
        })
        .map(|at| (at.source, at.timestamp, at.player))
}

/// Calls `visit` for each lasting replacement in force, with its ability and the player who is
/// "you" in it. These are replacement effects of a resolved spell or ability (see CR 614.1a),
/// which apply though its source has left: "Effects that use the word 'instead' are replacement
/// effects." Out of line: only the reader of the floors on life lost to damage asks.
#[cold]
#[inline(never)]
pub(crate) fn each_lasting<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    visit: &mut dyn FnMut(&'static Ability, &'static Replacement, Seat),
) {
    for at in s.lasting_replacements() {
        let ability = ability_of(t, at.source, at.effect.face, at.effect.ability);
        if let Some(ability) = ability
            && let Some(replacement) = ability.lasting_replacement_at(at.effect.part)
        {
            visit(ability, replacement, at.player);
        }
    }
}

/// Whether a lasting replacement in force is of such a move as `proposal`: [`destination`] asks
/// whether its filter accepts the object. With none in force, one AND.
#[inline]
pub(super) fn may_redirect<L: Layout>(s: &State<L>, t: &GameTable, proposal: &Move<L>) -> bool {
    s.has_lasting_replacements() && redirects(s, t, proposal)
}

/// [`may_redirect`] in a game where a lasting replacement is in force.
#[cold]
#[inline(never)]
fn redirects<L: Layout>(s: &State<L>, t: &GameTable, proposal: &Move<L>) -> bool {
    s.lasting_replacements()
        .any(|at| redirected(s, t, &at, proposal).is_some())
}

/// Whether the object of `proposal` would enter "from exile or after being cast from exile". A copy
/// of a spell was not cast from any zone (see CR 707.10).
fn from_exile<L: Layout>(s: &State<L>, proposal: &Move<L>) -> bool {
    proposal.from == Zone::Exile
        || proposal.from == Zone::Stack && s.cast_from(proposal.slot) == Some(Zone::Exile)
}

/// The objects whose move, made as `proposal` is, `at` replaces, and where each goes
/// instead: "if a card would be put into your graveyard from anywhere this turn, exile it instead",
/// "until end of turn, if a nontoken creature would enter and it wasn't cast, exile it instead",
/// "if a permanent you control would be put into a graveyard from the battlefield this turn, exile
/// it instead", or
/// "if one or more creatures would enter from exile or after being cast from exile, their owners
/// shuffle them into their libraries instead".
fn redirected<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &LastingReplacementAt<L>,
    proposal: &Move<L>,
) -> Option<(&'static Filter, Destination<L::Slot>)> {
    let replacement = replacement_of(t, at)?;
    if let (Replaced::EntersFromExile(objects), Rewrite::ShuffleIntoLibrary) =
        (replacement.replaces, replacement.rewrite)
    {
        let applies = proposal.to == Zone::Battlefield && from_exile(s, proposal);
        return applies.then_some((objects, Destination::SHUFFLED_INTO_LIBRARY));
    }
    if let (Replaced::Dies(objects), Rewrite::ExileUntilNextEndStep(_)) =
        (replacement.replaces, replacement.rewrite)
    {
        let applies = proposal.from == Zone::Battlefield && proposal.to == Zone::Graveyard;
        let exiled = Destination {
            then: Some(Then::Return(at.timestamp)),
            ..Zone::Exile.into()
        };
        return applies.then_some((objects, exiled));
    }
    let Rewrite::ToZone(instead) = replacement.rewrite else {
        return None;
    };
    if let Replaced::Enters { objects, not_cast } = replacement.replaces {
        let applies = proposal.to == Zone::Battlefield && !(not_cast && proposal.cast);
        return applies.then_some((objects, instead.into()));
    }
    let Replaced::PutInto(objects, zone) = replacement.replaces else {
        return None;
    };
    (zone == proposal.to).then_some((objects, instead.into()))
}

/// Offers to `add` where each lasting replacement in force that applies puts the object of
/// `proposal`, with when it began. With none in force, one AND.
///
/// An object that would enter is read as it would exist on the battlefield (see CR 614.12), a copy
/// of `copied` if it chose something to copy, as [`super::entering::entering_destinations`] reads
/// it for a static ability.
#[inline]
pub(super) fn destinations<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    proposal: &Move<L>,
    copied: Option<Copiable<L>>,
    add: Add<'_, L>,
) -> Result<(), Full> {
    if s.has_lasting_replacements() {
        found(s, t, sink, proposal, copied, add)
    } else {
        Ok(())
    }
}

/// The different results that the definition check lets a lasting replacement of a move have: exile
/// and a shuffle into a library.
const RESULTS: usize = 2;

/// What [`destinations`] gives each result to: when the replacement began, and where the object goes.
type Add<'a, L> = &'a mut dyn FnMut(u16, Destination<<L as Layout>::Slot>) -> Result<(), Full>;

/// The card that started the lasting replacement that began at `since`, for a player who chooses
/// among several results of a move, if the card is in a public zone.
#[cold]
#[inline(never)]
pub(super) fn shown<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    since: u16,
) -> Result<Option<L::Slot>, Full> {
    let at = s.lasting_replacements().find(|at| at.timestamp == since);
    at.map_or(Ok(None), |at| {
        super::damage::shown_of(s, t, at.source, Some(at.player))
    })
}

/// [`destinations`] in a game where such a replacement is in force.
#[cold]
#[inline(never)]
fn found<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    proposal: &Move<L>,
    copied: Option<Copiable<L>>,
    add: Add<'_, L>,
) -> Result<(), Full> {
    let slot = proposal.slot;
    // Several with one result do the same, whichever applies, so the first stands for them all.
    let mut offered: [Option<Destination<L::Slot>>; RESULTS] = [None; RESULTS];
    for at in s.lasting_replacements() {
        let Some((objects, instead)) = redirected(s, t, &at, proposal) else {
            continue;
        };
        if offered.contains(&Some(instead)) || returned_later::offered(s, &at, &offered) {
            continue;
        }
        let words = s.words_by(None, at.effect.words);
        let applies = if proposal.to == Zone::Battlefield {
            let as_it_enters = Entry {
                controller: Some(entering_player(s, slot, proposal.entry.controller)),
                ..proposal.entry
            };
            // A meld card enters as the combined back face that the meld instruction gave it.
            let copied = copied.or_else(|| selected_copy(sink, slot));
            layers::entered(s, t, slot, as_it_enters, copied, |as_it_would_exist| {
                objects.matches(as_it_would_exist, t, slot, at.player, &words)
            })?
        } else if at.about.is_some() {
            crate::stack::trigger::dealt_damage_by(s, t, at.about, slot, objects, at.player)
        } else {
            objects.matches(s, t, slot, at.player, &words)
        };
        if applies {
            add(at.timestamp, instead)?;
            if let Some(free) = offered.iter_mut().find(|each| each.is_none()) {
                *free = Some(instead);
            }
        }
    }
    Ok(())
}

/// Applies lasting effects to the entry tap state and counters of the object in `slot`.
/// Each filter is asked of the object as it would exist on the battlefield under
/// `controller` (see CR 614.12). Counters put on a permanent later are none of their concern.
///
/// "Until your next turn, ... each creature you control enters with an additional +1/+1 counter on
/// it" ([`Replaced::Enters`]) applies to each object that enters while it lasts. "The next time one
/// or more enchantment creatures you control enter this turn, each enters with two additional +1/+1
/// counters on it" ([`Replaced::NextEnter`]) is of one batch. The other objects of the batch get
/// theirs too, so it ends only once all of them are prepared ([`use_up`]).
pub(super) fn enters_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    mut entry: Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
) -> Result<Entry<L>, Full> {
    let as_it_enters = Entry {
        controller: Some(controller),
        ..entry
    };
    for at in s.lasting_replacements() {
        let Some(&Replacement {
            replaces:
                replaces @ (Replaced::NextEnter(objects)
                | Replaced::Enters {
                    objects,
                    not_cast: false,
                }),
            rewrite,
        }) = replacement_of(t, &at)
        else {
            continue;
        };
        // See CR 614.1c: “Effects that read … ‘As [this permanent] enters . . . ,’ …
        // are replacement effects.” A spell's lasting effect can have a permanent enter tapped.
        let counters = if let Rewrite::EntersWithCounters(kind, &Amount::Fixed(n)) = rewrite {
            Some((kind, n))
        } else if rewrite == Rewrite::EntersTapped {
            None
        } else {
            continue;
        };
        let words = s.words_by(None, at.effect.words);
        if layers::entered(s, t, slot, as_it_enters, copied, |as_it_would_exist| {
            objects.matches(as_it_would_exist, t, slot, at.player, &words)
        })? {
            if let Some((kind, n)) = counters {
                entry.enters_with(kind, n.into())?;
            } else {
                entry.tapped = true;
            }
            if matches!(replaces, Replaced::NextEnter(_)) {
                sink.entered_once.push((slot, at.source, at.timestamp));
            }
        }
    }
    Ok(entry)
}

/// Ends each replacement that applied to one of `entering`, the objects the batch puts onto the
/// battlefield ([`enters_with`], [`super::entering::named_copies`]). One that applied only to an object that does not enter after all,
/// such as an Aura with nothing to enchant, waits for the next time.
#[cold]
#[inline(never)]
pub(super) fn use_up<L: Layout>(s: &mut State<L>, sink: &mut Sink<L>, entering: Bitboard<L::Slot>) {
    for (slot, source, timestamp) in std::mem::take(&mut sink.entered_once) {
        if entering.contains(slot) {
            s.use_up_lasting_replacement(source, timestamp);
        }
    }
}
