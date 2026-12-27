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
use crate::replacement::event::{Recipient, ReplacementKind};
use crate::replacement::protection;
use crate::stack::delayed_triggers::fire_on_prevention;
use crate::state::{CounterKind, ObjectRef, RuleKind, State, Subject};
use crate::table::{Capability, GameTable};

use vellum_card::{AbilityIx, Filter, Players};
use vellum_kernel::UnsignedNumber as _;

pub(crate) mod lasting;
mod modifiers;
mod prevented;
mod shields;

pub(crate) use modifiers::{accepts_source, redirects};
pub(crate) use prevented::{Prevented, Removal, puts_counters};
pub(super) use shields::shown;

/// Damage proposed before it is dealt: the proposal that prevention and replacement effects
/// of damage rewrite ([`damage`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Damage<L: Layout> {
    pub source: ObjectRef<L>,
    pub to: Recipient<L>,
    pub amount: L::Count,
    /// It is combat damage (see [CR 510.2]).
    ///
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    pub combat: bool,
    /// It can be prevented: no effect says it can't ([CR 615.12]), "Some effects state that
    /// damage “can’t be prevented.” If unpreventable damage would be dealt, any applicable
    /// prevention effects are still applied to it. Those effects won’t prevent any damage,
    /// but any additional effects they have will take place. Existing damage prevention
    /// shields won’t be reduced by damage that can’t be prevented." Two prevention effects
    /// here have an additional effect, which applies even to a permanent dealt damage that
    /// can't be prevented: a shield counter's, which removes a shield counter
    /// ([`Change::ShieldCounter`]), [`Change::PreventForCounters`], which puts counters, and
    /// [`Change::PreventForRemoval`], which removes them. So do [`Change::PreventForCounter`],
    /// which puts one, [`Change::PreventForMill`], which mills cards, and
    /// [`Change::PreventForDraw`], which has two players draw.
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
    let controller = || source_controller(s, p);
    let threat = protection::Threat::Damage(p.source);
    matches!(p.to, Recipient::Player(player)
        if rule_change::protected_from(s, t, player, threat, controller))
}

/// The controller of the source of `p`, as it is or as it last existed (see CR 608.2h), or
/// its owner if it has none.
#[inline]
fn source_controller<L: Layout>(s: &State<L>, p: &Damage<L>) -> Option<Seat> {
    if s.is_current(p.source) && !s.object(p.source.slot).is_phased_out() {
        s.controller_or_owner(p.source.slot)
    } else {
        s.last_known(p.source).map(|known| known.derived.controller)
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
    /// A static ability of a permanent, which may be one of a card under it.
    Ability(S, ObjectAbility),
}

/// What an effect that applies does to the damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Change {
    /// Prevents all of it without using up a shield.
    PreventAll,
    /// Prevents what the shield can, and its spell deals or offers damage to its target.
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
    PreventEach(u8),
    /// Prevents all but N of it, or of what each token of a stack deals of it.
    PreventAllBut(u8),
    /// Multiplies it by N.
    Multiply(u8),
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
    /// Prevents all of it, and these players, read for the controller of the permanent with the
    /// ability, each mill that many cards ([`prevented`]). With `prevents` unset the damage can't
    /// be prevented, and the cards are milled all the same (see CR 615.12).
    PreventForMill {
        /// Who mills, and how many cards for each damage.
        mills: (Players, u8),
        prevents: bool,
    },
    /// Prevents all of it, and the controller of the permanent with the ability and the player it
    /// would be dealt to each draw half that many cards, rounded down ([`prevented`]). With
    /// `prevents` unset the damage can't be prevented, and the cards are drawn all the same (see
    /// CR 615.12).
    PreventForDraw { prevents: bool },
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
#[allow(
    clippy::too_many_lines,
    reason = "each change to the damage is applied in one match"
)]
fn replaced<L: Layout>(
    game: &mut Game<'_, L>,
    mut p: Damage<L>,
    together: Option<&mut Prevented<L>>,
) -> Result<Damage<L>, Full> {
    let mut own = None;
    let counters = match together {
        Some(together) => together,
        None => own.insert(Prevented::new()),
    };
    let mut applied = L::Queue::<Option<Key<L::Slot>>, MOST>::default();
    while p.amount > L::Count::default() {
        let (s, t, sources) = (game.state(), game.table(), counters.sources());
        let found = candidates(s, t, &p, sources, applied.as_slice())?;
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
            Change::PreventEach(n) => {
                let prevented = u64::from(n).saturating_mul(counters.sources());
                <L::Count as vellum_kernel::Number>::try_from_u64(
                    p.amount.to_u64().saturating_sub(prevented),
                )
                .ok_or_else(Full::here)?
            }
            Change::PreventAllBut(n) => shields::all_but::<L>(p.amount, n, sources)?,
            Change::Multiply(n) => {
                vellum_kernel::Number::checked_mul(p.amount, n.into()).ok_or(Full::here())?
            }
            Change::Plus(n) => {
                // Each token of a stack that still deals damage deals N more.
                let dealing = counters.sources().min(p.amount.to_u64());
                let n = u64::from(n).checked_mul(dealing).ok_or_else(Full::here)?;
                let n =
                    <L::Count as vellum_kernel::Number>::try_from_u64(n).ok_or_else(Full::here)?;
                vellum_kernel::Number::checked_add(p.amount, n).ok_or(Full::here())?
            }
            Change::AtLeast(n) => <L::Count as vellum_kernel::Number>::try_from_i64(i64::from(n))
                .ok_or_else(Full::here)?,
            Change::PreventForCounters { kind, prevents } => {
                if let (Recipient::Permanent(on), Key::Ability(_, ability)) = (p.to, c.key) {
                    counters.add(on, ability, kind, p.amount)?;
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
            Change::PreventForCounter { kind, prevents } => {
                if let Key::Ability(by, ability) = c.key {
                    counters.one(game.state().object_ref(by), ability, kind)?;
                }
                left(prevents)
            }
            Change::PreventForRemoval { removes, prevents } => {
                if let Key::Ability(by, ability) = c.key {
                    counters.remove(game, (by, ability), removes, (p.amount, p.combat))?;
                }
                left(prevents)
            }
            Change::PreventForTrigger { then } => {
                if let Key::Ability(by, ability) = c.key {
                    counters.trigger(game, (by, ability), then, (p.amount, p.combat))?;
                }
                L::Count::default()
            }
            Change::PreventForMill { mills, prevents } => {
                if let Key::Ability(by, ability) = c.key {
                    let s = game.state();
                    let by = (s.object_ref(by), s.controller(by));
                    counters.mill(by, ability, mills, p.amount)?;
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
            Change::RedirectTo { .. } | Change::RedirectToChosen => {
                modifiers::redirect(game, &mut p, c, counters)?;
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
    }
    if let Some(own) = own {
        own.put(game)?;
    }
    Ok(p)
}

/// Applies the consumable shield at `at` in the store to `p`, and returns how much it prevented.
/// What the shield does about it is kept in `counters` until the damage has been dealt, and a
/// reflexive ability that waits for a player's shield triggers.
fn prevented_by_shield<L: Layout>(
    game: &mut Game<'_, L>,
    p: &Damage<L>,
    at: usize,
    counters: &mut Prevented<L>,
) -> Result<L::Count, Full> {
    let shield = (game.state)
        .shields_for(subject(p.to), p.source, p.combat)
        .find(|shield| shield.at == at);
    let prevented = game.state.prevent_with(at, p.amount);
    let Some(shield) = shield else {
        return Ok(prevented);
    };
    counters.prevented_by(game.state(), shield, prevented)?;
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
/// battlefield. `sources` tokens of a stack deal the damage together, or 1.
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    sources: u64,
    applied: &[Option<Key<L::Slot>>],
) -> Result<Candidates<L>, Full> {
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
    if preventable && s.has_prevention_shields() {
        for shield in s.shields_for(subject(p.to), p.source, p.combat) {
            if shields::applies(s, t, p, shield) {
                add(shields::candidate(s, t, shield)?)?;
            }
        }
    }
    if preventable {
        shields::prevented_by_rules(s, t, p, &mut add)?;
    }
    if s.replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Damage))
    {
        modifiers::changed(s, t, p, (preventable, sources), &mut add)?;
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

/// The filter `read` finds in the first prevention instruction of `effect` that has one.
#[expect(
    clippy::too_many_lines,
    reason = "the exhaustive match classifies each effect instruction"
)]
fn prevention_filter(effect: &'static Effect, read: shields::FilterOf) -> Option<&'static Filter> {
    let find = |effect| prevention_filter(effect, read);
    match *effect {
        Effect::PreventDamage {
            ref to,
            from,
            prevention,
            ..
        } => read(to, from, prevention),
        Effect::Sequence(effects) | Effect::OneOf(effects) => effects.iter().find_map(find),
        Effect::Throw(throw) => throw.hit.iter().find_map(find),
        Effect::RollDie(vellum_card::Roll {
            zero_or_less,
            results,
            ..
        }) => zero_or_less
            .iter()
            .chain(results.iter().flat_map(|row| row.effect))
            .find_map(find),
        Effect::Choice(vellum_card::ChoiceEffect::FlipCoinsRange(flips)) => {
            flips.outcomes().into_iter().find_map(find)
        }
        Effect::Choice(vellum_card::ChoiceEffect::FlipPair {
            both_heads,
            both_tails,
        }) => find(both_heads).or_else(|| find(both_tails)),
        Effect::If {
            then, otherwise, ..
        } => find(then).or_else(|| otherwise.and_then(find)),
        Effect::May { effect, .. }
        | Effect::Unless { effect, .. }
        | Effect::UnlessAny { effect, .. }
        | Effect::EachMayPay {
            then_unpaid: effect,
            ..
        }
        | Effect::ForEachPlayer { effect, .. }
        | Effect::ForEachObject { effect, .. }
        | Effect::ForEachColor(effect)
        | Effect::WithSavedCount(_, effect)
        | Effect::ReplaceNextDraw {
            instead: effect, ..
        } => find(effect),
        Effect::Repeat { body, stop, .. } => find(body).or_else(|| stop.action().and_then(find)),
        Effect::Discover { then, .. } => then.and_then(find),
        Effect::Choose { .. }
        | Effect::ChooseCards { .. }
        | Effect::KeepByPowerSacrificeRest { .. }
        | Effect::KeepByTypeSacrificeRest { .. }
        | Effect::SacrificeChosen { .. }
        | Effect::ChooseAtRandom(_)
        | Effect::ChooseRandomUpTo { .. }
        | Effect::ChooseFor(_)
        | Effect::LookAt { .. }
        | Effect::ChooseValue { .. }
        | Effect::Choice(_)
        | Effect::Counter(_)
        | Effect::CounterInto { .. }
        | Effect::CopySpell { .. }
        | Effect::Destroy { .. }
        | Effect::Regenerate(_)
        | Effect::Tap(_)
        | Effect::Untap(_)
        | Effect::SkipNextUntap(_)
        | Effect::Unattach(_)
        | Effect::ExiledInstead { .. }
        | Effect::PhaseOut(_)
        | Effect::PhaseOutUntilThisLeaves(_)
        | Effect::Goad(_)
        | Effect::SetPrepared { .. }
        | Effect::Exile(_)
        | Effect::Airbend(_)
        | Effect::ExileUntilThisLeaves(_)
        | Effect::ExileLinked(_)
        | Effect::Sacrifice(_)
        | Effect::ReturnToHand(_)
        | Effect::PutIntoGraveyard(_)
        | Effect::ReturnToBattlefield(_)
        | Effect::PutOntoBattlefield(_)
        | Effect::PutOntoAttached { .. }
        | Effect::ReturnTransformed { .. }
        | Effect::ReturnTransformedAttached(_)
        | Effect::Transform(_)
        | Effect::Meld(_)
        | Effect::MeldAttacking(_)
        | Effect::Flip(_)
        | Effect::TurnFaceUp(_)
        | Effect::TurnFaceDown(_)
        | Effect::Doors { .. }
        | Effect::Reveal(_)
        | Effect::PutIntoLibrary { .. }
        | Effect::PutBack { .. }
        | Effect::PutAnyOnBottom { .. }
        | Effect::ExchangeZones(_)
        | Effect::Shuffle { .. }
        | Effect::ChangeSpeed { .. }
        | Effect::ShuffleInto { .. }
        | Effect::ShuffleTogether { .. }
        | Effect::Dig { .. }
        | Effect::ExileUntil { .. }
        | Effect::RevealUntil { .. }
        | Effect::RevealUntilCounted { .. }
        | Effect::Fateseal { .. }
        | Effect::Wish { .. }
        | Effect::Bring(_)
        | Effect::Search { .. }
        | Effect::SearchZones { .. }
        | Effect::Draw { .. }
        | Effect::Discard { .. }
        | Effect::DiscardCards(_)
        | Effect::DiscardUpTo { .. }
        | Effect::DiscardAtRandom { .. }
        | Effect::Mill { .. }
        | Effect::Scry { .. }
        | Effect::Surveil { .. }
        | Effect::Explore(_)
        | Effect::Keyword(_)
        | Effect::ManifestDread(_)
        | Effect::Manifest(_)
        | Effect::Amass { .. }
        | Effect::Subgame
        | Effect::FlipCoin(_)
        | Effect::DealDamage { .. }
        | Effect::DealDamageExcess { .. }
        | Effect::DealDamageUnpreventable { .. }
        | Effect::GainLife { .. }
        | Effect::LoseLife { .. }
        | Effect::LoseLifeUnlessEach { .. }
        | Effect::SetLife { .. }
        | Effect::CreateTokens { .. }
        | Effect::CreateSizedTokens(_)
        | Effect::CreateTokensWithCounters(_)
        | Effect::CreateTokensBlocking(_)
        | Effect::CreateCopies { .. }
        | Effect::BecomeCopy { .. }
        | Effect::Mutate(_)
        | Effect::AddCounters { .. }
        | Effect::AddCounterOfChoice { .. }
        | Effect::AddRandomMissingCounter { .. }
        | Effect::Earthbend { .. }
        | Effect::AddPlayerCounters { .. }
        | Effect::DistributeCounters { .. }
        | Effect::DistributeCountersBy { .. }
        | Effect::MayPayAnyLife { .. }
        | Effect::MayPayUpTo { .. }
        | Effect::MayPayAnyTimes { .. }
        | Effect::MayPayBoundedX { .. }
        | Effect::MayPayAnyCounters { .. }
        | Effect::MayPay { .. }
        | Effect::RemoveCounters { .. }
        | Effect::RemovePlayerCounters { .. }
        | Effect::RemoveAllCounters(_)
        | Effect::RemoveAllCountersFrom(_)
        | Effect::DoubleCounters { .. }
        | Effect::MoveCounter { .. }
        | Effect::MoveOneOfEachMissingCounter { .. }
        | Effect::MoveSomeCounters { .. }
        | Effect::PutCountersOf { .. }
        | Effect::AddCountersToBoth { .. }
        | Effect::AddCounterKinds { .. }
        | Effect::PutOneOfEachTriggeredCounterKind(_)
        | Effect::AddCountersUpTo { .. }
        | Effect::EntersWithAdditional { .. }
        | Effect::Monstrosity(_)
        | Effect::Adapt(_)
        | Effect::MarkAbilityUsed
        | Effect::ItBecomes(_)
        | Effect::Proliferate
        | Effect::AddMana { .. }
        | Effect::AddManaOfKind { .. }
        | Effect::AddManaKept { .. }
        | Effect::AddManaKeptRestricted { .. }
        | Effect::AddManaInAnyCombination { .. }
        | Effect::AddRestrictedManaInAnyCombination { .. }
        | Effect::AddManaInAnyCombinationOf(_)
        | Effect::AddManaKeptInColors(_)
        | Effect::AddManaOfOneColor { .. }
        | Effect::AddManaTwoColors(_)
        | Effect::AddProduct { .. }
        | Effect::Modify { .. }
        | Effect::ModifyByChoice(_)
        | Effect::ChangeText { .. }
        | Effect::NoteLifeTotal(_)
        | Effect::ExchangeLife { .. }
        | Effect::ExchangeLifeAndPower { .. }
        | Effect::ExchangeLifeAndToughness { .. }
        | Effect::ExchangeLifeBetween(_)
        | Effect::ExchangeControl(..)
        | Effect::DealDamageSplit { .. }
        | Effect::DamageTargetAndCreatures { .. }
        | Effect::DealDamageFromExcess { .. }
        | Effect::DealDamageFrom { .. }
        | Effect::Fight(..)
        | Effect::DealDamageToThemselves(_)
        | Effect::Attach { .. }
        | Effect::EquipPlaneswalker(_)
        | Effect::ChangeRule { .. }
        | Effect::ReplaceDamage { .. }
        | Effect::ReplaceUntil { .. }
        | Effect::ChangeMana { .. }
        | Effect::GainGraveyardCast { .. }
        | Effect::GrantCardAbility(_)
        | Effect::PermitCast { .. }
        | Effect::PermitCastFreeFor { .. }
        | Effect::MayCast { .. }
        | Effect::MayCastUpTo { .. }
        | Effect::UntapUpTo { .. }
        | Effect::Delay { .. }
        | Effect::GrantTrigger { .. }
        | Effect::Reflexive { .. }
        | Effect::GetEmblem { .. }
        | Effect::WinGame(_)
        | Effect::TakeDesignation { .. }
        | Effect::VentureIntoUndercity { .. }
        | Effect::Venture { .. }
        | Effect::RingTempts(_)
        | Effect::LoseGame(_)
        | Effect::FirstWilling(..)
        | Effect::ControlPlayer(..)
        | Effect::RestartGame { .. }
        | Effect::CumulativeUpkeep
        | Effect::OnStack(_)
        | Effect::EndTurn
        | Effect::AdditionalStep(_)
        | Effect::AdditionalStepPhases(..)
        | Effect::AdditionalPhases { .. }
        | Effect::RollAgain
        | Effect::ExtraTurn(..) => None,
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
    match rule_change::protection_giver(s, t, player, threat, source_controller(s, p)) {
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
