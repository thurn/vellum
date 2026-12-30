//! State-based actions (architecture §8.4).
//!
//! Implements: CR 104.2a, CR 104.3a, CR 104.4a, CR 704.3, CR 704.8, CR 704.5a, CR 704.5b, CR 704.5c, CR 704.5d, CR 704.5e, CR 704.5f, CR 704.5g, CR 704.5h, CR 704.5i, CR 704.5j, CR 704.5m, CR 704.5q, CR 704.5s, CR 704.6c

mod attachments;
mod by_power;
mod instead_of_losing;
pub(crate) mod losses;
pub(crate) mod moves;
mod one_source;
pub(crate) mod replaced;
mod roles;
pub(crate) mod sectors;
pub(crate) mod world;
mod zero_loyalty;

use vellum_kernel::Attachment;

use crate::PlayerSet;

use crate::actions::attach;
use crate::bitboard::Bitboard;
use crate::card::{Keywords, Subtype, Supertypes, Types};
use crate::continuous::{control_changes, layers, rule_change};
use crate::decision::{Outcome, StallReason};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, PerPlayer, Table};
use crate::replacement;
use crate::replacement::event::{self, Entry, Event, LossCause, Reason, Sink};
use crate::state::{CounterKind, Derived, Object, Pending, State, Zone};
use crate::table::{Capabilities, Capability, GameTable};
use vellum_card::Regeneration;

/// Checks state-based actions and performs them, returning whether any were performed. A
/// player losing ends the game; a legend-rule choice opens [`Pending::LegendRule`], whose
/// answer performs it, and `next` then checks again.
///
/// [CR 704.3](https://yawgatog.com/resources/magic-rules/#R7043): "Whenever a player would get
/// priority (see rule 117, "Timing and Priority"), the game checks for any of the listed
/// conditions for state-based actions, then performs all applicable state-based actions
/// simultaneously as a single event. If any state-based actions are performed as a result of
/// a check, the check is repeated".
///
/// Repeated checks that keep performing actions are bounded by the profile's
/// `state_based_iterations` (architecture §8.4).
///
/// The legend rule asks its controller first, so it follows the other actions of the same
/// check, in the repeated check, rather than with them.
///
/// A creature with lethal damage whose destruction several effects would replace asks its
/// controller first too ([`replaced`]).
#[inline]
pub fn check<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<bool, Full> {
    check_with(s, t, sink, &[])
}

/// [`check`], with `chosen` the effects that replace destructions as their controllers chose
/// them ([`Pending::ReplaceDestruction`]).
fn check_with<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    chosen: &[(L::Slot, Option<L::Slot>)],
) -> Result<bool, Full> {
    if losses::check_losses(s, t, sink)? {
        return Ok(true);
    }
    layers::refresh(s, t, sink)?;
    let before = if t.can(Capability::BeforeStateActions) {
        before_state_actions(s, t, sink)?
    } else {
        Before::default()
    };
    let (mut graveyard, tokens, legendary) = doomed(s, t);
    // One table test skips these scans in games without these state-based actions.
    let extra = if t.can_any(
        const {
            Capabilities::any_of([
                Capability::AttachmentStateChecks,
                Capability::Saga,
                Capability::Deathtouch,
                Capability::WorldRule,
            ])
        },
    ) {
        read_additional_actions(s, t, &mut graveyard)?
    } else {
        Extra::default()
    };
    // A battle at 0 defense or with no one who can protect it (see CR 704.5v to 704.5y).
    let unprotected = if t.can(Capability::Battles) {
        crate::combat::battles::state_actions(s, t, &mut graveyard)?
    } else {
        None
    };
    // When other actions remove objects, the next check reads the new battlefield
    // before asking which legendary permanent to keep (see CR 704.3 and 704.5j).
    let moves = !(graveyard | tokens | extra.sacrifices).is_empty();
    let legends = !moves && any_group(s, t, &legendary);
    // Pairs of counters go only when nothing moves, so that what leaves the battlefield in
    // this check keeps both kinds in its last known information (CR 704.8). The check that
    // follows the moves removes the survivors' pairs.
    let annihilated =
        !moves && t.can(Capability::CounterAnnihilation) && annihilate_counters(s, t, sink)?;
    if !moves && extra.loose.is_empty() && !legends {
        // See CR 704.5x and 704.5y: a battle's controller is asked for its new protector after
        // the other actions, as the legend rule asks. The next check finds the next battle.
        if let Some(battle) = unprotected {
            s.ask(Pending::ChooseProtector { battle });
            return Ok(true);
        }
        // See CR 704.5u: creatures without a sector are assigned to one, after the other actions.
        if t.can(Capability::Sectors) && sectors::ask(s, t, sink)? {
            return Ok(true);
        }
        // See CR 903.9a: a commander put into a graveyard or exile asks its owner, after the
        // other actions, as the legend rule does.
        if s.has_commanders_returning() && crate::zones::command::ask(s) {
            return Ok(true);
        }
        s.reset_state_based_checks();
        // See CR 309.6: a finished dungeon leaves the game once nothing else happens.
        let completed = before.dungeons && crate::game::dungeon::complete_finished(s, t)?;
        return Ok(before.acted || completed || annihilated);
    }
    perform(s, t, sink, graveyard, tokens, extra, legends, chosen, None)
}

/// What [`before_state_actions`] did, and what it leaves for the end of the check.
#[derive(Default)]
struct Before {
    /// Whether it performed an action.
    acted: bool,
    /// Whether the game has dungeons, so one may be finished.
    dungeons: bool,
}

/// Makes it day or night and transforms the permanents whose face does not match it, which is
/// no state-based action but happens at once (see CR 702.145c). Checks ascend and storied before state
/// triggers and state-based actions read the battlefield, and performs the actions that change
/// no object's place: a player's first speed.
#[cold]
#[inline(never)]
fn before_state_actions<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<Before, Full> {
    if t.can(Capability::DayNight) {
        crate::turn::day_night::settle(s, t, sink)?;
    }
    crate::game::designations::check_permanents(s, t, sink)?;
    // An effect "until you lose control of the spell or the permanent it becomes" (see
    // CR 702.62a) ends here, before any player gets priority, once the object's controller has
    // changed, and so does a Ring-bearer's designation (see CR 701.54a). Then an effect "for as
    // long as" its source stays tapped or under one player's control, or what it affects has a
    // counter, stays tapped or is enchanted, ends once it no longer does (see CR 611.2b), read of
    // the controllers those endings left. The layers read again without them.
    if t.can(Capability::BoundDurations) {
        if s.end_lost_control() | s.end_lost_ring_bearers() {
            layers::refresh(s, t, sink)?;
        }
        if s.end_unbound() | s.end_without_counters(t) | s.end_untapped() {
            layers::refresh(s, t, sink)?;
        }
        // Read of the characteristics that those endings left.
        crate::continuous::bound::settle_unmatched(s, t, sink)?;
    }
    // See CR 702.95e: a pair broken since the last check ends, so it does not form again.
    if t.can(Capability::Soulbond) && s.end_broken_pairs() {
        layers::refresh(s, t, sink)?;
    }
    // A change of control by a static ability, or by an effect that ended, shows only in the
    // layer results, which [`check`] and the endings above have refreshed. This check comes
    // whenever a player would get priority (see CR 704.3), so every change is noted before a
    // player can attack with the permanent or activate its abilities. It is not made in
    // `layers::refresh`: code added to the recompute's path changes how the compiler inlines it,
    // which cost the rollout benchmark 1.5% of its instructions.
    if t.can(Capability::StaticControl) || control_changes::listened(t) {
        control_changes::note(s, t)?;
    }
    // See CR 702.158b: the sectors end with the last space sculptor.
    if t.can(Capability::Sectors) {
        sectors::end_lost(s, t);
    }
    // See CR 603.8: "Note that state triggers aren't the same as state-based actions."
    crate::stack::trigger::match_states(s, t)?;
    // See CR 704.5aa: a speed changes no object, so it is set as it is found.
    let started = t.can(Capability::Speed) && crate::game::speed::starts(s, t, sink)?;
    Ok(Before {
        acted: started,
        dungeons: t.can(Capability::Dungeons),
    })
}

/// Removes +1/+1 and -1/-1 counters in pairs ([CR 704.5q]): "If a permanent has both a +1/+1
/// counter and a -1/-1 counter on it, N +1/+1 and N -1/-1 counters are removed from it, where N
/// is the smaller of the number of +1/+1 and -1/-1 counters on it." The pairs change no
/// permanent's power or toughness, so they change nothing about which creatures die. They do
/// change what a dying creature's modular, persist or undying reads ([CR 704.8]): "If a
/// state-based action results in a permanent leaving the battlefield at the same time other
/// state-based actions were performed, that permanent's last known information is derived from
/// the game state before any of those state-based actions were performed." So [`check`] calls
/// this only when its actions move no permanent. Returns whether any were removed. Only a game
/// with a face that places -1/-1 counters looks ([`Capability::CounterAnnihilation`]).
///
/// [CR 704.5q]: https://yawgatog.com/resources/magic-rules/#R7045q
/// [CR 704.8]: https://yawgatog.com/resources/magic-rules/#R7048
#[cold]
#[inline(never)]
fn annihilate_counters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    if !s.any_counter_pair() {
        return Ok(false);
    }
    let mut removed = false;
    let mut permanents = s.permanents_in(s.in_zone(Zone::Battlefield));
    while let Some(permanent) = s.next_permanent(&mut permanents) {
        let slot = permanent.slot();
        let pairs = s
            .counters_of(slot, CounterKind::PlusOne)
            .min(s.counters_of(slot, CounterKind::MinusOne));
        if vellum_kernel::Number::is_zero(pairs) {
            continue;
        }
        for kind in [CounterKind::PlusOne, CounterKind::MinusOne] {
            let Some(object) = s.current(crate::state::ObjectRef::from(permanent)) else {
                break;
            };
            crate::zones::counters::note_removed(s, t, slot, kind, pairs)?;
            let layered = s.layers_read_counters(t, slot, kind);
            let e = s.remove_counters(object, kind, pairs, layered);
            event::settle(s, t, sink, e)?;
        }
        removed = true;
    }
    Ok(removed)
}

/// The illegal attachments to detach and the completed Sagas to sacrifice.
#[derive(Default)]
struct Extra<L: Layout> {
    loose: Bitboard<L::Slot>,
    sacrifices: Bitboard<L::Slot>,
}

/// Performs the actions collected by [`check`] as one event (see CR 704.3).
/// Keep the mutation out of the path that checks for actions before priority.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments, reason = "what one check found")]
fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    graveyard: Bitboard<L::Slot>,
    tokens: Bitboard<L::Slot>,
    Extra { loose, sacrifices }: Extra<L>,
    legends: bool,
    chosen: &[(L::Slot, Option<L::Slot>)],
    exile: Option<Bitboard<L::Slot>>,
) -> Result<bool, Full> {
    let replaces = t.can(Capability::ReplacesDestruction);
    if exile.is_none() && replaces && replaced::ask(s, t, chosen)? {
        return Ok(true);
    }
    let mut graveyard = graveyard | sacrifices;
    if s.count_state_based_check() > s.profile().limits.state_based_iterations {
        s.end_game(Outcome::Stalled(StallReason::StateBasedIterations));
        return Ok(true);
    }
    // CR 704.3 checks all conditions before performing any actions. Detaching Equipment
    // can change a creature's toughness, so classify lethal damage before detaching it.
    let lethal = if s.has_regeneration_shields() || replaces {
        destroyed_for_damage(s, t, graveyard & !sacrifices)
    } else {
        Bitboard::EMPTY
    };
    if t.can(Capability::Deathtouch) {
        s.clear_deathtouch_damage(graveyard);
    }
    let mut loose = s.permanents_in(loose);
    attach::before_unattaching(s, t, loose)?;
    while let Some(attached) = s.next_permanent(&mut loose) {
        // A bestowed Aura is the only Aura here (see CR 702.103f).
        if s.bestowed(t, attached.slot()) {
            attach::end_while_attached(s, attached);
            s.cease_bestowed(attached);
        } else {
            attach::unattach(s, attached);
        }
    }
    if exile.is_none() && graveyard.is_empty() && tokens.is_empty() {
        if legends {
            s.ask(Pending::LegendRule {
                kept: Bitboard::EMPTY,
            });
        }
        return Ok(true);
    }
    // A creature with lethal damage is destroyed (CR 704.5g), so its destruction is proposed
    // to the replacement effects of destruction: a regeneration shield replaces it
    // (see [CR 614.8](https://yawgatog.com/resources/magic-rules/#R6148)): "Regeneration is a
    // destruction-replacement effect."
    // A shield counter does not: its replacement effect is of a destruction "as the result of
    // an effect" (see [CR 122.1c](https://yawgatog.com/resources/magic-rules/#R1221c)).
    if !lethal.is_empty() {
        let destroyed = if replaces {
            let destroyed = replacement::destroyed_for_damage(s, t, sink, lethal, chosen)?;
            // An Aura bound for a graveyard itself may have been sacrificed in place of its host.
            graveyard = graveyard.filter(|slot| s.permanent_at(slot).is_some());
            destroyed
        } else {
            let proposed = s.permanents_in(lethal);
            replacement::destruction(s, t, sink, proposed, Regeneration::Allowed, false)?
        };
        // Umbra armor destroys its Aura in place of the creature (see CR 702.89a).
        graveyard = graveyard & !(lethal & !destroyed) | destroyed;
    }
    // "As a single event": the one batch below is every action of this check that has an
    // event, and a batch's events are kept as one group (`event::move_batch`).
    s.reclaim_tokens(tokens)?;
    if let Some(exile) = exile {
        event::move_with_exile(s, t, sink, graveyard, sacrifices, exile)?;
        return Ok(true);
    }
    if graveyard.is_empty() {
        // Reclaiming a token can end a layer input even when no permanent moves.
        layers::refresh(s, t, sink)?;
        return Ok(true);
    }
    if !sacrifices.is_empty() {
        event::move_state_based(s, t, sink, graveyard, sacrifices)?;
        return Ok(true);
    }
    event::move_batch(
        s,
        t,
        sink,
        graveyard,
        Zone::Graveyard,
        Reason::StateBased,
        Entry::default(),
    )?;
    Ok(true)
}

/// What [`doomed`] finds: the permanents bound for graveyards, the tokens that cease to exist,
/// and each player's legendary permanents.
type Doomed<L> = (
    Bitboard<<L as Layout>::Slot>,
    Bitboard<<L as Layout>::Slot>,
    Legendary<L>,
);

/// Each of `leaving` leaves a game that goes on without them, in turn order, for their cause
/// in `causes`. A card returning from exile when its exiler leaves may ask a question
/// (see CR 610.3). Let the caller distinguish a pause from a capacity failure.
#[cold]
#[inline(never)]
fn go_on_without<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    leaving: PlayerSet,
    causes: &Causes<L>,
) -> Result<(), Full> {
    // The order is settled before anyone leaves: it borrows nothing of the state.
    for player in s.players_in_turn_order(leaving) {
        let cause = causes[player.index()].expect("a player who loses has a cause");
        crate::game::leave::leave(s, t, sink, player, cause)?;
    }
    Ok(())
}

/// The legendary permanents each player controls.
type Legendary<L> = PerPlayer<L, Bitboard<<L as Layout>::Slot>>;

/// The permanents state-based actions put into graveyards, and the tokens that cease to
/// exist.
///
/// [CR 704.5d](https://yawgatog.com/resources/magic-rules/#R7045d): "If a token is in a zone
/// other than the battlefield, it ceases to exist." A copy of a spell, which is in the shared pool
/// with the tokens, ceases to exist in a zone other than the stack ([CR 704.5e]).
///
/// [CR 704.5f](https://yawgatog.com/resources/magic-rules/#R7045f): "If a creature has
/// toughness 0 or less, it's put into its owner's graveyard."
///
/// [CR 704.5g](https://yawgatog.com/resources/magic-rules/#R7045g): "If a creature has
/// toughness greater than 0, it has damage marked on it, and the total damage marked on it is
/// greater than or equal to its toughness, that creature has been dealt lethal damage and is
/// destroyed."
///
/// [CR 704.5i](https://yawgatog.com/resources/magic-rules/#R7045i): "If a planeswalker has
/// loyalty 0, it's put into its owner's graveyard."
///
/// [CR 704.5m](https://yawgatog.com/resources/magic-rules/#R7045m): "If an Aura is attached to
/// an illegal object or player, or is not attached to an object or player, that Aura is put
/// into its owner's graveyard." What is legal is what the enchant abilities the Aura has now
/// allow, with protection ([`attach::may_stay_enchanting`]): Animate Dead attached to a creature
/// card that left its graveyard, or to a creature it did not put onto the battlefield, goes
/// to the graveyard. An Aura whose object left the battlefield or a graveyard is attached to
/// nothing (`zone::leave` detaches it from a permanent, `event::move_batch_to` from a card).
///
/// With them, in the same pass, the legendary permanents each player controls, for the legend
/// rule.
///
/// [CR 704.5e]: https://yawgatog.com/resources/magic-rules/#R7045e
fn doomed<L: Layout>(s: &State<L>, t: &GameTable) -> Doomed<L> {
    // A game none of whose cards is an Aura or makes one never asks (the count gate).
    let aura = t.subtypes().has(Subtype::Aura);
    let auras = aura.possible();
    let mut graveyard = Bitboard::EMPTY;
    let mut legendary: Legendary<L> = Table::filled(Bitboard::EMPTY);
    for (slot, d) in s.permanents_with_derived() {
        if d.supertypes.contains(Supertypes::LEGENDARY) {
            legendary[d.controller.index()].insert(slot);
        }
        let types = d.types;
        let dies = types.intersects(Types::CREATURE.union(Types::PLANESWALKER)) && {
            let o = s.object(slot);
            // See CR 702.12b: indestructible permanents "ignore the state-based action
            // that checks for lethal damage".
            let toughness = d.toughness;
            let lethal = types.contains(Types::CREATURE)
                && (toughness <= <L::Pt as vellum_kernel::Number>::ZERO
                    || (lethal_damage(d, o) && !d.keywords.contains(Keywords::INDESTRUCTIBLE)));
            lethal
                || (types.contains(Types::PLANESWALKER)
                    && vellum_kernel::Number::is_zero(o.counters().loyalty))
        };
        if dies || (auras && aura.of(d.subtypes) && aura_to_graveyard(s, t, slot)) {
            graveyard.insert(slot);
        }
    }
    by_power::judge(s, t, &mut graveyard);
    one_source::spare(s, t, &mut graveyard);
    zero_loyalty::spare(s, t, &mut graveyard);
    rule_change::exempt_legends(s, t, &mut legendary);
    // The zones' memberships hold everything off the battlefield and in a zone, so the
    // token slots need no scan. A token on the stack is a copy of a spell, which no token
    // can be, and stays there
    // ([CR 704.5e](https://yawgatog.com/resources/magic-rules/#R7045e)): "If a copy of a spell is in a zone
    // other than the stack, it ceases to exist."
    // See CR 723.3c: "This copy remains in exile for as long as the prepared permanent
    // remains on the battlefield and has the prepared designation."
    let away = s.in_zone(Zone::Library)
        | s.in_zone(Zone::Hand)
        | s.in_zone(Zone::Graveyard)
        | s.in_zone(Zone::Exile);
    let away = if State::<L>::KEEPS_ANTE {
        away | s.ante_zone()
    } else {
        away
    };
    let candidates = away & L::TOKEN_POOL;
    let tokens = if candidates.is_empty() {
        Bitboard::EMPTY
    } else {
        expired_tokens(s, candidates)
    };
    (graveyard, tokens, legendary)
}

/// Whether a creature with toughness greater than 0 has damage marked on it at least equal to
/// its toughness, the lethal damage of CR 704.5g.
#[inline]
fn lethal_damage<L: Layout>(d: &Derived<L>, o: &Object<L>) -> bool {
    use vellum_kernel::Number as _;
    let toughness = d.toughness;
    d.types.contains(Types::CREATURE)
        && toughness > L::Pt::ZERO
        && o.damage().to_i64() >= toughness.to_i64()
}

/// Whether an Aura is put into its owner's graveyard for being unattached or attached
/// illegally (see CR 704.5m): one that is not a bestowed Aura, which ceases to be bestowed
/// instead ([`attachments::attached_illegally`]).
#[cold]
#[inline(never)]
fn aura_to_graveyard<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    illegal_aura(s, t, slot) && !(t.can(Capability::AttachmentStateChecks) && s.bestowed(t, slot))
}

/// Whether an Aura is unattached or attached illegally (see CR 704.5m).
fn illegal_aura<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    match s.object(slot).attachment() {
        None => true,
        Some(Attachment::Object(host)) => !attach::may_stay_enchanting(s, t, slot, host),
        Some(Attachment::Player(player)) => !attach::may_enchant_player(s, t, slot, player),
    }
}

/// Tokens and spell copies outside the battlefield and stack that cease to exist
/// (see CR 704.5d–e). A copy still linked to a prepared permanent stays in exile
/// (see CR 723.3c).
#[cold]
#[inline(never)]
fn expired_tokens<L: Layout>(s: &State<L>, candidates: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
    let prepared = s.has_preparations();
    candidates.filter(|slot| {
        let object = s.object(slot);
        object.is_token()
            && !(prepared && object.zone() == Zone::Exile && s.prepare_source(slot).is_some())
    })
}

/// The permanents going to the graveyard only because they are destroyed for lethal damage
/// or deathtouch (CR 704.5g–h), which a regeneration shield may replace. A
/// creature with toughness 0 is put into its owner's graveyard and not destroyed
/// ([CR 704.5f](https://yawgatog.com/resources/magic-rules/#R7045f)), and neither is an
/// Aura attached to nothing or a planeswalker with no loyalty, so no shield saves them.
/// Only a game with a shield or an Aura that replaces a destruction asks, so [`doomed`], which every check calls, reads no more.
fn destroyed_for_damage<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    graveyard: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let aura = t.subtypes().has(Subtype::Aura);
    graveyard.filter(|slot| {
        let (d, o) = (s.derived(slot), s.object(slot));
        let unattached = aura.of(d.subtypes) && o.attachment().is_none();
        let no_loyalty = d.types.contains(Types::PLANESWALKER)
            && vellum_kernel::Number::is_zero(o.counters().loyalty)
            && !zero_loyalty::stays(s, t, slot);
        (by_power::lethal(s, t, slot) || deathtouch_damage(d, o)) && !unattached && !no_loyalty
    })
}

/// Under [CR 704.5h], "If a creature has toughness greater than 0, and it’s been dealt damage by a
/// source with deathtouch since the last time state-based actions were checked, that creature is
/// destroyed. Regeneration can replace this event."
///
/// [CR 704.5h]: https://yawgatog.com/resources/magic-rules/#R7045h
fn deathtouch_damage<L: Layout>(d: &Derived<L>, o: &Object<L>) -> bool {
    use vellum_kernel::Number as _;
    let toughness = d.toughness;
    d.types.contains(Types::CREATURE) && toughness > L::Pt::ZERO && o.took_deathtouch_damage()
}

/// Collects a check's deathtouch destructions and consumes marks on the objects that survive.
/// The destruction path consumes the rest after checking whether they can regenerate.
fn check_deathtouch<L: Layout>(s: &mut State<L>, graveyard: &mut Bitboard<L::Slot>) {
    let mut survivors = s
        .phased_out()
        .filter(|slot| s.object(slot).took_deathtouch_damage());
    for (slot, d) in s.permanents_with_derived() {
        let object = s.object(slot);
        if object.took_deathtouch_damage() {
            if deathtouch_damage(d, object) && !d.keywords.contains(Keywords::INDESTRUCTIBLE) {
                graveyard.insert(slot);
            } else {
                survivors.insert(slot);
            }
        }
    }
    s.clear_deathtouch_damage(survivors);
}

/// Finds deathtouch destructions, superseded world permanents and Roles, illegal attachments and
/// completed Sagas when the game may have them.
///
/// CR 704.5s: "... that Saga’s controller sacrifices it." The conditions are read before
/// the game performs any of these actions.
#[cold]
#[inline(never)]
fn read_additional_actions<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    graveyard: &mut Bitboard<L::Slot>,
) -> Result<Extra<L>, Full> {
    if t.can(Capability::Deathtouch) {
        check_deathtouch(s, graveyard);
    }
    if t.can(Capability::WorldRule) {
        world::superseded(s, graveyard)?;
    }
    let loose = if t.can(Capability::AttachmentStateChecks) {
        roles::superseded(s, t, graveyard);
        attachments::attached_illegally(s, t)
    } else {
        Bitboard::EMPTY
    };
    let sacrifices = if t.can(Capability::Saga) {
        crate::saga::completed(s, t)
    } else {
        Bitboard::EMPTY
    };
    Ok(Extra { loose, sacrifices })
}

/// Why each player loses the game, if they do.
type Causes<L> = PerPlayer<L, Option<LossCause<L>>>;

/// Ends the game as `loser` loses it for `cause`: they conceded
/// ([CR 104.3a](https://yawgatog.com/resources/magic-rules/#R1043a)): "A player can concede
/// the game at any time. A player who concedes leaves the game immediately. That player loses
/// the game."
pub(crate) fn end_game<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    loser: Seat,
    cause: LossCause<L>,
) {
    let mut causes: Causes<L> = Table::filled(None);
    causes[loser.index()] = Some(cause);
    // Concessions run outside a replay. Any return that asks waits for the next check.
    if end(s, t, sink, &causes).is_err() {
        s.end_game(Outcome::Stalled(StallReason::Capacity));
    }
}

/// Ends the game as an effect has each of `losers` lose it
/// (see [CR 104.3e](https://yawgatog.com/resources/magic-rules/#R1043e)): "An effect may state
/// that a player loses the game." With none of them, nothing ends.
pub(crate) fn lose_game<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    losers: PlayerSet,
    cause: LossCause<L>,
) -> Result<(), Full> {
    if losers.is_empty() {
        return Ok(());
    }
    let mut causes: Causes<L> = Table::filled(None);
    // Every one of them gets the one cause: the result is the same in any order.
    for loser in losers.in_seat_order() {
        causes[loser.index()] = Some(cause);
    }
    end(s, t, sink, &causes)
}

/// Ends the game as each player with a cause loses it. The one player left wins
/// ([CR 104.2a](https://yawgatog.com/resources/magic-rules/#R1042a)): "A player still in the
/// game wins the game if that player's opponents have all left the game." With nobody left it
/// is a draw ([CR 104.4a](https://yawgatog.com/resources/magic-rules/#R1044a)): "If all the
/// players remaining in a game lose simultaneously, the game is a draw."
///
/// The format determines whether the remaining players constitute one side. While it does
/// not, the game goes on, and each loser leaves it, in turn order (see CR 800.4a; `leave`).
fn end<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    causes: &Causes<L>,
) -> Result<(), Full> {
    let left = s
        .players()
        .filter(|player| causes[player.index()].is_none());
    let leaving = s
        .players()
        .filter(|player| causes[player.index()].is_some());
    let Some(outcome) = t.format().outcome_after_loss(left) else {
        return go_on_without(s, t, sink, leaving, causes);
    };
    // A designation a loser holds passes on as they leave (see CR 726.4, and see CR 727.4).
    crate::game::designations::leave(s, sink, leaving);
    reveal_face_down(s, sink);
    s.end_game(outcome);
    // They lose at once: the events of one happening, by seat, kept as one group.
    sink.together();
    for player in s.players().in_seat_order() {
        sink.push(match causes[player.index()] {
            Some(cause) => Event::Lose { player, cause },
            None => Event::Win { player },
        });
    }
    sink.apart();
    Ok(())
}

/// The legendary permanents each player controls that the legend rule applies to.
fn legendary<L: Layout>(s: &State<L>, t: &GameTable) -> Legendary<L> {
    let mut by_controller: Legendary<L> = Table::filled(Bitboard::EMPTY);
    // A permanent's derived characteristics, its controller among them, are at its place in
    // the battlefield list.
    for (slot, d) in s.permanents_with_derived() {
        if d.supertypes.contains(Supertypes::LEGENDARY) {
            by_controller[d.controller.index()].insert(slot);
        }
    }
    rule_change::exempt_legends(s, t, &mut by_controller);
    by_controller
}

/// Whether the permanents in `a` and `b` have the same name.
fn same_name<L: Layout>(s: &State<L>, t: &GameTable, a: L::Slot, b: L::Slot) -> bool {
    (s.compared_name(t, a)).is_some_and(|name| s.compared_name(t, b) == Some(name))
        || s.share_an_added_name(t, a, b)
}

/// Whether two of the permanents `mine` may have the same name. Two equal names have the same
/// length and the same letters at each place, so where no two names agree on that, no pair is
/// compared. Every check of state-based actions asks this of each player's legendary permanents.
fn some_names_may_repeat<L: Layout>(s: &State<L>, t: &GameTable, mine: Bitboard<L::Slot>) -> bool {
    // A permanent may have names that its letters say nothing of.
    if t.can(Capability::AddsAllNames) {
        return true;
    }
    let (_, repeats) = mine.fold((0u64, false), |(met, repeats), slot| {
        let name = s.permanent_name(t, slot).as_bytes();
        let letter = |place: usize| name.get(place).map_or(0, |&letter| usize::from(letter));
        let bit = 1u64 << ((name.len() + letter(0) * 5 + letter(name.len() / 2) * 11) % 64);
        (met | bit, repeats || met & bit != 0)
    });
    repeats
}

/// Whether some player controls two legendary permanents of `legendary` with the same name:
/// whether any legend-rule group exists, kept or not.
fn any_group<L: Layout>(s: &State<L>, t: &GameTable, legendary: &Legendary<L>) -> bool {
    legendary.iter().any(|&mine| {
        (mine.several()
            && some_names_may_repeat(s, t, mine)
            && mine.any_pair(|a, b| same_name(s, t, a, b)))
            // One slot can hold several tokens of one name.
            || (s.has_stacks() && mine.any(|slot| s.multiplicity(slot) >= 2))
    })
}

/// The legendary permanents with the same controller and name as the one in `slot`, of
/// `legendary`, each player's.
fn legend_group<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    legendary: &Legendary<L>,
    slot: L::Slot,
) -> Bitboard<L::Slot> {
    // The name of a permanent is its face up's (see CR 712.6c, 712.6d), or the one its copy
    // effect's exception gives it (see CR 707.9b), or the one an effect set (see CR 612.8).
    // Or it is one of those of all cards of a kind that an effect adds (see CR 201.2a).
    legendary[s.controller(slot).index()]
        .filter(|other| other == slot || same_name(s, t, slot, other))
}

/// The choice for the next legend-rule group in APNAP order (see CR 704.5j).
#[cold]
#[inline(never)]
pub(crate) fn legend_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kept: Bitboard<L::Slot>,
) -> Option<crate::decision::Decision<L>> {
    let (player, group) = unresolved_legends(s, t, kept)?;
    Some(crate::decision::Decision::objects(
        player,
        crate::decision::DecisionKind::ChooseObject,
        crate::engine::collapse(s, group),
        crate::card::Prompt::new(crate::card::Purpose::LegendRule).most(1),
    ))
}

/// The first legend-rule group, in APNAP order, with no permanent in `kept`: its controller
/// and members.
///
/// [CR 704.5j](https://yawgatog.com/resources/magic-rules/#R7045j): "If two or more legendary
/// permanents with the same name are controlled by the same player, that player chooses one of
/// them, and the rest are put into their owners' graveyards. This is called the 'legend
/// rule.'"
pub(crate) fn unresolved_legends<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kept: Bitboard<L::Slot>,
) -> Option<(Seat, Bitboard<L::Slot>)> {
    let legendary = &legendary(s, t);
    for player in s.players_in_turn_order(s.players()) {
        let mut seen = Bitboard::EMPTY;
        for &slot in s.battlefield() {
            if !legendary[player.index()].contains(slot) || seen.contains(slot) {
                continue;
            }
            let group = legend_group(s, t, legendary, slot);
            if s.count_objects(group) >= 2 && (group & kept).is_empty() {
                return Some((player, group));
            }
            seen |= group;
        }
    }
    None
}

/// Applies the legend rule once every group has a kept permanent: the rest go to their
/// owners' graveyards, simultaneously.
pub(crate) fn apply_legend_rule<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    kept: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let legendary = legendary(s, t);
    // A permanent is in its own group, so the doomed are those not kept whose group has
    // another member (or another token in the same stack).
    let legends = legendary
        .iter()
        .fold(Bitboard::EMPTY, |all, &mine| all | mine);
    let mut doomed =
        (legends & !kept).filter(|slot| s.count_objects(legend_group(s, t, &legendary, slot)) >= 2);
    if s.has_stacks() {
        let mut kept_legends = legends & kept;
        while let Some(slot) = kept_legends.min(|slot| slot) {
            kept_legends.remove(slot);
            let mult = s.multiplicity(slot);
            if mult > 1 {
                let extra = s.split_token_stack(sink, slot, mult - 1)?;
                doomed.insert(extra);
            }
        }
    }
    s.settle_question();
    event::move_batch(
        s,
        t,
        sink,
        doomed,
        Zone::Graveyard,
        Reason::StateBased,
        Entry::default(),
    )
}

/// See [CR 708.9]: "At the end of each game, all face-down permanents, face-down
/// components of merged permanents, and face-down spells must be revealed to all players."
///
/// [CR 708.9]: https://yawgatog.com/resources/magic-rules/#R7089
pub(crate) fn reveal_face_down<L: Layout>(s: &mut State<L>, sink: &mut Sink<L>) {
    s.reveal_face_down_components();
    let reveal = |s: &mut State<L>, sink: &mut Sink<L>, slot| {
        let object = s.object(slot);
        if object.face().is_face_down()
            && let Some(owner) = object.owner()
        {
            s.reveal(sink, owner, slot);
        }
    };
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        reveal(s, sink, slot);
    }
    for i in 0..s.stack().len() {
        if let Some(spell) = s.stack()[i].spell() {
            reveal(s, sink, spell.slot);
        }
    }
    for (_, slot) in s
        .phased_out()
        .sorted(|slot| (s.object(slot).timestamp(), slot))
    {
        reveal(s, sink, slot);
    }
}
