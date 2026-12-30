//! Damage proposals and effects that modify them ([CR 616.1]): protection, stored shields, the
//! prevention effect of shield counters ([CR 122.1c]), static abilities that prevent all
//! damage to players, and effects that change damage amounts ([`modifiers`]).
//!
//! Implements: CR 122.1c, CR 614.9, CR 615.6, CR 615.9, CR 615.12, CR 702.16e, CR 702.16j
//!
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
//! [CR 122.1c]: https://yawgatog.com/resources/magic-rules/#R1221c

use crate::card::{Ability, AbilityKind, Effect, ObjectAbility};
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Dealers, Recipient, ReplacementKind};
use crate::replacement::protection;
use crate::stack::delayed_triggers::fire_on_prevention;
use crate::state::{
    CounterKind, ObjectRef, RuleKind, ShieldFilter, ShieldFollow, ShieldLimit, State, Subject,
};
use crate::table::{Capability, GameTable};

use vellum_card::AbilityIx;

mod alike;
mod destroy_next;
mod divided;
mod heals_prior;
pub(crate) use heals_prior::heals_prior;
pub(crate) mod lasting;
mod may_prevent;
mod may_take;
mod modifiers;
mod per_source;
mod prevented;
mod redirect_all;
mod redirect_event;
mod redirect_next;
mod remaining;
mod shield_follows;
mod shields;
pub(crate) use shields::but_one;

pub(crate) use may_take::is_offered as may_take_damage;
pub(crate) use modifiers::{accepts_source, redirects};
pub(crate) use per_source::{
    most_prevented as most_prevented_of_source, prevents as prevents_of_source,
};
pub(crate) use prevented::{Prevented, Removal, puts_counters};
pub(super) use shields::shown;
pub(crate) use shields::shown_of;

/// Damage proposed before it is dealt: the proposal that prevention and replacement effects
/// of damage rewrite ([`damage`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Damage<L: Layout> {
    pub source: ObjectRef<L>,
    pub to: Recipient<L>,
    pub amount: L::Count,
    /// Which tokens of a stack deal `amount` together.
    pub dealers: Dealers<L>,
    /// It is combat damage (see [CR 510.2]).
    ///
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    pub combat: bool,
    /// It can be prevented: no effect says it can't ([CR 615.12]), "Some effects state that damage
    /// “can’t be prevented.” If unpreventable damage would be dealt, any applicable prevention
    /// effects are still applied to it. Those effects won’t prevent any damage, but any additional
    /// effects they have will take place. Existing damage prevention shields won’t be reduced by
    /// damage that can’t be prevented." Two prevention effects here have an additional effect,
    /// which applies even to a permanent dealt damage that can't be prevented: a shield counter's,
    /// which removes a shield counter ([`Change::ShieldCounter`]), [`Change::PreventForCounters`],
    /// which puts counters, and [`Change::PreventForRemoval`], which removes them. So do
    /// [`Change::PreventForCounter`], which puts one, [`Change::PreventForMill`], which mills
    /// cards, and [`Change::PreventForDraw`], which has two players draw.
    ///
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    pub preventable: bool,
    /// The recipient is a permanent whose shield counters' prevention effect has already
    /// removed a counter for damage dealt at the same time, so it prevents this damage
    /// without removing another ([CR 122.1c]): shield counters create "a single prevention
    /// effect", and combat damage from several sources is dealt simultaneously (see CR 510.2).
    /// [`damage`] returns it set when a shield counter applied to this damage, so the combat
    /// damage step sets it for the recipient's later damage of the step. Damage that is not
    /// dealt at the same time as other damage to the same recipient starts with it unset.
    ///
    /// [CR 122.1c]: https://yawgatog.com/resources/magic-rules/#R1221c
    pub shielded: bool,
}

/// Applies the replacement and prevention effects of damage to `proposal`: protection
/// ([CR 702.16e]), "Any damage that would be dealt by sources that have the stated quality to
/// a permanent or player with protection is prevented"; shields matching the recipient or
/// source; and static abilities that multiply damage. Prevented damage is never dealt
/// ([CR 615.6]): "If damage that would be dealt is prevented, it never happens."
///
/// Gated on the kind: while no effect gives protection, no permanent replaces damage, no
/// shield is on anything and no card in the game uses shield counters, the proposal is
/// returned as built after three ANDs.
///
/// `together` keeps the counters that a prevention effect puts for this damage, for a caller
/// that deals the damage of several sources at the same time and puts them once it is done
/// ([`Prevented::put`]). With none, they are put here.
///
/// [`Full`] if the layout's scratch lists fill or a choice of order stops the run
/// ([`super::answer`]).
///
/// [CR 702.16e]: https://yawgatog.com/resources/magic-rules/#R70216e
/// [CR 615.6]: https://yawgatog.com/resources/magic-rules/#R6156
#[inline]
pub(crate) fn damage<L: Layout>(
    game: &mut Game<'_, L>,
    proposal: Damage<L>,
    together: Option<&mut Prevented<L>>,
) -> Result<Damage<L>, Full> {
    if game.table().can(Capability::Morph) && proposal.amount > L::Count::default() {
        turn_up_before_damage(game, &proposal)?;
    }
    let s = game.state();
    let live = s
        .replacing()
        .is_some_and(|r| r.protects() || r.replaces(ReplacementKind::Damage));
    let counters =
        game.table().can(Capability::CounterReplacements) && shield_counters(s, &proposal);
    if !live
        && !counters
        && !s.has_damage_effects()
        && !player_protected(s, game.table(), &proposal)
        && !prevented_by_rule(s, game.table())
    {
        return Ok(proposal);
    }
    replaced(game, proposal, together)
}

/// Whether any static rule-change prevention effect ([`RuleKind::PreventDamageBy`]) is active.
/// One bitfield check in games without such a card.
#[inline]
fn prevented_by_rule<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let of_kind = t.rules_of(RuleKind::PreventDamageBy);
    !of_kind.is_empty() && !s.rules_for(s.turn().active()).common(of_kind).is_empty()
}

/// Whether the shield counters' prevention effect applies to `p` ([CR 122.1c]): its recipient
/// is a permanent with a shield counter on it, or one whose last counter that effect removed
/// for damage dealt at the same time ([`Damage::shielded`]), which it still prevents. Read
/// only in a game with a card that can put one on a permanent.
///
/// [CR 122.1c]: https://yawgatog.com/resources/magic-rules/#R1221c
#[cold]
#[inline(never)]
fn shield_counters<L: Layout>(s: &State<L>, p: &Damage<L>) -> bool {
    match p.to {
        Recipient::Permanent(r) => {
            s.is_current(r)
                && (p.shielded || s.counters_of(r.slot, CounterKind::Shield) > L::Count::default())
        }
        Recipient::Player(_) => false,
    }
}

/// Turns face up a face-down source or recipient of the damage that is turned face up as it
/// would deal or be dealt damage ([`crate::objects::face_down::before_use`]). Out of line: only
/// a game with face-down permanents comes here.
#[cold]
#[inline(never)]
fn turn_up_before_damage<L: Layout>(game: &mut Game<'_, L>, p: &Damage<L>) -> Result<(), Full> {
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    if s.is_current(p.source) {
        crate::objects::face_down::before_use(s, t, sink, p.source.slot)?;
    }
    if let Recipient::Permanent(to) = p.to
        && s.is_current(to)
    {
        crate::objects::face_down::before_use(s, t, sink, to.slot)?;
    }
    Ok(())
}

/// Whether the damage would be dealt to a player with protection from its source, which
/// prevents it: from everything ([CR 702.16j]), "All damage that would be dealt to such a
/// permanent or player is prevented.", or from each of their opponents, one of whom controls the
/// source (see [CR 702.16k]), or from a quality the source has (see CR 702.16e). One AND while
/// no card in the game gives a player protection.
///
/// [CR 702.16j]: https://yawgatog.com/resources/magic-rules/#R70216j
/// [CR 702.16k]: https://yawgatog.com/resources/magic-rules/#R70216k
#[inline]
fn player_protected<L: Layout>(s: &State<L>, t: &GameTable, p: &Damage<L>) -> bool {
    let controller = || source_controller(s, p.source);
    let threat = protection::Threat::Damage(p.source);
    matches!(p.to, Recipient::Player(player)
        if rule_change::protected_from(s, t, player, threat, controller))
}

/// The controller of `source`, as it is or as it last existed (see CR 608.2h), or its owner if
/// it has none.
#[inline]
fn source_controller<L: Layout>(s: &State<L>, source: ObjectRef<L>) -> Option<Seat> {
    if s.is_current(source) && !s.object(source.slot).is_phased_out() {
        s.controller_or_owner(source.slot)
    } else {
        s.last_known(source).map(|known| known.derived.controller)
    }
}

/// A replacement or prevention effect of damage, by where it comes from: what [CR 614.5]
/// counts as having applied. "A replacement effect doesn't invoke itself repeatedly; it gets
/// only one opportunity to affect an event or any modified events that may replace that
/// event."
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Key<S> {
    /// The recipient's protection.
    Protection,
    /// The single prevention effect of the recipient's shield counters (CR 122.1c).
    ShieldCounter,
    /// A shield of the Effects store, by its timestamp.
    Shield(u16),
    /// A redirection by its timestamp and the permanent chosen as it resolved.
    Redirect(u16, S),
    /// A redirection to a player, by its timestamp.
    RedirectToPlayer(u16, Seat),
    /// A static ability of a permanent, which may be one of a card under it.
    Ability(S, ObjectAbility),
}

/// What an effect that applies does to the damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Change {
    /// Prevents all of it without using up a shield.
    PreventAll,
    /// Prevents what the shield can, and something follows for the player who made it or its target.
    PreventLinked,
    /// Uses up a shield that prevents the next instance of damage (see [CR 615.8]),
    /// "regardless of how much damage that is."
    ///
    /// [CR 615.8]: https://yawgatog.com/resources/magic-rules/#R6158
    PreventNextTime,
    /// Prevents up to what is left of a shield of an amount (see [CR 615.7]).
    ///
    /// [CR 615.7]: https://yawgatog.com/resources/magic-rules/#R6157
    PreventSome,
    /// Prevents N of it, or of what each token of a stack deals of it, without using up a shield.
    PreventEach(u32),
    /// [`Change::PreventEach`], if the controller of the permanent with the ability chooses to
    /// ([`may_prevent`]).
    MayPreventEach(u32),
    /// Prevents N of it, or of what each token of a stack deals of it, and counts that against what
    /// the ability prevents of all the damage of its source at one time ([`per_source`]).
    PreventOfSource(u32),
    /// Prevents all but N of it, or of what each token of a stack deals of it.
    PreventAllBut(u8),
    /// Halves it, rounded down, or what each token of a stack deals of it: by preventing half of it,
    /// rounded up, or by having its source deal half as much instead.
    Half { prevents: bool },
    /// Multiplies it by N.
    Multiply(u8),
    /// [`Change::Multiply`] of all the damage one permanent deals at one time, which uses the effect
    /// up ([`Prevented::used_up`]).
    MultiplyNext(u8),
    /// Makes it N, or N from each token of a stack that would deal some of it.
    Exactly(u8),
    /// Adds N to it, or to what each token of a stack deals of it: "it deals that much damage plus
    /// N instead".
    Plus(u32),
    /// Raises it to N, which it was below as the effects that apply were found: "that source
    /// deals damage equal to [this]'s power instead".
    AtLeast(u32),
    /// Deals it to the permanent with the ability, or to that permanent's host, instead of to
    /// the player or permanent it would be dealt to ([CR 614.9]): "Some effects replace damage dealt to one battle, creature,
    /// planeswalker, or player with the same damage dealt to another battle, creature,
    /// planeswalker, or player; such effects are called redirection effects."
    ///
    /// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
    RedirectTo { to_this: bool },
    /// Deals the damage to the permanent chosen as the effect began (see CR 614.9).
    RedirectToChosen,
    /// Deals as much of it as is left of the effect to what was chosen as the effect began, and
    /// uses that much up ([`redirect_next`]).
    RedirectNext,
    /// Deals all of it, and the rest of the damage dealt at the same time, to what was chosen as the
    /// effect began or to the controller of its source, and ends the effect ([`redirect_event`]).
    RedirectNextEvent,
    /// Deals all of it to the effect's controller, if they choose to ([`may_take`]).
    MayTake,
    /// The prevention effect of shield counters ([CR 122.1c]): "If damage would be dealt to
    /// this permanent, prevent that damage and remove a shield counter from it." It removes
    /// one counter however many the permanent has, unless [`Damage::shielded`] says one was
    /// already removed for damage dealt at the same time. With `prevents` unset the damage
    /// can't be prevented, and only the counter is removed ([CR 615.12]): "any additional
    /// effects they have will take place."
    ///
    /// [CR 122.1c]: https://yawgatog.com/resources/magic-rules/#R1221c
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    ShieldCounter { prevents: bool },
    /// Prevents all of it, and that many counters of this kind go on the permanent it would be
    /// dealt to ([`prevented`]). With `prevents` unset the damage can't be prevented, and only
    /// the counters are put (see CR 615.12).
    PreventForCounters { kind: CounterKind, prevents: bool },
    /// Puts that many counters of this kind on the permanent it would be dealt to instead, by the
    /// controller of the permanent with the ability. No prevention, so it replaces damage that
    /// can't be prevented too.
    AsCounters { kind: CounterKind },
    /// Puts that many counters of this kind on the permanent with the ability instead. As with
    /// [`Change::AsCounters`], it is no prevention.
    AsCountersOnThis { kind: CounterKind },
    /// Prevents all of it, and one counter of this kind goes on the permanent with the ability
    /// ([`prevented`]). With `prevents` unset the damage can't be prevented, and only the counter
    /// is put (see CR 615.12).
    PreventForCounter { kind: CounterKind, prevents: bool },
    /// Prevents all of it and removes counters of this kind ([`prevented`]). They are removed
    /// even when the damage can't be prevented (see CR 615.12).
    PreventForRemoval {
        removes: (CounterKind, Removal),
        prevents: bool,
    },
    /// Prevents all of it, and the reflexive ability at this place of the same face triggers for
    /// that amount ([`prevented`]). It applies only to damage that can be prevented.
    PreventForTrigger { then: AbilityIx },
    /// Prevents all of it, and then does this for the damage prevented ([`prevented`]). It applies
    /// only to damage that can be prevented, as it counts only what was "prevented this way".
    PreventAndThen(Follows),
    /// [`Change::PreventAndThen`] by a shield that is not used up, which the player `you` made
    /// ([`shield_follows`]).
    PreventByShieldAndThen {
        follows: Follows,
        you: Seat,
        prevents: bool,
    },
    /// Prevents or replaces all of it, and these players each mill that many cards
    /// ([`prevented`]). With `prevents` unset the damage can't be prevented, and the cards are
    /// milled all the same (see CR 615.12). `cards` says whether they exile the cards instead.
    PreventForMill {
        /// Who mills, and how many cards for each damage.
        mills: (crate::PlayerSet, u8),
        prevents: bool,
        cards: Taken,
    },
    /// Prevents all of it, and the controller of the permanent with the ability and the player it
    /// would be dealt to each draw half that many cards, rounded down ([`prevented`]). With
    /// `prevents` unset the damage can't be prevented, and the cards are drawn all the same (see
    /// CR 615.12).
    PreventForDraw { prevents: bool },
    /// Prevents all of it, and the controller of its source draws that many cards ([`prevented`]).
    /// It applies only to damage that can be prevented.
    PreventForSourceDraw,
    /// The controller of the permanent it would be dealt to sacrifices that many permanents instead
    /// ([`prevented`]). No prevention, so it replaces damage that can't be prevented too.
    InsteadSacrifice,
    /// Uses up the effect, which destroys the permanent it would be dealt to instead
    /// ([`destroy_next`]). No prevention, so it replaces damage that can't be prevented too.
    DestroyInstead,
}

impl Change {
    /// Whether it prevents the damage and has cards drawn for it.
    fn has_cards_drawn(self) -> bool {
        matches!(
            self,
            Change::PreventForDraw { .. } | Change::PreventForSourceDraw
        )
    }
}

/// What becomes of the cards that players take for damage prevented.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Taken {
    /// Milled, or with `instead` milled in place of damage that nothing prevents.
    Mill { instead: bool },
    /// Milled, and as many of these counters go on the permanent with the ability.
    MillForCounters(CounterKind),
    /// Exiled from the top of the library.
    ExileTop,
    /// Exiled from the graveyard, of the player's choice.
    ExileFromGraveyard,
    /// The same, and a player whose graveyard holds fewer loses the game.
    ExileFromGraveyardOrLose,
}

/// What an ability does for each 1 damage that it prevented.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Follows {
    /// Its controller gains 1 life ([`vellum_card::Rewrite::PreventAndGainLife`]).
    GainLife,
    /// A counter of this kind goes on the permanent that would be dealt the damage
    /// ([`vellum_card::Rewrite::PreventAndAddCountersToDamaged`]).
    Counters(CounterKind),
    /// Its controller creates one of this token
    /// ([`vellum_card::Rewrite::PreventAndCreateTokens`]).
    Tokens(vellum_card::AddedToken),
}

/// An effect that applies to the damage now: where it comes from, what it does, the shield's
/// place in the store for a shield, and the object a player choosing an order is shown for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Candidate<S> {
    key: Key<S>,
    change: Change,
    at: usize,
    shown: Option<S>,
}

/// The scratch lists in [`replaced`] hold this many effects in `Small` and grow in `Large`.
const MOST: usize = 16;

/// The effects that have applied to one damage.
type Applied<L> = <L as Layout>::Queue<Option<Key<<L as Layout>::Slot>>, MOST>;

type Candidates<L> = <L as Layout>::Queue<Option<Candidate<<L as Layout>::Slot>>, MOST>;

/// [`damage`] once some effect may apply: the loop of [CR 616.1]: "If two or more replacement
/// and/or prevention effects are attempting to modify the way an event affects an object or
/// player, the affected object's controller (or its owner if it has no controller) or the
/// affected player chooses one to apply". The effects that apply and have not applied are
/// collected, one is applied, and they are collected again ([CR 616.1f]): "Once the chosen
/// effect has been applied, this process is repeated (taking into account only replacement or
/// prevention effects that would now be applicable) until there are no more left to apply."
/// Once no damage is left, nothing is left to modify. None of these is a self-replacement
/// effect or changes control, copies or turns a face (CR 616.1a to 616.1d), so any may be
/// chosen ([CR 616.1e]): "Any of the applicable replacement and/or prevention effects may be
/// chosen."
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
/// [CR 616.1e]: https://yawgatog.com/resources/magic-rules/#R6161e
#[cold]
#[inline(never)]
fn replaced<L: Layout>(
    game: &mut Game<'_, L>,
    p: Damage<L>,
    together: Option<&mut Prevented<L>>,
) -> Result<Damage<L>, Full> {
    let mut own = None;
    let counters = match together {
        Some(together) => together,
        None => own.insert(Prevented::new(game.state())),
    };
    let p = rewritten(game, p, counters, Applied::<L>::default())?;
    if let Some(own) = own {
        own.put(game)?;
    }
    Ok(p)
}

/// The loop of [`replaced`] for `p`, to which the effects of `applied` have applied already.
#[allow(
    clippy::too_many_lines,
    reason = "each change to the damage is applied in one match"
)]
fn rewritten<L: Layout>(
    game: &mut Game<'_, L>,
    mut p: Damage<L>,
    counters: &mut Prevented<L>,
    mut applied: Applied<L>,
) -> Result<Damage<L>, Full> {
    while p.amount > L::Count::default() {
        heals_prior::apply(game, &p, counters);
        let (s, t, sources) = (game.state(), game.table(), counters.sources());
        let mut found = candidates(s, t, &p, counters, applied.as_slice())?;
        counters.keep_choice(s, found.as_mut_slice());
        let Some(c) = modifiers::choose(game, &p, found.as_slice())? else {
            break;
        };
        applied.push(Some(c.key))?;
        // What an effect that prevents the damage leaves of it, where it can be prevented.
        let amount = p.amount;
        let left = |prevents| {
            if prevents {
                L::Count::default()
            } else {
                amount
            }
        };
        p.amount = match c.change {
            Change::PreventAll => L::Count::default(),
            Change::PreventNextTime | Change::PreventSome | Change::PreventLinked => {
                p.amount - prevented_by_shield(game, &p, c.at, counters)?
            }
            Change::PreventEach(n) => remaining::less_each::<L>(p.amount, n, sources)?,
            Change::MayPreventEach(n) => {
                let rest = remaining::less_each::<L>(p.amount, n, sources)?;
                if may_prevent::chosen(game, &p, c.key, (rest, counters.tokens()))? {
                    rest
                } else {
                    p.amount
                }
            }
            Change::PreventOfSource(n) => per_source::prevent(counters, c.key, &p, n)?,
            Change::PreventAllBut(n) => remaining::all_but::<L>(p.amount, n, sources)?,
            Change::Half { .. } => remaining::half::<L>(p.amount, sources)?,
            Change::Multiply(n) | Change::MultiplyNext(n) => {
                if let (Change::MultiplyNext(_), Key::Shield(timestamp)) = (c.change, c.key) {
                    counters.used_up(timestamp);
                }
                vellum_kernel::Number::checked_mul(p.amount, n.into()).ok_or(Full::here())?
            }
            Change::Plus(n) => {
                let n = remaining::of_each::<L>(p.amount, n.into(), sources)?;
                vellum_kernel::Number::checked_add(p.amount, n).ok_or(Full::here())?
            }
            Change::Exactly(n) => remaining::of_each::<L>(p.amount, n.into(), sources)?,
            Change::AtLeast(n) => <L::Count as vellum_kernel::Number>::try_from_i64(i64::from(n))
                .ok_or_else(Full::here)?,
            Change::PreventForCounters { kind, prevents } => {
                if let (Recipient::Permanent(on), Key::Ability(_, ability)) = (p.to, c.key) {
                    let lethal = prevented::lethal_to_each(game, &p);
                    counters.add(on, ability, kind, (p.amount, lethal))?;
                }
                left(prevents)
            }
            Change::AsCounters { kind } => {
                if let (Recipient::Permanent(on), Key::Ability(by, ability)) = (p.to, c.key) {
                    let by = game.state().controller(by);
                    counters.instead(on, (by, ability), kind, p.amount)?;
                }
                L::Count::default()
            }
            Change::AsCountersOnThis { kind } => {
                if let Key::Ability(by, ability) = c.key {
                    let (on, you) = (game.state().object_ref(by), game.state().controller(by));
                    counters.instead(on, (you, ability), kind, p.amount)?;
                }
                L::Count::default()
            }
            Change::PreventForCounter { kind, prevents } => {
                if let Key::Ability(by, ability) = c.key {
                    counters.one(game.state().object_ref(by), ability, kind)?;
                }
                left(prevents)
            }
            Change::PreventForRemoval { removes, prevents } => {
                if let Key::Ability(by, ability) = c.key {
                    counters.remove(game, (by, ability), removes, &p)?;
                }
                left(prevents)
            }
            Change::PreventForTrigger { then } => {
                if let Key::Ability(by, ability) = c.key {
                    counters.trigger(game, (by, ability), then, (p.amount, p.combat))?;
                }
                L::Count::default()
            }
            Change::PreventAndThen(follows) => {
                if let Key::Ability(by, ability) = c.key {
                    counters.follow(game, (by, ability), follows, &p)?;
                }
                L::Count::default()
            }
            Change::PreventByShieldAndThen {
                follows,
                you,
                prevents,
            } => {
                counters.follow_shield(game, you, follows, &p)?;
                if prevents {
                    L::Count::default()
                } else {
                    p.amount
                }
            }
            Change::DestroyInstead => {
                let Key::Shield(timestamp) = c.key else {
                    unreachable!("an effect of the store is known by when it began")
                };
                destroy_next::apply(game.state, &p, timestamp, counters)?
            }
            Change::PreventForMill {
                mills,
                prevents,
                cards,
            } => {
                if let Key::Ability(by, ability) = c.key {
                    counters.mill(game, (by, ability), (mills, cards), p.amount)?;
                }
                left(prevents)
            }
            Change::PreventForDraw { prevents } => {
                if let (Key::Ability(by, ability), Recipient::Player(player)) = (c.key, p.to) {
                    let s = game.state();
                    let by = (s.object_ref(by), s.controller(by));
                    counters.draw_half(by, ability, player, p.amount)?;
                }
                left(prevents)
            }
            Change::PreventForSourceDraw => {
                if let Key::Ability(by, ability) = c.key {
                    counters.source_draws(game, (by, ability), p.source, p.amount)?;
                }
                L::Count::default()
            }
            Change::InsteadSacrifice => {
                if let Key::Ability(by, ability) = c.key {
                    counters.sacrifice(game, (by, ability), (p.amount, p.combat))?;
                }
                L::Count::default()
            }
            Change::RedirectTo { .. } | Change::RedirectToChosen => {
                modifiers::redirect(game, &mut p, c, counters)?;
                p.amount
            }
            Change::RedirectNext => redirect_next::apply(game, &mut p, c, counters, &applied)?,
            Change::RedirectNextEvent => {
                redirect_event::apply(game, &mut p, c, counters)?;
                p.amount
            }
            Change::MayTake => {
                may_take::apply(game, &mut p, c.key, counters)?;
                p.amount
            }
            Change::ShieldCounter { prevents } => {
                if !p.shielded
                    && let Recipient::Permanent(r) = p.to
                {
                    let one = <L::Count as vellum_kernel::Number>::ONE;
                    crate::zones::counters::remove_from_object(game, r, CounterKind::Shield, one)?;
                    p.shielded = true;
                    counters.shield(r);
                }
                left(prevents)
            }
        };
        counters.redivide(c.change, amount, &mut p);
        counters.count_prevented(game.table(), p.to, &c, (amount, p.amount))?;
    }
    Ok(p)
}

/// Whether `shield` is for the next time one source would deal damage, which ends once all that the
/// source deals at that time has met it ([`Prevented::used_up`]).
fn lasts_for_the_event<L: Layout>(shield: &crate::state::ShieldAt<L>) -> bool {
    shield.shield.limit == ShieldLimit::NextTime && shield.shield.scope.spans_recipients()
}

/// Applies the consumable shield at `at` in the store to `p`, and returns how much it prevented.
/// What the shield does about it is kept in `counters` until the damage has been dealt, and a
/// reflexive ability that waits for a player's shield triggers.
///
/// A shield for the next time one source would deal damage prevents all that it deals at that time,
/// so it lasts until `counters` is done with the damage ([`Prevented::put`]). "Each of these
/// prevents the next instance of damage from that source" (see CR 615.8), and what one source deals
/// to several recipients at once, as with trample, is one instance.
fn prevented_by_shield<L: Layout>(
    game: &mut Game<'_, L>,
    p: &Damage<L>,
    at: usize,
    counters: &mut Prevented<L>,
) -> Result<L::Count, Full> {
    let shield = (game.state)
        .shields_for(subject(p.to), p.source, p.combat)
        .find(|shield| shield.at == at);
    // "The next time a creature of the chosen type would deal damage" is said of one token of a stack,
    // and the others of it deal theirs.
    let sources = counters.sources();
    let of_one = sources > 1
        && shield.is_some_and(|shield| {
            shield.shield.limit == ShieldLimit::NextTime
                && matches!(
                    shield.shield.filter,
                    ShieldFilter::OfCreatureType(_) | ShieldFilter::Sources(_)
                )
        });
    let amount = if of_one {
        counters.of_one(p.amount)?
    } else {
        p.amount
    };
    let prevented = if let Some(shield) = shield.filter(lasts_for_the_event) {
        counters.used_up(shield.timestamp);
        amount
    } else {
        game.state.prevent_with(at, amount)
    };
    let Some(shield) = shield else {
        return Ok(prevented);
    };
    let shield = shields::with_rider(game.table, shield);
    counters.prevented_by(game, shield, (p.source, p.to, prevented))?;
    if let Recipient::Player(player) = p.to
        && !game.state.delayed().is_empty()
    {
        let (s, t) = (&mut *game.state, game.table);
        fire_on_prevention(s, t, (shield.source, player), p.source, prevented)?;
    }
    Ok(prevented)
}

/// The effects that apply to `p` now and are not among `applied`, protection first, then the
/// shields in the order they began, then the static abilities in the order of the
/// battlefield. `counters` says how many tokens of a stack deal the damage together, or 1, and what was
/// prevented of the damage dealt at the same time, with the shields for the next time a source would
/// deal damage that already met some of it ([`Prevented::spent`]). They prevent the rest of what it
/// deals, so no other such shield does.
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    counters: &Prevented<L>,
    applied: &[Option<Key<L::Slot>>],
) -> Result<Candidates<L>, Full> {
    let used_up = counters.spent();
    let mut found = Candidates::<L>::default();
    let mut add = |c: Candidate<L::Slot>| {
        if applied.contains(&Some(c.key)) {
            Ok(())
        } else {
            found.push(Some(c))
        }
    };
    // CR 615.12: "Existing damage prevention shields won’t be reduced by damage that
    // can’t be prevented." A rider counting prevented damage has no damage to offer. The
    // prevention effects of a shield counter and of an ability that puts counters are still
    // applied for their additional effects.
    // Damage replacements that aren't prevention still apply.
    let preventable = p.preventable && !modifiers::unpreventable(s, t, p);
    if t.can(Capability::CounterReplacements) && shield_counters(s, p) {
        add(Candidate {
            key: Key::ShieldCounter,
            change: Change::ShieldCounter {
                prevents: preventable,
            },
            at: 0,
            shown: None,
        })?;
    }
    if let Recipient::Permanent(to) = p.to
        && s.is_current(to)
        && s.replacing()
            .is_some_and(|r| r.replaces(ReplacementKind::Damage))
    {
        prevented::candidates(s, t, to, preventable, p.combat, &mut add)?;
    }
    if preventable {
        let protected = match p.to {
            Recipient::Permanent(r) => protection::protected_from_damage(s, t, r.slot, p.source),
            Recipient::Player(_) => player_protected(s, t, p),
        };
        if protected {
            add(Candidate {
                key: Key::Protection,
                change: Change::PreventAll,
                at: 0,
                shown: None,
            })?;
        }
    }
    if let Recipient::Player(player) = p.to
        && s.replacing()
            .is_some_and(|r| r.replaces(ReplacementKind::Damage))
    {
        modifiers::prevented_to_player(s, t, player, preventable, &mut add)?;
    }
    if s.has_prevention_shields() {
        let shields = || {
            s.shields_for(subject(p.to), p.source, p.combat)
                .filter(|&shield| {
                    (preventable
                        || matches!(
                            shield.shield.filter,
                            ShieldFilter::Follows(ShieldFollow::CountersOfDamage { .. })
                        ))
                        && shields::applies(s, t, p, shield)
                })
        };
        let met = !used_up.is_empty() && shields().any(|at| used_up.contains(&at.timestamp));
        for shield in shields() {
            let spare = met && lasts_for_the_event(&shield) && !used_up.contains(&shield.timestamp);
            if !spare {
                add(shields::candidate(s, t, shield, preventable)?)?;
            }
        }
    }
    if preventable {
        shields::prevented_by_rules(s, t, p, &mut add)?;
    }
    if s.replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Damage))
    {
        modifiers::changed(s, t, p, (preventable, counters), &mut add)?;
        if preventable && t.can(Capability::EmblemLimitsDamage) {
            shields::limited_by_emblems(s, t, p, counters.sources(), &mut add)?;
        }
        modifiers::redirected(s, t, p, &mut add)?;
    }
    if s.has_damage_effects() {
        lasting::candidates(s, t, p, &mut add)?;
    }
    Ok(found)
}

/// The ability `ability` of a card's face, or the face's spell with none: where an effect in the
/// Effects store came from.
#[allow(
    clippy::disallowed_methods,
    reason = "reads an ability by the face and place a stored effect recorded"
)]
pub(crate) fn ability_of<C: vellum_kernel::CardId>(
    t: &GameTable,
    card: C,
    face: vellum_card::FaceIx,
    ability: Option<vellum_card::FaceAbility>,
) -> Option<&'static Ability> {
    let face = t.def(card).face(face);
    match ability {
        Some(ability) => Some(face.ability(ability)),
        None => (face.abilities.iter()).find(|a| a.kind() == AbilityKind::Spell),
    }
}

/// The instructions of [`ability_of`], but for those of its modes.
fn body_of<C: vellum_kernel::CardId>(
    t: &GameTable,
    card: C,
    face: vellum_card::FaceIx,
    ability: Option<vellum_card::FaceAbility>,
) -> Option<&'static Effect> {
    match ability_of(t, card, face, ability)?.body() {
        crate::card::Behavior::Data(effect) => Some(effect),
        crate::card::Behavior::Custom(_) => None,
    }
}

/// The object a player choosing an order is shown for the protection of the player dealt `p`:
/// the permanent whose static ability gives it, or else the card of the resolved effect that
/// does ([`shown`]).
fn protection_shown<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
) -> Result<Option<L::Slot>, Full> {
    let Recipient::Player(player) = p.to else {
        return Ok(None);
    };
    let threat = protection::Threat::Damage(p.source);
    match rule_change::protection_giver(s, t, player, threat, source_controller(s, p.source)) {
        Some(Ok(permanent)) => Ok(Some(permanent)),
        Some(Err(card)) => shown(s, t, card),
        None => Ok(None),
    }
}

/// What a shield on the recipient is on.
fn subject<L: Layout>(to: Recipient<L>) -> Subject<L> {
    match to {
        Recipient::Player(player) => Subject::Player(player),
        Recipient::Permanent(r) => Subject::Object(r),
    }
}

/// The player who chooses the order of the effects on damage to `to` (CR 616.1): the player
/// dealt it, or the controller of the permanent dealt it.
fn affected<L: Layout>(s: &State<L>, to: Recipient<L>) -> Seat {
    match to {
        Recipient::Player(player) => player,
        Recipient::Permanent(r) => s.controller(r.slot),
    }
}
