//! Sacrifice ([CR 701.21](https://yawgatog.com/resources/magic-rules/#R70121)).
//!
//! Implements: CR 701.21

use vellum_card::KeepEffect;
use vellum_card::{
    Amount, ChosenKind, DistinctTypes, Effect, Filter, Objects, Players, Prompt, Purpose,
    Regeneration, Seat, Types,
};
use vellum_kernel::chosen::{CARD_TYPES, ChosenValue};
use vellum_kernel::event::Event;
use vellum_kernel::reference::{Permanent, Permanents};

use crate::PlayerSet;
use crate::actions::discard::caused_by;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::{layers, rule_change};
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::Zone;
use crate::zones;

mod party;

/// Sacrifices a permanent ([CR 701.21a](https://yawgatog.com/resources/magic-rules/#R70121a)):
/// "To sacrifice a permanent, its controller moves it from the battlefield directly to its
/// owner's graveyard." One that has left the battlefield since is not sacrificed (see CR 400.7),
/// and neither is one that can't be ([`rule_change::cant_be_sacrificed`]).
#[inline]
pub fn sacrifice<L: Layout>(game: &mut Game<'_, L>, permanent: Permanent<L>) -> Result<(), Full> {
    let Some(permanent) = game.state.permanent(permanent.into()) else {
        return Ok(());
    };
    if rule_change::cant_be_sacrificed(game.state, game.table, permanent.slot()) {
        return Ok(());
    }
    zones::move_to(game, permanent.into(), Zone::Graveyard, Reason::Sacrifice)
}

/// Sacrifices a set of permanents simultaneously (CR 701.21a): one event, so "whenever one
/// or more" abilities see them together. Those that can't be sacrificed stay.
#[inline]
pub fn sacrifice_all<L: Layout>(
    game: &mut Game<'_, L>,
    permanents: Permanents<L>,
) -> Result<(), Full> {
    let permanents = rule_change::sacrificable(game.state, game.table, permanents.slots());
    zones::move_all(game, permanents, Zone::Graveyard, Reason::Sacrifice)
}

/// [`sacrifice_all`] as an instruction of the spell or ability that is resolving, or as a payment
/// made while it does, which causes the sacrifice ([`caused_by`]).
pub(crate) fn sacrifice_all_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Permanents<L>,
) -> Result<(), Full> {
    let you = run.you();
    caused_by(run.game(), you, |game| sacrifice_all(game, permanents))
}

/// Those of `permanents` that the resolving effect can have sacrificed: not one that can't be
/// or that its controller's own triggers can't take ([`Run::sacrificable`]), nor one whose
/// controller the effect can't cause to.
pub(super) fn able<L: Layout>(
    run: &Run<'_, '_, L>,
    permanents: Permanents<L>,
) -> Bitboard<L::Slot> {
    let state = run.state();
    let table = run.scene().t;
    let you = run.you();
    run.sacrificable(permanents.slots()).filter(|slot| {
        !rule_change::cant_cause_sacrifice(state, table, state.controller(slot), you)
    })
}

/// Sacrifices what an instruction chose, and keeps what the rest of the effect may still ask
/// of it ([`Objects::Sacrificed`], see CR 608.2h): its power, toughness, mana value and
/// counters as it was on the battlefield. The outcome is the permanents that left the battlefield.
pub(crate) fn carry_out<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Permanents<L>,
) -> Result<Outcome<L>, Full> {
    let slots = able(run, permanents);
    if slots.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let permanents = run.state().permanents_in(slots);
    run.remember(slots)?;
    let sacrificed = run.sacrificing(slots)?;
    let found = run.with_piles(slots);
    sacrifice_all_by(run, permanents)?;
    let outcome = run.left_the_battlefield(found);
    if let Some(mut sacrificed) = sacrificed {
        // See CR 701.21a: "To sacrifice a permanent, its controller moves it from
        // the battlefield directly to its owner's graveyard." Count permanents that
        // left, even when several cards make up a single permanent.
        let state = run.state();
        let stayed = slots & state.in_zone(Zone::Battlefield);
        sacrificed.count = sacrificed.count.saturating_sub(state.count_objects(stayed));
        sacrificed
            .refs
            .retain(|&(object, _)| !state.is_current(object));
        sacrificed.objects = outcome.objects;
        run.keep_sacrificed(sacrificed);
    }
    Ok(outcome)
}

/// [`Effect::Sacrifice`](vellum_card::Effect::Sacrifice): "Sacrifice [objects]" (CR 701.21a).
/// The outcome is the permanents that left the battlefield.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let permanents = named(run, objects)?;
    if permanents.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    carry_out(run, permanents)
}

/// Whether "sacrifice [objects]" would sacrifice nothing now, so that "you may sacrifice it" has
/// no question to ask (see CR 608.2d): "The player can't choose an option that's illegal or
/// impossible".
#[cold]
#[inline(never)]
pub(crate) fn impossible<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<bool, Full> {
    let permanents = named(run, objects)?;
    Ok(able(run, permanents).is_empty())
}

/// The permanents that "sacrifice [objects]" tells their controllers to sacrifice. A reference to
/// one permanent that "you" are to sacrifice names it only while you control it (CR 701.21a): "A
/// player can't sacrifice something that isn't a permanent, or something that's a permanent they
/// don't control." Any other reference, such as one inside an [`Objects::Matching`], names it
/// whoever controls it.
fn named<L: Layout>(run: &mut Run<'_, '_, L>, objects: Objects) -> Result<Permanents<L>, Full> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let you = run.scene().you();
    if objects == Objects::Granter {
        return Ok(run.state().permanents_in(granters(run, you)));
    }
    let permanents = run.permanents(objects);
    if matches!(
        objects,
        Objects::This | Objects::ChosenPermanent | Objects::AttachedTo | Objects::TriggeredOn
    ) {
        // Its controller may be another player by now, or the Equipment's controller may not be
        // the creature's.
        let yours = (permanents.slots()).filter(|slot| run.state().controller(slot) == you);
        return Ok(run.state().permanents_in(yours));
    }
    Ok(permanents)
}

/// The permanent that granted the ability ([`Objects::Granter`]), if `player` can sacrifice it
/// (see CR 701.21a): "A player can’t sacrifice something that isn’t a permanent, or something
/// that’s a permanent they don’t control". Equipment on a creature of another player is still
/// its own controller's.
fn granters<L: Layout>(run: &Run<'_, '_, L>, player: Seat) -> Bitboard<L::Slot> {
    let state = run.state();
    if rule_change::cant_cause_sacrifice(state, run.scene().t, player, run.you()) {
        return Bitboard::EMPTY;
    }
    let named = run.permanents(Objects::Granter).slots();
    let theirs = named.filter(|slot| state.controller(slot) == player);
    run.sacrificable(theirs)
}

/// "You may sacrifice Sunfire Torch", in an ability that Equipment grants: one question, over
/// the permanent that granted it, and none when `player` can't sacrifice it (see CR 608.2d):
/// "The player can't choose an option that's illegal or impossible".
#[cold]
#[inline(never)]
pub(crate) fn optional_granter<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
) -> Result<Outcome<L>, Stop> {
    let candidates = granters(run, player);
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::Sacrifice).most(1);
    let picked = resolution.described_by(Filter::Any, |resolution| {
        choices::may_pick(game, resolution, player, candidates, prompt)
    })?;
    let Some(slot) = picked else {
        return Ok(Outcome::NOTHING);
    };
    let permanents = run.state().permanents_in([slot].into_iter().collect());
    Ok(carry_out(run, permanents)?)
}

/// The permanent that `player` chooses for "may sacrifice a [permanent]", which is not sacrificed
/// yet, or none when they decline or control none that `filter` accepts ([`optional_one`]).
#[cold]
#[inline(never)]
pub(crate) fn optional_choice<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    filter: Filter,
    other: bool,
) -> Result<Option<L::Slot>, Stop> {
    let candidates = candidates(run, player, filter, other);
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::Sacrifice).most(1);
    // The question names what may be sacrificed: "Sacrifice a creature?".
    resolution.described_by(filter, |resolution| {
        choices::may_pick(game, resolution, player, candidates, prompt)
    })
}

/// "You may sacrifice a [permanent]": `player` may choose one permanent they control that
/// `filter` accepts, and sacrifices it (CR 701.21a). The yes or no and the pick name the same
/// permanents, so the client asks both on one screen, as Arena's "Sacrifice a creature?" over
/// Decline and Submit 0 does. With none to choose there is nothing to ask (see
/// [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "The player can't choose
/// an option that's illegal or impossible". The outcome is the permanent that left the
/// battlefield, or nothing when the player declined.
///
/// Out of line: a game without a card that says this never comes here.
#[cold]
#[inline(never)]
pub(crate) fn optional_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    filter: Filter,
    other: bool,
) -> Result<Outcome<L>, Stop> {
    let able = !candidates(run, player, filter, other).is_empty();
    run.keep_unable(if able {
        PlayerSet::NOBODY
    } else {
        PlayerSet::only(player)
    });
    let Some(slot) = optional_choice(run, player, filter, other)? else {
        return Ok(Outcome::NOTHING);
    };
    let permanents = run.state().permanents_in([slot].into_iter().collect());
    if permanents.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    Ok(carry_out(run, permanents)?)
}

/// Permanents the named player can choose to sacrifice (CR 701.21a), without those that can't be
/// sacrificed ([`rule_change::cant_be_sacrificed`]). With `other`, "another":
/// never the ability's source.
pub(crate) fn candidates<L: Layout>(
    run: &Run<'_, '_, L>,
    player: Seat,
    filter: Filter,
    other: bool,
) -> Bitboard<L::Slot> {
    let state = run.state();
    if rule_change::cant_cause_sacrifice(state, run.scene().t, player, run.you()) {
        return Bitboard::EMPTY;
    }
    let theirs = state
        .in_zone(Zone::Battlefield)
        .filter(|slot| state.controller(slot) == player);
    let theirs = run.sacrificable(theirs);
    let accepted = run.scene().passing(theirs, filter);
    if !other {
        return accepted;
    }
    // "Another creature or an artifact": "another" modifies the first alternative only, so the
    // source stays a candidate where it is accepted by a later one, as an artifact that is
    // also a creature is.
    let source = run.scene().objects(Objects::This) & accepted;
    let kept = if let Filter::AnyOf([_, rest @ ..]) = filter
        && !rest.is_empty()
    {
        run.scene().passing(source, Filter::AnyOf(rest))
    } else {
        Bitboard::EMPTY
    };
    (accepted & !source) | kept
}

/// [`Effect::SacrificeChosen`](vellum_card::Effect::SacrificeChosen): "[Players] sacrifices
/// [count] [permanents] of their choice", as annihilator's "defending player sacrifices N
/// permanents" (see [CR 702.86a](https://yawgatog.com/resources/magic-rules/#R70286a)). Each
/// player, in turn order, chooses that many permanents they control that the filter accepts, in
/// one prompt whose count falls with each pick; one who controls no more than that many is not
/// asked, and sacrifices all of them. A player can sacrifice only a permanent they control
/// (CR 701.21a): "A player can't sacrifice something that isn't a permanent, or something
/// that's a permanent they don't control." Then every chosen permanent is sacrificed at once
/// (see [CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)): "the active player ...
/// makes any choices required, then the next player in turn order ... Then the actions happen
/// simultaneously." The count is each player's own ([`Run::count_for`]), read before any of them
/// sacrifices. Those who control nothing to sacrifice are kept for "each opponent who can't"
/// ([`Players::Unable`]). The outcome is the permanents that left the battlefield.
///
/// Out of line: a game without a card that says this never comes here.
#[cold]
#[inline(never)]
pub(crate) fn chosen_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    filter: Filter,
    count: Amount,
    distinct_types: Types,
    other: bool,
) -> Result<Outcome<L>, Stop> {
    let mut chosen = Bitboard::EMPTY;
    let mut unable = PlayerSet::NOBODY;
    for player in run.in_turn_order(players) {
        let count = run.count_for(player, count)?;
        if count == 0 {
            continue;
        }
        let mut candidates = candidates(run, player, filter, other);
        if candidates.is_empty() {
            unable.insert(player);
            continue;
        }
        if !distinct_types.is_empty() {
            chosen |= choose_by_type(run, player, candidates, distinct_types, count)?;
            continue;
        }
        if run.state().count_objects(candidates) <= u64::from(count) {
            chosen |= candidates;
            continue;
        }
        let (game, resolution) = run.resolving();
        let mut theirs = Bitboard::EMPTY;
        while theirs.count() < count {
            let left = u16::try_from(count - theirs.count()).unwrap_or(u16::MAX);
            let prompt = Prompt::new(Purpose::Sacrifice).most(left);
            // The question names what is sacrificed: "Sacrifice an artifact or creature."
            let slot = resolution.described_by(filter, |resolution| {
                choices::pick(game, resolution, player, candidates, prompt)
            })?;
            // See CR 701.21a: "To sacrifice a permanent, its controller moves it from
            // the battlefield directly to its owner's graveyard." Each pick names one
            // permanent. The other tokens in its stack remain eligible.
            let picked = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
            if picked == slot {
                candidates.remove(slot);
            }
            theirs.insert(picked);
        }
        chosen |= theirs;
    }
    run.keep_unable(unable);
    let permanents = run.state().permanents_in(chosen);
    if permanents.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    Ok(carry_out(run, permanents)?)
}

/// [`ChoiceEffect::SacrificeInChosenOrder`](vellum_card::ChoiceEffect::SacrificeInChosenOrder):
/// the controller orders the card types of `filters` (see [CR 608.2d]), then for the nth type each player, in turn
/// order, chooses n permanents of it, which are sacrificed at once (see CR 101.4 and CR 701.21a)
/// before anyone chooses for the next type. The outcome is every permanent that left the
/// battlefield.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(crate) fn in_chosen_order<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    filters: &'static [Filter],
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let mut left = filters.iter().fold(Types::NONE, |all, filter| {
        if let Filter::Types(one) = filter {
            all.union(*one)
        } else {
            all
        }
    });
    let mut order = Vec::new();
    while left.0.count_ones() > 1 {
        let (game, resolution) = run.resolving();
        let value = choices::catalog_among(
            game,
            resolution,
            you,
            ChosenKind::CardType,
            Prompt::new(Purpose::CardType),
            Bitboard::EMPTY,
            |n| left.intersects(CARD_TYPES[usize::from(n)].0),
        )?;
        let ChosenValue::CardType(n) = value else {
            unreachable!("a card type was asked for");
        };
        game.sink.note(Event::ValueChosen { player: you, value });
        let chosen = CARD_TYPES[usize::from(n)].0;
        order.push(chosen);
        left = Types(left.0 & !chosen.0);
    }
    order.push(left);
    let mut together = Outcome::NOTHING;
    for (nth, card_type) in (1u8..).zip(order) {
        // The ability's own filter, so that the question names the type it takes.
        let filter = (filters.iter().copied())
            .find(|&filter| filter == Filter::Types(card_type))
            .unwrap_or(Filter::Any);
        let count = Amount::Fixed(nth);
        let sacrificed = chosen_instruction(run, players, filter, count, Types::NONE, false)?;
        together = together.with(sacrificed)?;
    }
    Ok(together)
}

/// [`ChoiceEffect::SacrificeByFilters`](vellum_card::ChoiceEffect::SacrificeByFilters): each
/// player, in turn order, chooses one permanent they control for each filter, no permanent for
/// two, as many filters as can be met (see CR 701.21a). All are then sacrificed at once. The
/// outcome is the permanents that left the battlefield.
///
/// Out of line: a game without a card that says this never comes here.
#[cold]
#[inline(never)]
pub(crate) fn by_filters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    filters: &'static [Filter],
) -> Result<Outcome<L>, Stop> {
    let mut chosen = Bitboard::EMPTY;
    let mut unable = PlayerSet::NOBODY;
    for player in run.in_turn_order(players) {
        let mut sets: Vec<Bitboard<L::Slot>> = filters
            .iter()
            .map(|&filter| candidates(run, player, filter, false))
            .collect();
        if sets.iter().all(|set| set.is_empty()) {
            unable.insert(player);
            continue;
        }
        for (i, &filter) in filters.iter().enumerate() {
            let state = run.state();
            let most = most_met(state, &sets[i..], None);
            let rest = &sets[i + 1..];
            // Those this filter can take and still leave as many of the others met.
            let offered = sets[i].filter(|slot| most_met(state, rest, Some(slot)) + 1 == most);
            let Some(first) = offered.sorted(|slot| slot).into_iter().next() else {
                continue;
            };
            let slot = if state.count_objects(offered) == 1 {
                first
            } else {
                let (game, resolution) = run.resolving();
                let prompt = Prompt::new(Purpose::Sacrifice).most(1);
                resolution.described_by(filter, |resolution| {
                    choices::pick(game, resolution, player, offered, prompt)
                })?
            };
            let (game, _) = run.resolving();
            // One token of a stack is one permanent, and the others remain eligible.
            let picked = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
            if picked == slot {
                for set in &mut sets {
                    set.remove(slot);
                }
            }
            chosen.insert(picked);
        }
    }
    run.keep_unable(unable);
    let permanents = run.state().permanents_in(chosen);
    if permanents.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    Ok(carry_out(run, permanents)?)
}

/// How many of `sets` can be met at once with no permanent meeting two, once one permanent of
/// `taken` is used: the least, over every group of the sets, of the sets outside the group and
/// the permanents in it (Hall's theorem). Each token of a stack counts.
#[cold]
fn most_met<L: Layout>(
    state: &crate::state::State<L>,
    sets: &[Bitboard<L::Slot>],
    taken: Option<L::Slot>,
) -> u64 {
    let n = sets.len() as u64;
    (0..1_u32 << sets.len()).fold(n, |least, group| {
        let mut union = Bitboard::EMPTY;
        let mut inside = 0;
        for (i, &set) in sets.iter().enumerate() {
            if group & (1 << i) != 0 {
                union |= set;
                inside += 1;
            }
        }
        let used = u64::from(taken.is_some_and(|slot| union.contains(slot)));
        least.min((n - inside).saturating_add(state.count_objects(union) - used))
    })
}

/// Selects the largest payable number of distinct types before moving any permanents.
/// A permanent may satisfy any one of its types (see [CR 205.2b]): "Some objects have more
/// than one card type (for example, an artifact creature)."
///
/// [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b
#[cold]
#[inline(never)]
fn choose_by_type<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    mut candidates: Bitboard<L::Slot>,
    types: Types,
    count: u32,
) -> Result<Bitboard<L::Slot>, Stop> {
    let (game, resolution) = run.resolving();
    let eligible = |game: &Game<'_, L>, slot| Types(game.state.types(game.table, slot).0 & types.0);
    candidates = candidates.filter(|slot| !eligible(game, slot).is_empty());
    let (_, most) = candidates.fold(
        (DistinctTypes::default(), 0),
        |(mut matching, mut total), slot| {
            let card_types = eligible(game, slot);
            let copies = game.state.multiplicity(slot).min(u64::from(count));
            for _ in 0..copies {
                if total >= count || !matching.try_add(card_types) {
                    break;
                }
                total += 1;
            }
            (matching, total)
        },
    );
    if game.state.count_objects(candidates) == u64::from(most) {
        return Ok(candidates);
    }
    let mut matching = DistinctTypes::default();
    let mut chosen = Bitboard::EMPTY;
    for left in (1..=most).rev() {
        let offered = candidates.filter(|slot| matching.accepts(eligible(game, slot)));
        let prompt = Prompt::new(Purpose::Sacrifice).most(u16::try_from(left).unwrap_or(u16::MAX));
        let slot = choices::pick(game, resolution, player, offered, prompt)?;
        let added = matching.try_add(eligible(game, slot));
        debug_assert!(
            added,
            "an offered permanent satisfies one of the remaining types"
        );
        let picked = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
        if picked == slot {
            candidates.remove(slot);
        }
        chosen.insert(picked);
    }
    Ok(chosen)
}

/// The "keep these, then sacrifice the rest" instructions, each a bound on what [`keep_from`]
/// lets a player keep: total power, a number at most, a number exactly, or one for each card type.
#[cold]
#[inline(never)]
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "the caller's arm names the keep instructions"
)]
pub(crate) fn keep<L: Layout>(run: &mut Run<'_, '_, L>, keep: Effect) -> Result<Outcome<L>, Stop> {
    match keep {
        Effect::Keep(KeepEffect::ByPower {
            players,
            among,
            limit,
        }) => keep_from(
            run,
            players,
            (among, among),
            (&[], false),
            Some(KeepLimit::Power(limit)),
        ),
        Effect::Keep(KeepEffect::UpTo {
            player,
            filter,
            count,
        }) => keep_from(
            run,
            player,
            (filter, filter),
            (&[], false),
            Some(KeepLimit::Count(count)),
        ),
        Effect::Keep(KeepEffect::Exactly {
            players,
            among,
            count,
        }) => keep_from(
            run,
            players,
            (among, among),
            (&[], false),
            Some(KeepLimit::Exactly(u32::from(count))),
        ),
        Effect::Keep(KeepEffect::ByType {
            players,
            among,
            types,
            chosen_by_you,
        }) => keep_from(run, players, (among, among), (types, chosen_by_you), None),
        Effect::Keep(KeepEffect::DestroyRestByType {
            players,
            among,
            types,
            chosen_by_you,
        }) => keep_or_else(
            run,
            players,
            (among, among),
            (types, chosen_by_you),
            None,
            true,
        ),
        _ => unreachable!("only the keep instructions come here"),
    }
}

/// What bounds the permanents a player keeps, when no card types do.
#[derive(Clone, Copy)]
pub(crate) enum KeepLimit {
    /// Total power this much or less.
    Power(u8),
    /// This many permanents or fewer.
    Count(u8),
    /// This many permanents, or all of them if there are fewer.
    Exactly(u32),
    /// A party ([`party::keep`]).
    Party,
}

/// Each player chooses in turn order from those of their permanents `choose_from` accepts, then
/// sacrifices every unchosen permanent `among` accepts, simultaneously (see [CR 101.4]): "the
/// active player ... makes any choices required, then the next player in turn order ... Then the actions happen simultaneously."
/// One permanent can qualify for several categories (see [CR 205.2b]): "Such objects satisfy
/// the criteria for any effect that applies to any of their card types."
/// As for any sacrifice (CR 701.21a), "A player can't sacrifice something that isn't a
/// permanent, or something that's a permanent they don't control."
/// With `chosen_by_you`, the effect's controller makes each player's choices instead, in the
/// same order (see [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "the
/// player announces these while applying the effect."
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b
#[cold]
#[inline(never)]
pub(crate) fn keep_from<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    pools: (Filter, Filter),
    types: (&[Types], bool),
    limit: Option<KeepLimit>,
) -> Result<Outcome<L>, Stop> {
    keep_or_else(run, players, pools, types, limit, false)
}

/// [`keep_from`], or with `destroy` set, the same choices followed by destroying the rest
/// (see [CR 701.8a](https://yawgatog.com/resources/magic-rules/#R7018a)). Destroying is not
/// sacrificing, so what stops a sacrifice does not stop it.
fn keep_or_else<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    (choose_from, among): (Filter, Filter),
    (types, chosen_by_you): (&[Types], bool),
    limit: Option<KeepLimit>,
    destroy: bool,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let mut to_sacrifice = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        if !destroy
            && rule_change::cant_cause_sacrifice(run.state(), run.scene().t, player, run.you())
        {
            continue;
        }
        let ours = run
            .state()
            .in_zone(Zone::Battlefield)
            .filter(|slot| run.state().controller(slot) == player);
        // Both are read before any pick. A token a pick splits from its stack is kept.
        let mut pool = run.scene().passing(ours, choose_from);
        let sacrificeable = run.scene().passing(ours, among);
        let chooser = if chosen_by_you { run.you() } else { player };
        let mut keep = match limit {
            Some(KeepLimit::Party) => party::keep(run, player, pool)?,
            _ => Bitboard::EMPTY,
        };
        let (game, resolution) = run.resolving();
        match limit {
            Some(KeepLimit::Power(max)) => {
                keep = keep_by_power(game, resolution, player, pool, max)?;
            }
            Some(KeepLimit::Count(count)) => {
                keep = keep_up_to(game, resolution, player, pool, count)?;
            }
            Some(KeepLimit::Exactly(count)) => {
                keep = keep_exactly(game, resolution, player, pool, count)?;
            }
            Some(KeepLimit::Party) | None => {}
        }
        for &category in types {
            let candidates =
                pool.filter(|slot| game.state.types(game.table, slot).intersects(category));
            if !candidates.is_empty() {
                let prompt = Prompt::new(Purpose::KeepByType).count(category.0).most(1);
                let offered = crate::engine::collapse(game.state, candidates & keep)
                    | crate::engine::collapse(game.state, candidates & !keep);
                let kept = choices::pick_prepared(
                    game,
                    resolution,
                    chooser,
                    offered,
                    prompt,
                    Bitboard::EMPTY,
                )?;
                // Picking one token out of a stack can allocate a slot for it.
                pool.insert(kept);
                keep.insert(kept);
            }
        }
        to_sacrifice |= sacrificeable & !keep;
    }
    let permanents = run.state().permanents_in(to_sacrifice);
    if permanents.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    if destroy {
        let regeneration = Regeneration::Allowed;
        return Ok(crate::actions::destroy::destroy_these(
            run,
            permanents,
            regeneration,
        )?);
    }
    Ok(carry_out(run, permanents)?)
}

/// "Chooses up to [count]" (see CR 107.1c): "If a rule or ability instructs a player to choose
/// 'any number,' that player may choose any positive number or zero". Each pick may be the
/// last, so the player may keep fewer than `count`, or none.
#[cold]
#[inline(never)]
pub(crate) fn keep_up_to<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut crate::resolution::Resolution<'_, L>,
    player: Seat,
    pool: Bitboard<L::Slot>,
    count: u8,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut chosen = Bitboard::EMPTY;
    while chosen.count() < u32::from(count) {
        let offered = pool & !chosen;
        if offered.is_empty() {
            break;
        }
        let left = u16::try_from(u32::from(count) - chosen.count()).unwrap_or(u16::MAX);
        let prompt = Prompt::new(Purpose::KeepUpTo)
            .count(u16::from(count))
            .most(left);
        let Some(slot) = choices::pick_or_end(game, resolution, player, offered, prompt)? else {
            break;
        };
        chosen.insert(slot);
    }
    Ok(chosen)
}

/// "Chooses three permanents they control": all of `pool` with nothing asked when it holds no more
/// than `count` permanents, each token of a stack one of them, and otherwise one pick for each.
#[cold]
#[inline(never)]
pub(crate) fn keep_exactly<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut crate::resolution::Resolution<'_, L>,
    player: Seat,
    pool: Bitboard<L::Slot>,
    count: u32,
) -> Result<Bitboard<L::Slot>, Stop> {
    if game.state.count_objects(pool) <= u64::from(count) {
        return Ok(pool);
    }
    let mut kept = Bitboard::EMPTY;
    for left in (1..=count).rev() {
        let prompt = Prompt::new(Purpose::KeepExactly)
            .count(u16::try_from(count).unwrap_or(u16::MAX))
            .most(u16::try_from(left).unwrap_or(u16::MAX));
        let offered = pool & !kept;
        kept.insert(choices::pick(game, resolution, player, offered, prompt)?);
    }
    Ok(kept)
}

/// Any number includes zero (see CR 107.1c): "any positive number or zero."
/// A negative power counts toward the total (see CR 107.1b): "If a calculation
/// or comparison needs to use a negative value, it does so." A pick above the
/// limit must leave enough negative power to finish, and cannot end the run.
#[cold]
fn keep_by_power<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut crate::resolution::Resolution<'_, L>,
    player: Seat,
    pool: Bitboard<L::Slot>,
    max: u8,
) -> Result<Bitboard<L::Slot>, Stop> {
    use vellum_kernel::Number as _;
    let mut chosen = Bitboard::EMPTY;
    let mut total = 0_i128;
    let limit = i128::from(max);
    loop {
        let left = pool & !chosen;
        let power = |slot| i128::from(game.state.power(game.table, slot).to_i64());
        let minimum = left.fold(total, |sum, slot| {
            sum.saturating_add(power(slot).min(0) * i128::from(game.state.multiplicity(slot)))
        });
        let offered = left.filter(|slot| minimum + power(slot).max(0) <= limit);
        if offered.is_empty() {
            break;
        }
        let most = u16::try_from(game.state.count_objects(offered)).unwrap_or(u16::MAX);
        let prompt = Prompt::new(Purpose::KeepByPower)
            .count(u16::from(max))
            .most(most);
        let slot = if total > limit {
            choices::pick(game, resolution, player, offered, prompt.most(1))?
        } else {
            let Some(slot) = choices::pick_or_end(game, resolution, player, offered, prompt)?
            else {
                break;
            };
            slot
        };
        total += i128::from(game.state.power(game.table, slot).to_i64());
        chosen.insert(slot);
    }
    Ok(chosen)
}
