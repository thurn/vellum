//! Replacement effects ([CR 614.1]): "Such effects watch for a particular event that would
//! happen and completely or partially replace that event with a different event."
//!
//! Each replaceable happening is decided here before the state changes: where an object that
//! is about to move goes and how a permanent enters ([`moving`]), and what happens instead of a
//! card drawn ([`draw`]). The caller then performs what is decided, so the
//! event that was replaced never happens and nothing triggers on it ([CR 614.6]): "If an event
//! is replaced, it never happens. A modified event occurs instead, which may in turn trigger
//! abilities." A creature exiled instead of being put into a graveyard did not die.
//!
//! The replacements come from three places: an entry of the Effects store on the object
//! ([`MoveReplacement`]), a static ability of a permanent ([`vellum_card::Replaced`]), and the
//! entering
//! object's own abilities. The card table holds only replacements this module has code for
//! ([`vellum_kernel::replacement::check`]).
//!
//! Implements: CR 614.1, CR 614.5, CR 614.6, CR 616.1
//!
//! [CR 614.1]: https://yawgatog.com/resources/magic-rules/#R6141
//! [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146

use crate::card::{Ability, ObjectAbility, Replacement};
use crate::decision::{Choice, Decision};
use crate::fixed::{Fixed, Full};
use crate::interpret;
use crate::layout::Layout;
use crate::profile::Stops;
use crate::replacement::event::{Entry, ReplacementKind, Sink};
use crate::state::{CounterKind, MoveReplacement, State, Zone};
use crate::table::{Capabilities, Capability, GameTable};
use crate::zone::Place;
use crate::zones::attractions;
use vellum_card::OneAtATime;
use vellum_kernel::listener::{
    replaces_another_event, replaces_for_itself, replaces_own_damage, replaces_own_death,
    replaces_own_leaving,
};
use vellum_kernel::reference::Spell;

pub(crate) mod acting;
pub(crate) mod amounts;
mod asks;
pub(crate) mod chance;
mod copied;
mod counters;
pub(crate) mod damage;
mod destinations;
mod destroyed;
use destinations::{choose_destination, static_destinations, whether_on_top};
pub(crate) use destinations::{
    graveyard_replacer, redirects_resolved_spell, replaces_graveyard_from_stack,
};
mod destruction;
mod exiled_by;
mod finality;
pub(crate) mod lasting;
mod tokens;
pub(crate) use amounts::{
    LifeGain, cards_milled, gains_in_any_order, life_gained, life_lost, life_to_gain,
    surveil_count, times_proliferating,
};
pub(crate) use asks::{
    face_enters_choosing_or_aura, may_ask, resolution_may_ask, step_may_ask, turn_start_may_ask,
};
pub(crate) use chance::{Flips, flips};
pub(crate) use copied::extra_spell_copies;
pub(crate) use counters::{
    Counters, Entering, counters, entering_counters, may_modify_entering_counters,
    may_replace_counters, player_counters,
};
pub(crate) use damage::{
    Damage, Preventable, Prevented, damage, heals_prior, puts_counters, redirects,
};
mod umbra_armor;
pub(crate) use destruction::destruction;
pub(crate) use tokens::{
    AddedTokens, Tokens, copies_instead, creator, only_multiplied, tokens, tokens_of_kinds,
};
pub(crate) use umbra_armor::{
    destroyed_for_damage, named, saves_from_damage, saves_from_effect, unresolved_destruction,
};

mod discarded;
pub(crate) use discarded::in_game as replaces_discards;
mod draw_plan;
pub(crate) use draw_plan::{DrawShare, draw_plan};
mod draws;
mod enchant;
mod entering;
mod entry_choice;
pub mod event;
mod own_move;
mod paid_entry;
pub(crate) mod protection;
mod regeneration_shields;
mod returned_later;
pub(crate) mod run_asks;
mod searched;
pub(crate) mod steps;
pub(crate) use searched::library_searched;
pub mod turns;
mod whose_exile;

pub(crate) use damage::{ability_of, may_take_damage, shown_of};
pub use draws::dredges;
pub(crate) use draws::{
    CycledDraw, DrawReplacement, DrawnInstead, ability_card, draw, dredge, next_instruction,
    takes_from_bottom, would_draw_count,
};
pub(crate) use enchant::{
    Attaches, Enchants, could_enchant, could_have_enchanted, enchants, has_nothing_to_enchant,
    may_enter_as_copy, may_enter_attached, may_enter_attached_to, may_enter_enchanting,
    printed_attaches,
};
pub(crate) use entering::copied_counters::enters_with_noted;
pub use entering::life_to_enter;
pub(crate) use entering::others::settle_entering_counters;
pub(crate) use entering::{
    choose_player, choose_value, chosen_to_enter, controls_at_least, copy_question,
    entering_player, entering_values, enters_as_named_copy, few_other_lands, shown_with_face,
    tokens_choose_whom, tokens_enter_as_named_copy, told_to_enter_untapped, values_copied,
};
use entering::{entering, entering_as, entering_destinations, selected_copy};
pub(crate) use entering::{enters_with_additional, may_replace_token_entry};
pub(crate) use entry_choice::{
    adding_counter, counter_question, for_each, holds_to_reveal, reveal_question, tribute,
    with_chosen_counters,
};
pub use paid_entry::entering_cost;
pub(crate) use paid_entry::{
    cost_to_enter, declined, enough as enough_to_enter, pay as pay_to_enter, payable_with,
    paying_to_enter, pick as pick_to_enter, sacrificing_first, tapped_for_counters_question,
    whether as whether_to_enter,
};
pub use protection::protected;

/// A move proposed for one object of a batch, before the state changes: the proposal the
/// replacement effects of a move rewrite ([`moving`]). Where in a library it goes and why it
/// moves are the same for the whole batch, and are kept by the batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Move<L: Layout> {
    pub slot: L::Slot,
    pub from: Zone,
    pub to: Zone,
    /// How it enters, if it is put onto the battlefield.
    pub entry: Entry<L>,
    /// It moves as its spell resolves: a permanent spell becoming a permanent
    /// (see [CR 608.3a]): "If the object that's resolving has no targets, it becomes a permanent
    /// and enters the battlefield". Only that resolution moves objects for
    /// [`crate::replacement::event::Reason::Resolve`], so a card put onto the battlefield by an effect
    /// "wasn't cast", whichever zone it left. It is not in [`Entry`], which a batch of moves
    /// holds 128 of.
    ///
    /// [CR 608.3a]: https://yawgatog.com/resources/magic-rules/#R6083a
    pub cast: bool,
    /// A replacement effect put it into its owner's library to be revealed and shuffled
    /// there ([`vellum_card::Rewrite::RevealAndShuffleIntoLibrary`]), which the batch does once it
    /// has
    /// moved.
    pub shuffle: bool,
    /// The end of its owner's library that a replacement effect put it on: the bottom
    /// ([`MoveReplacement::BottomInsteadOfGraveyard`], [`vellum_card::Rewrite::ToLibraryBottom`])
    /// or the top ([`vellum_card::Rewrite::MayToLibraryTop`]).
    pub end: Option<Place>,
}

impl<L: Layout> Move<L> {
    /// Sends the object to `instead` rather than where it would have gone.
    fn go(&mut self, instead: Destination<L::Slot>) {
        self.to = instead.zone;
        self.entry.counters = instead.counter.map(|(kind, n)| (kind, n.into()));
        self.shuffle = instead.shuffle;
        self.end = instead.end;
    }
}

/// Applies the replacement effects of a move to `proposal`. If any effect could redirect
/// the move, [`moving_with_replacements`] checks it against the chosen copy before deciding
/// where the object goes. A permanent that still enters gets its own remaining entry
/// replacements ([`entering`]). The answers are read through `sink` so a paused move can
/// reach the same choices on replay. `batch` is the objects that move together.
#[inline]
pub(crate) fn moving<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &mut Move<L>,
    batch: &[L::Slot],
) -> Result<(), Full> {
    let statics = s
        .replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Move));
    if statics
        || s.move_replacements(s.object_ref(proposal.slot))
            .next()
            .is_some()
        || crate::zones::command::replaces(s, proposal.slot, proposal.to)
        || attractions::replaces(s, proposal.slot, proposal.to)
        || own_move::may_replace(s, t, proposal)
        || own_move::may_enter_unpaid(t, proposal.to)
        || finality::exiles(s, t, proposal.slot, proposal.from, proposal.to)
        || lasting::may_redirect(s, t, proposal)
    {
        *proposal = moving_with_replacements(s, t, sink, *proposal, (statics, batch))?;
    } else if proposal.to == Zone::Battlefield {
        let copied = entering_as(s, t, sink, proposal, batch)?;
        proposal.entry = entering(s, t, sink, (proposal.slot, batch), proposal.entry, copied)?;
    }
    Ok(())
}

/// A replacement effect that applies to a move, by where it comes from: what [CR 614.5] counts
/// as having applied. "A replacement effect doesn't invoke itself repeatedly; it gets only one
/// opportunity to affect an event or any modified events that may replace that event."
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source<S> {
    /// An entry of the Effects store on the moving object.
    Effect(MoveReplacement),
    /// A static ability of a permanent, which may be one of a card under it.
    Ability(S, ObjectAbility),
    /// A replacement ability of the moving object itself, off the battlefield: "If this card
    /// would be put into a graveyard from anywhere" ([`own_move`]).
    Own(ObjectAbility),
    /// The rule that lets a commander's owner put it into the command zone instead of a hand
    /// or library (see CR 903.9b), which may apply to the same event more than once.
    Commander,
    /// The rule that puts a card with an Astrotorium back into the command zone instead of any zone
    /// but the battlefield and exile (see CR 718.6), which may apply to the same event more than
    /// once.
    Astrotorium,
    /// The finality counters on the moving permanent ([`finality::exiles`]).
    Finality,
    /// The lasting replacement that a resolved effect started at this timestamp
    /// ([`lasting::destinations`]).
    Lasting(u16),
}

/// The new destination, the counters the move itself puts on the object, the end of a library that
/// the effect names, whether the object is revealed and its new zone, its owner's library, shuffled
/// ([`vellum_card::Rewrite::RevealAndShuffleIntoLibrary`]), and the permanent whose ability does something
/// more once it is exiled ([`vellum_card::Rewrite::ExileLinked`]), or only links the card to its permanent,
/// or the lasting effect that returns it later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Destination<S> {
    zone: Zone,
    counter: Option<(CounterKind, u8)>,
    shuffle: bool,
    end: Option<Place>,
    then: Option<Then<S>>,
}

/// What follows once an object is put somewhere else instead ([`Destination::then`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Then<S> {
    /// This ability of the permanent in the slot does something more, or links the card.
    Ability(S, ObjectAbility),
    /// The lasting effect that began at this timestamp returns it at the next end step
    /// ([`vellum_card::Rewrite::ExileUntilNextEndStep`]).
    Return(u16),
    /// Nobody can play the card in its owner's hand until that player's next turn
    /// ([`vellum_card::Rewrite::ToHandRevealedUnplayable`]).
    BarFromPlay,
}

impl<S> From<Zone> for Destination<S> {
    fn from(zone: Zone) -> Self {
        Self {
            zone,
            counter: None,
            shuffle: false,
            end: None,
            then: None,
        }
    }
}

impl<S> Destination<S> {
    /// "Reveal it and shuffle it into its owner's library instead", or "their owners shuffle them
    /// into their libraries instead" of an object that every player sees.
    const SHUFFLED_INTO_LIBRARY: Self = Destination {
        zone: Zone::Library,
        counter: None,
        shuffle: true,
        end: None,
        then: None,
    };

    /// "Put it on the bottom of its owner's library instead."
    const BOTTOM_OF_LIBRARY: Self = Destination {
        zone: Zone::Library,
        counter: None,
        shuffle: false,
        end: Some(Place::Bottom),
        then: None,
    };

    /// "You may put it on top of its owner's library instead": the one destination that the
    /// controller of the permanent may decline ([`whether_on_top`]).
    const TOP_OF_LIBRARY: Self = Destination {
        end: Some(Place::Top),
        ..Self::BOTTOM_OF_LIBRARY
    };
}

/// The most replacements one move can meet: [`moving_with_replacements`] holds this many.
const MOST: usize = 16;

type Destinations<S> = Fixed<Option<(Source<S>, Destination<S>)>, MOST>;

/// Applies the replacements that can redirect the move while the layer results are current.
///
/// Applying them follows [CR 616.1]: "If two or more replacement and/or prevention effects are
/// attempting to modify the way an event affects an object or player, the affected object's
/// controller (or its owner if it has no controller) or the affected player chooses one to
/// apply". The effects that apply and have not applied are collected, one is applied, and
/// they are collected again ([CR 616.1f]): "Once the chosen effect has been applied, this
/// process is repeated (taking into account only replacement or prevention effects that would
/// now be applicable) until there are no more left to apply."
///
/// Effects with the same destination and counter are one candidate, applied together:
/// which of two Rest in Peace exiles a card makes no difference. A self-replacement effect
/// ([CR 616.1a]), such as "counter it; if it is countered this way, exile it instead", was
/// applied by the instruction that asked for the move, before it got here. An entry copy is
/// chosen before the first collection for a move to the battlefield ([CR 616.1c]): "If any
/// of the replacement and/or prevention effects would cause an object to become a copy of
/// another object as it enters the battlefield, one of them must be chosen." A permanent's
/// own ability may have it enter under an opponent (CR 616.1b), who is chosen after the copy,
/// because what it copies decides whether it has that ability. A lasting effect that has it enter
/// under another player comes before the copy ([`entering_as`]). No replacement turns a face
/// (CR 616.1d). Apply the remaining candidates
/// under [CR 616.1e]: "Any of the applicable replacement and/or prevention effects may be chosen."
/// Where two candidates differ, the affected player chooses which applies first.
///
/// [`Full`] past [`MOST`] replacements.
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
/// [CR 616.1a]: https://yawgatog.com/resources/magic-rules/#R6161a
/// [CR 616.1c]: https://yawgatog.com/resources/magic-rules/#R6161c
/// [CR 616.1e]: https://yawgatog.com/resources/magic-rules/#R6161e
#[inline(never)]
fn moving_with_replacements<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut proposal: Move<L>,
    (statics, batch): (bool, &[L::Slot]),
) -> Result<Move<L>, Full> {
    let slot = proposal.slot;
    let object = s.object_ref(slot);
    // A replacement the permanent gained can itself be removed (see CR 613.1f):
    // "Layer 6: Ability-adding effects, keyword counters, ability-removing effects,
    // and effects that say an object can't have an ability are applied."
    let lost_grant = proposal.from == Zone::Battlefield
        && match s.dying_grant(object) {
            Some(since) => crate::continuous::layers::lost_grant(s, t, sink, slot, since)?,
            None => false,
        };
    let own = own_move::may_replace(s, t, &proposal);
    let mut applied: Fixed<Option<Source<L::Slot>>, MOST> = Fixed::new();
    let mut checked_copy = false;
    let mut copied = None;
    // The hand or library for which the owner declined to put a commander into the command
    // zone instead (see CR 903.9b), or that a merged commander's cards were parted for, so
    // that it is not offered again for the same destination.
    let mut declined = None;
    loop {
        let to = proposal.to;
        if to == Zone::Battlefield && !checked_copy {
            copied = entering_as(s, t, sink, &mut proposal, batch)?;
            checked_copy = true;
        }
        let mut found: Destinations<L::Slot> = Fixed::new();
        let mut add = |source, instead| {
            if applied.as_slice().contains(&Some(source)) {
                Ok(())
            } else {
                found.push(Some((source, instead)))
            }
        };
        for r in s.move_replacements(object) {
            if lost_grant && r == MoveReplacement::ExileInsteadOfGraveyard {
                continue;
            }
            if let Some(instead) = effect_destination(r, to) {
                add(Source::Effect(r), instead)?;
            }
        }
        if own {
            for (ability, instead) in own_move::destinations(s, t, slot, to) {
                add(Source::Own(ability), instead)?;
            }
        }
        if statics {
            for (permanent, ability, instead) in static_destinations(s, t, slot, proposal.from, to)
            {
                add(Source::Ability(permanent, ability), instead)?;
            }
            if to == Zone::Battlefield {
                // A meld card moves as its combined back face, as it enters ([`entering`]).
                let values = (copied.as_ref().map(entering::Taken::values))
                    .or_else(|| selected_copy(sink, slot));
                entering_destinations(s, t, &proposal, values, |source, zone| {
                    add(source, zone.into())
                })?;
            }
        }
        if own_move::may_enter_unpaid(t, to) {
            let values = (copied.as_ref().map(entering::Taken::values))
                .or_else(|| selected_copy(sink, slot));
            if let Some((ability, instead)) = own_move::unpaid_destination(s, t, &proposal, values)?
            {
                add(Source::Own(ability), instead.into())?;
            }
        }
        if finality::exiles(s, t, slot, proposal.from, to) {
            add(Source::Finality, Zone::Exile.into())?;
        }
        let mut lasts = |since, to| add(Source::Lasting(since), to);
        lasting::destinations(
            s,
            t,
            sink,
            &proposal,
            copied.as_ref().map(entering::Taken::values),
            &mut lasts,
        )?;
        let commander = declined != Some(to) && crate::zones::command::replaces(s, slot, to);
        if commander {
            found.push(Some((Source::Commander, Zone::Command.into())))?;
        }
        if attractions::replaces(s, slot, to) {
            found.push(Some((Source::Astrotorium, Zone::Command.into())))?;
        }
        // What was chosen for this token of a stack before it moved ([`part_for_top`]).
        let Some(instead) = destinations::first_as_told(sink, slot, &mut found)? else {
            break;
        };
        let choice = found.iter().flatten().any(|&(_, dest)| dest != instead);
        let instead = if choice {
            choose_destination(s, t, sink, slot, &found)?
        } else {
            instead
        };
        // See CR 903.9b: "This replacement effect may apply more than once to the same event.
        // This is an exception to rule 614.5." Optional, it asks its owner unless they just
        // chose it among others. A merged commander whose own card is no commander keeps its
        // destination, which is not offered again.
        if commander && instead.zone == Zone::Command {
            if choice || crate::zones::command::whether(s, sink, slot, to)? {
                proposal.to = crate::zones::command::part(s, sink, slot, to)?;
                proposal.entry.counters = None;
                proposal.shuffle = false;
                proposal.end = None;
                declined = (proposal.to == to).then_some(to);
            } else {
                declined = Some(to);
            }
            continue;
        }
        for &(source, zone) in found.iter().flatten() {
            // See CR 718.6: "This replacement effect may apply more than once to the same event.
            // This is an exception to rule 614.5."
            if zone == instead && source != Source::Astrotorium {
                applied.push(Some(source))?;
            }
        }
        // Declined, it has had its one opportunity (see CR 614.5), unless its controller just
        // chose it over another effect.
        if !choice && instead == Destination::TOP_OF_LIBRARY && !whether_on_top(s, sink, slot)? {
            continue;
        }
        proposal.go(instead);
        match instead.then {
            None => {}
            Some(Then::Ability(permanent, ability)) => {
                exiled_by::note(s, t, sink, slot, permanent, ability);
            }
            Some(Then::Return(since)) => returned_later::note(s, t, sink, slot, since),
            Some(Then::BarFromPlay) => returned_later::note_barred(s, t, sink, slot),
        }
        if instead.zone == Zone::Exile
            && proposal.from == Zone::Battlefield
            && t.listens_anywhere().hears(event::EventKind::PutIntoExile)
        {
            whose_exile::note(s, sink, slot, &found, instead);
        }
    }
    if proposal.to == Zone::Battlefield {
        proposal.entry = entering(s, t, sink, (proposal.slot, batch), proposal.entry, copied)?;
    }
    Ok(proposal)
}

/// Where an entry of the Effects store puts an object that would be put into `to`, if it
/// applies: "exile it instead" of a graveyard, "put it on the bottom of its owner's library
/// instead" of one, or a flashback cost's, which exiles the spell wherever else it would go (see [CR 702.34a]): "If the flashback cost was paid, exile this card
/// instead of putting it anywhere else any time it would leave the stack."
///
/// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
fn effect_destination<S>(r: MoveReplacement, to: Zone) -> Option<Destination<S>> {
    let applies = match r {
        MoveReplacement::ExileInsteadOfGraveyard => to == Zone::Graveyard,
        MoveReplacement::BottomInsteadOfGraveyard => {
            return (to == Zone::Graveyard).then_some(Destination::BOTTOM_OF_LIBRARY);
        }
        MoveReplacement::Flashback | MoveReplacement::ExileInsteadOfLeaving => to != Zone::Exile,
        // These apply only as the spell resolves.
        MoveReplacement::Rebound
        | MoveReplacement::PlotAsResolves
        | MoveReplacement::ExileAndReturnAtEndStep
        | MoveReplacement::HandAsResolves
        | MoveReplacement::ExileWithCounterAsResolves(_)
        | MoveReplacement::SuspendAsResolves(_)
        | MoveReplacement::EntersTapped => false,
    };
    applies.then_some(Zone::Exile.into())
}

/// The replacement abilities the permanent in `p` has now ([`State::abilities`]) that `pick`
/// accepts, each with what `pick` read of its replacement, its place among the permanent's
/// abilities and the ability, in the order of the permanent's abilities. `pick` is asked first
/// and the ability's condition only of one it accepts ([`interpret::static_condition_holds`]),
/// so the cheap tests go in `pick`.
///
/// Those of the face that is up come first, then those of the cards under a merged permanent
/// (see [CR 702.140e]): "A mutated permanent has all abilities of each card and token that
/// represents it." Then come those another object grants it that replace damage by or to the
/// permanent or its own death ([`replaces_for_itself`]), or its controller's draws or how others enter
/// ([`replaces_another_event`]). The choice of a counter that an
/// entering permanent is granted is read as it enters ([`entry_choice`]), and the card table
/// refuses every other granted replacement effect (`TableError::Granted`).
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
pub(crate) fn statics<'a, L: Layout, T>(
    s: &'a State<L>,
    t: &'a GameTable,
    p: L::Slot,
    mut pick: impl FnMut(&'static Ability, &'static Replacement) -> Option<T> + 'a,
) -> impl Iterator<Item = (ObjectAbility, &'static Ability, T)> + 'a {
    statics_unread(s, t, p).filter_map(move |(ability, a, r)| {
        let picked = pick(a, r)?;
        interpret::static_condition_holds(s, t, p, ability, a).then_some((ability, a, picked))
    })
}

/// The replacement abilities [`statics`] reads, before their conditions are asked.
fn statics_unread<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    p: L::Slot,
) -> impl Iterator<Item = (ObjectAbility, &'static Ability, &'static Replacement)> + 'a {
    OneAtATime(s.abilities(t, p).filter_map(|(ability, a)| {
        if matches!(ability, ObjectAbility::Granted(_))
            && !replaces_for_itself(a)
            && replaces_another_event(a).is_none()
        {
            return None;
        }
        Some((ability, a, a.replacement()?))
    }))
}

/// Whether the permanent in `p` may have a replacement ability of `kind`: one of the face that
/// is up, of a card under a merged permanent, or one it is granted ([`statics`]). The faces under
/// it are read only in a game with a card that merges, and what it is granted only in a game
/// with a card that grants a replacement of damage, of a death, of leaving the battlefield, of draws or
/// of how others enter.
#[inline]
pub(crate) fn may_replace<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: L::Slot,
    kind: ReplacementKind,
) -> bool {
    const NOT_ON_ITS_FACE: Capabilities = Capabilities::any_of([
        Capability::Merges,
        Capability::GrantsDamageReplacement,
        Capability::MayDieOntoLibrary,
        Capability::GrantsLeavingExiled,
        Capability::GrantsOtherReplacement,
    ]);
    s.definition(p).may_replace(t).replaces(kind)
        || (t.can_any(NOT_ON_ITS_FACE) && merged_or_granted_may_replace(s, t, p, kind))
}

/// [`may_replace`] for the cards under a merged permanent and for the abilities a permanent is
/// granted. Out of line: only a game with a card that merges or that grants such a
/// replacement comes here.
#[cold]
#[inline(never)]
fn merged_or_granted_may_replace<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: L::Slot,
    kind: ReplacementKind,
) -> bool {
    (kind == ReplacementKind::Damage
        && t.can(Capability::GrantsDamageReplacement)
        && (s.granted_abilities(t, p)).any(|(_, a)| replaces_own_damage(a)))
        || (matches!(kind, ReplacementKind::Move | ReplacementKind::MoveChoice)
            && t.can(Capability::MayDieOntoLibrary)
            && (s.granted_abilities(t, p)).any(|(_, a)| replaces_own_death(a)))
        || (kind == ReplacementKind::Move
            && t.can(Capability::GrantsLeavingExiled)
            && (s.granted_abilities(t, p)).any(|(_, a)| replaces_own_leaving(a)))
        || (t.can(Capability::GrantsOtherReplacement)
            && (s.granted_abilities(t, p)).any(|(_, a)| replaces_another_event(a) == Some(kind)))
        || (t.can(Capability::Merges)
            && s.merged_faces_now(t, p).any(|(card, face)| {
                crate::definition::Definition::<L>::of_face(card, face)
                    .may_replace(t)
                    .replaces(kind)
            }))
}

/// The replacement abilities of `kind` that the permanents on the battlefield have now and
/// `pick` accepts ([`statics`]), in the order of the battlefield, each with its permanent,
/// its place among that permanent's abilities, the ability and what `pick` read of it. `pick`
/// is given the permanent's slot, and is asked only of a permanent that may have such an
/// ability ([`may_replace`]).
pub(crate) fn replacements<'a, L: Layout, T: 'a>(
    s: &'a State<L>,
    t: &'a GameTable,
    kind: ReplacementKind,
    pick: impl Fn(L::Slot, &'static Ability, &'static Replacement) -> Option<T> + Copy + 'a,
) -> impl Iterator<Item = (L::Slot, ObjectAbility, &'static Ability, T)> + 'a {
    let printed = s
        .battlefield()
        .iter()
        .filter(move |&&p| may_replace(s, t, p, kind))
        .flat_map(move |&p| statics_unread(s, t, p).map(move |(ability, a, r)| (p, ability, a, r)));
    OneAtATime(printed).filter_map(move |(p, ability, a, r)| {
        let picked = pick(p, a, r)?;
        interpret::static_condition_holds(s, t, p, ability, a).then_some((p, ability, a, picked))
    })
}

/// Whether `spell`, about to move to `to`, is exiled instead by an entry of the Effects store
/// on it ([`effect_destination`]), for an instruction that takes a spell off the stack and
/// must know where its card goes before it moves.
pub(crate) fn exiled_instead<L: Layout>(s: &State<L>, spell: Spell<L>, to: Zone) -> bool {
    s.move_replacements(spell.into())
        .filter_map(|r| effect_destination::<L::Slot>(r, to))
        .any(|instead| instead.zone == Zone::Exile)
}

/// Whether a permanent now has a static ability that replaces damage.
#[inline]
pub(crate) fn may_replace_damage<L: Layout>(s: &State<L>) -> bool {
    s.replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Damage))
}

/// Whether damage dealt at one time may meet a static ability that replaces damage: a permanent
/// now has one, or the damage may change which permanents do. A creature may be granted one only
/// while a player's life total is high enough, and the damage dealt first may change that total
/// before the rest is dealt.
#[inline]
pub(crate) fn may_replace_damage_at_once<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    may_replace_damage(s) || t.can(Capability::GatherDamage)
}

/// The answer to a choice `d` asked below code that has no resolution to ask through: a
/// replacement effect's choice (CR 616.1), or a value a permanent chooses as it enters. One
/// answer is taken silently, except under [`Stops::Forced`]. Otherwise the run's record
/// answers it, or the run stops at it ([`crate::asking`]), returning [`Full`] for whoever
/// opened the run to tell apart. A run that cannot stop, which a choice no state could
/// foresee meets, takes the first candidate: declining, for an optional replacement. What a
/// card chooses as it returns from an exile that lasted until a permanent left never comes to
/// that: the card waits until its return has a run that can stop ([`event::return_waiting`]).
pub(crate) fn answer<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    d: &Decision<L>,
) -> Result<Choice, Full> {
    debug_assert!(!d.is_empty(), "a choice with no candidate");
    if d.len() == 1 && s.profile().stops != Stops::Forced {
        return Ok(Choice(0));
    }
    let asking = &mut sink.asking;
    if let Some(i) = asking.recorded_index() {
        return Ok(Choice(i.into()));
    }
    if asking.is_open() {
        return Err(asking.stop(d.clone().after_look(sink.looked)));
    }
    Ok(Choice(0))
}
