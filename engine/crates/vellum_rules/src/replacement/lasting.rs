//! Replacements of a zone change, of counters being put, of token creation or of life lost to
//! damage that a resolved spell or ability started, for as long as it said: "if a card would be put
//! into your graveyard from anywhere this turn, exile it instead."
//!
//! Implements: none. Starts them, and finds those that its parent module applies to a move.
//! [`super::counters`] applies those of counters, and [`super::tokens`] those of tokens. Another kind
//! is about the next objects to enter, and the event that has them ends it ([`enters_with`],
//! [`super::entering::named_copies`]).

use vellum_card::{Ability, Amount, Duration, Replaced, Replacement, Rewrite, Words};
use vellum_kernel::query::Copiable;

use super::damage::ability_of;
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
    let entry = &run.resolution().entry;
    let (controller, card) = (entry.controller(), entry.card());
    let (face, ability) = (entry.face(), entry.ability());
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
    } else {
        None
    };
    let (game, resolution) = run.resolving();
    let effect = LastingReplacement {
        face,
        ability,
        part,
        colors: resolution.words(game).color_changes(),
    };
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

/// Where a lasting replacement in force puts the object in `slot`, which would be put into `to`,
/// if one applies. Every one the definition check accepts exiles instead of a graveyard, so
/// where several apply they are one result and nothing is asked. With none in force, one AND.
#[inline]
pub(super) fn destination<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    to: Zone,
) -> Option<Zone> {
    if s.has_lasting_replacements() {
        found(s, t, slot, to)
    } else {
        None
    }
}

/// [`destination`] in a game where such a replacement is in force.
#[cold]
#[inline(never)]
fn found<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, to: Zone) -> Option<Zone> {
    s.lasting_replacements().find_map(|at| {
        let replacement = replacement_of(t, &at)?;
        let (Replaced::PutInto(objects, zone), Rewrite::ToZone(instead)) =
            (replacement.replaces, replacement.rewrite)
        else {
            return None;
        };
        let words = Words::of_color_changes(at.effect.colors);
        (zone == to && objects.matches(s, t, slot, at.player, &words)).then_some(instead)
    })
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
        let words = Words::of_color_changes(at.effect.colors);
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
