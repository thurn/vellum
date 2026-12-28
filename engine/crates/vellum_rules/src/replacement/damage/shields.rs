//! Whether a prevention shield applies to damage that would be dealt: its source and recipient
//! read through the filters of the instruction that made the shield.
//!
//! Implements: none. Matches shields under the rules its parent module declares.

use vellum_card::{
    ColorWords, Filter, Governed, Objects, Players, Prevention, Recipients, Replaced, Replacement,
    Rewrite, Words,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::filter::Evaluate as _;

use super::modifiers::{accepts, accepts_source_x};
use super::{
    Candidate, Change, Damage, Key, Recipient, accepts_source, affected, body_of, shield_follows,
};
use crate::card::Effect;
use crate::continuous::rule_change;
use crate::departed::departed_matches;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{
    FilterAt, LinkedRider, ObjectRef, PlayerRider, RuleKind, ShieldAt, ShieldFilter, ShieldFollow,
    ShieldScope, State, Zone, ZoneKey,
};
use crate::table::GameTable;

/// What the player a shield is on controls.
const YOURS: Filter = Filter::Whose(&Players::You);

/// Whether `shield` applies to `p`: a shield against any source does, and one for a chosen
/// source does to damage from that object while it still passes the filter it was chosen
/// with ([CR 615.9]): "When the source would deal damage, the shield rechecks the source's
/// properties. If the properties no longer match, the damage isn't prevented or replaced and
/// the shield isn't used up." The filter is read for the affected player. A chosen permanent that
/// was sacrificed to deal its damage is still the source of it, and its properties are those it
/// last had on the battlefield (see CR 608.2h).
///
/// [CR 615.9]: https://yawgatog.com/resources/magic-rules/#R6159
pub(super) fn applies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    shield: ShieldAt<L>,
) -> bool {
    if shield.shield.scope == ShieldScope::ToYours
        && !shield.player.is_some_and(|you| protects(s, you, p.to))
    {
        return false;
    }
    // A shield outlives the object that made it, so its filter is read through the color
    // words it kept.
    match shield.shield.filter {
        ShieldFilter::Any
        | ShieldFilter::Then(_)
        | ShieldFilter::Follows(ShieldFollow::Counters { .. } | ShieldFollow::GainLifeBy(_))
        | ShieldFilter::DealsTo(_)
        | ShieldFilter::DealsToPlayer(_) => true,
        ShieldFilter::Linked(link) if let Some(filter) = other_than(t, shield.source, link) => {
            // "Creatures other than target creature" (see CR 611.2c).
            shield.player.is_some_and(|you| {
                p.source != link.target()
                    && shield.shield.scope.matches(false, true, p.combat)
                    && dealt_by(s, t, p.source, filter, you, &Words::NONE)
            })
        }
        ShieldFilter::Linked(_) => {
            // See CR 611.2c. Both controllers are read anew for every damage event.
            // The card check requires the source filter "you don't control".
            shield.player.is_some_and(|you| {
                protects(s, you, p.to) && super::source_controller(s, p.source) != Some(you)
            })
        }
        ShieldFilter::Source(chosen) => {
            let words = Words::of_color_changes(chosen.filter().colors);
            chosen.object() == p.source
                && filter_at::<L>(t, shield.source, chosen.filter(), source_filter).is_none_or(
                    |filter| accepts_source(s, t, *filter, p.source, affected(s, p.to), &words),
                )
        }
        ShieldFilter::FromObject(source) => p.source == source,
        ShieldFilter::DealsBack(rider) => p.source == rider.source,
        ShieldFilter::ByObject(rider) => p.source == rider.target(),
        ShieldFilter::SourceDealsTo(rider) => p.source == rider.source(),
        ShieldFilter::SourceDealsToPlayer(rider) => p.source == rider.source(),
        ShieldFilter::SourceOfColors(object, colors) => {
            let shared = Filter::Colors(colors);
            object == p.source
                && accepts_source(s, t, shared, p.source, affected(s, p.to), &Words::NONE)
        }
        ShieldFilter::OfColor(color) => {
            let of_color = Filter::ColorWords(ColorWords::new(color));
            accepts_source(s, t, of_color, p.source, affected(s, p.to), &Words::NONE)
        }
        ShieldFilter::OfCreatureType(kind) => {
            // A creature that was sacrificed to deal its damage is read as it last was. "A creature"
            // is a permanent (see CR 109.2), so a creature spell or card is none.
            let on_battlefield = s.permanent(p.source).is_some()
                || (s.last_known(p.source))
                    .is_some_and(vellum_kernel::last_known::LastKnown::was_permanent);
            let x = ChosenValue::<L>::CreatureType(kind).x();
            on_battlefield
                && accepts_source_x(
                    s,
                    t,
                    Filter::CREATURE_OF_THE_CHOSEN_TYPE,
                    p.source,
                    affected(s, p.to),
                    &Words::NONE,
                    x,
                )
        }
        ShieldFilter::Permanents(at) | ShieldFilter::Follows(ShieldFollow::GainLife(at)) => {
            covers_group(s, t, p, shield, at, None)
        }
        ShieldFilter::OtherPermanents(but) => {
            covers_group(s, t, p, shield, but.filter(), Some(but.object()))
        }
        ShieldFilter::Sources(at) => {
            let Some(from) = filter_at::<L>(t, shield.source, at, source_filter) else {
                return false;
            };
            // A shield on a permanent follows that object whoever controls it. The card check
            // lets its filter read no "you".
            let you = shield.player.unwrap_or_else(|| affected(s, p.to));
            covers_source(
                s,
                t,
                p.source,
                (shield.source, at),
                from,
                you,
                &Words::of_color_changes(at.colors),
            )
        }
    }
}

/// Whether `shield`, which is about the permanents a filter accepts as damage would be dealt, covers
/// `p`. The filter is written `at` the instruction that made the shield. `but` is the one object
/// that "other creatures" leaves out, as it was when the shield began.
fn covers_group<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    shield: ShieldAt<L>,
    at: FilterAt,
    but: Option<ObjectRef<L>>,
) -> bool {
    let (Some(you), Some(filter)) = (
        shield.player,
        filter_at::<L>(t, shield.source, at, permanent_filter),
    ) else {
        return false;
    };
    let words = Words::of_color_changes(at.colors);
    // "Creatures target opponent controls": the shield is on that player, who must control
    // the permanent now. Otherwise the filter alone says whose permanents it covers.
    let anyones = filter_at::<L>(t, shield.source, at, named_players_filter).is_none();
    let accepts = |r: ObjectRef<L>| {
        but != Some(r)
            && s.permanent(r).is_some()
            && filter.matches(s, t, r.slot, you, &words)
            && (anyones || s.controller(r.slot) == you)
    };
    let to = matches!(p.to, Recipient::Permanent(r) if accepts(r));
    let by = but != Some(p.source)
        && dealt_by(s, t, p.source, filter, you, &words)
        && (anyones || dealt_by(s, t, p.source, &YOURS, you, &words));
    (shield.shield.scope).matches(to, by, p.combat)
        && filter_at::<L>(t, shield.source, at, source_filter).is_none_or(|from| {
            covers_source(s, t, p.source, (shield.source, at), from, you, &words)
        })
}

/// Whether `to` is the player `you` or a permanent they control now: what a shield for "you and/or
/// permanents you control" is about, a permanent that arrived after it began included (see
/// CR 611.2c).
fn protects<L: Layout>(s: &State<L>, you: Seat, to: Recipient<L>) -> bool {
    match to {
        Recipient::Player(player) => player == you,
        Recipient::Permanent(object) => {
            s.permanent(object).is_some() && s.controller(object.slot) == you
        }
    }
}

/// Whether a shield with no source chosen, which the instruction `written` made, covers damage
/// from `source`: any source `from` accepts where the instruction says "sources"
/// ([`Prevention::AllFromAnySource`]), whatever zone it is in, and only a permanent otherwise
/// ([`dealt_by`]). A permanent that has left is read as it last existed on the battlefield (see
/// CR 608.2h). A card that was elsewhere is read where it is now unless the game kept a row of it.
#[cold]
#[inline(never)]
fn covers_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    (card, at): (L::Card, FilterAt),
    from: &Filter,
    you: Seat,
    words: &Words,
) -> bool {
    if filter_at::<L>(t, card, at, any_source_filter).is_some() {
        accepts_source(s, t, *from, source, you, words)
    } else {
        dealt_by(s, t, source, from, you, words)
    }
}

/// Whether the source of damage is a permanent `from` accepts, with nothing chosen
/// ([`vellum_card::Prevention::AllFromSources`]). "By creatures" is said of permanents (see
/// CR 109.2), so a creature spell or a creature card in a graveyard is none. A source that has
/// left the battlefield is read as it last existed there (see CR 608.2h), which a game with such
/// a shield keeps ([`crate::table::Capability::ShieldsReadSource`]).
#[cold]
#[inline(never)]
fn dealt_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    from: &Filter,
    you: Seat,
    words: &Words,
) -> bool {
    if s.permanent(source).is_some() {
        return from.matches(s, t, source.slot, you, words);
    }
    s.last_known(source).is_some_and(|row| {
        row.was_permanent() && departed_matches(s, t, *from, (source.slot, row), you, words)
    })
}

/// Reads a filter of a prevention instruction from its `to`, its `from` and how much it prevents.
pub(super) type FilterOf =
    fn(&'static Recipients, Option<&'static Filter>, Prevention) -> Option<&'static Filter>;

/// The `from` of a prevention instruction, by which the source of its shield is chosen, or which
/// each source of damage must pass.
fn source_filter(
    _: &'static Recipients,
    from: Option<&'static Filter>,
    _: Prevention,
) -> Option<&'static Filter> {
    from
}

/// The `from` of a prevention instruction that any source of damage may pass, not permanents alone.
fn any_source_filter(
    _: &'static Recipients,
    from: Option<&'static Filter>,
    prevention: Prevention,
) -> Option<&'static Filter> {
    from.filter(|_| prevention == Prevention::AllFromAnySource)
}

/// The permanents a prevention instruction covers, "other creatures" read as "creatures": the shield
/// itself keeps the object left out ([`ShieldFilter::OtherPermanents`]).
fn group(to: &'static Recipients) -> Option<&'static Objects> {
    let (Recipients::Permanents(objects) | Recipients::Both(_, objects)) = to else {
        return None;
    };
    Some(if let Objects::Other(of) = objects {
        of
    } else {
        objects
    })
}

/// The filter of the permanents a prevention instruction covers.
fn permanent_filter(
    to: &'static Recipients,
    _: Option<&'static Filter>,
    _: Prevention,
) -> Option<&'static Filter> {
    if let Some(Objects::All { filter, .. } | Objects::InZoneOf { filter, .. }) = group(to) {
        Some(filter)
    } else {
        None
    }
}

/// The filter of the permanents a prevention instruction covers, if it names the players who
/// control them apart from the filter: "creatures target opponent controls".
fn named_players_filter(
    to: &'static Recipients,
    _: Option<&'static Filter>,
    _: Prevention,
) -> Option<&'static Filter> {
    if let Some(Objects::InZoneOf { filter, .. }) = group(to) {
        Some(filter)
    } else {
        None
    }
}

/// The two halves of "creatures other than target creature", as a prevention instruction on
/// damage that permanents would deal says it: those the first filter accepts, but not the one
/// target the second names. The target can't be read once the spell has left the stack, so such a
/// shield keeps it as it begins.
pub(crate) fn but_one(to: Recipients) -> Option<(&'static Filter, Objects)> {
    if let Recipients::Permanents(Objects::All {
        filter: Filter::All([base, Filter::Not(Filter::OneOf(excluded))]),
        ..
    }) = to
        && matches!(excluded, Objects::Target(_))
    {
        Some((base, **excluded))
    } else {
        None
    }
}

/// The filter of the permanents whose damage `link`'s shield prevents, but for the one it
/// keeps, where its instruction says "other than" ([`but_one`]).
pub(super) fn other_than<L: Layout>(
    t: &GameTable,
    card: L::Card,
    link: LinkedRider<L>,
) -> Option<&'static Filter> {
    let ability = Some(vellum_card::FaceAbility::Own(link.ability));
    prevention_filter(body_of(t, card, link.face, ability)?, |to, _, _| {
        but_one(*to).map(|(base, _)| base)
    })
}

/// The filter of a shield of the card `card`, which `read` finds in the prevention
/// instruction of the ability that made it.
fn filter_at<L: Layout>(
    t: &GameTable,
    card: L::Card,
    at: FilterAt,
    read: FilterOf,
) -> Option<&'static Filter> {
    prevention_filter(body_of(t, card, at.face, at.ability)?, read)
}

/// The spell that deals damage because of what `shield` prevents, while its card is in a public
/// zone for the player who chooses an order to be shown.
pub(super) fn dealing_card<L: Layout>(s: &State<L>, shield: &ShieldAt<L>) -> Option<L::Slot> {
    let (spell, _) = shield.shield.filter.dealing()?;
    card_of(s, shield, spell)
}

/// The card of `shield`'s `spell`, while it is in a public zone.
fn card_of<L: Layout>(s: &State<L>, shield: &ShieldAt<L>, spell: ObjectRef<L>) -> Option<L::Slot> {
    (matches!(
        s.object(spell.slot).zone(),
        crate::state::Zone::Graveyard | crate::state::Zone::Exile
    ) && s.card_behind(spell.slot) == Some(shield.source))
    .then_some(spell.slot)
}

/// `shield` as [`super::Prevented`] reads what it does about the damage it prevents. A shield against a
/// chosen source has no room for which ability of its spell deals the damage, so that ability is
/// found on the card here, and the shield is read as one that keeps it
/// ([`vellum_card::CardDef::deals_prevented`]).
pub(super) fn with_rider<L: Layout>(t: &GameTable, mut shield: ShieldAt<L>) -> ShieldAt<L> {
    let rider = || {
        (t.def(shield.source).deals_prevented())
            .expect("the card check asks for the one ability that deals the damage")
    };
    let filter = match shield.shield.filter {
        ShieldFilter::SourceDealsTo(to) => {
            let (face, ability) = rider();
            ShieldFilter::DealsTo(LinkedRider::new(to.spell(), to.target(), face, ability))
        }
        ShieldFilter::SourceDealsToPlayer(to) => {
            if let Some((face, ability)) = t.def(shield.source).deals_prevented() {
                ShieldFilter::DealsToPlayer(PlayerRider {
                    spell: to.spell(),
                    player: to.player,
                    face,
                    ability,
                })
            } else {
                let (face, ability) = (t.def(shield.source).gains_prevented())
                    .expect("the card check asks for the one ability that gains or deals");
                ShieldFilter::Then(crate::state::ShieldRider {
                    by: Some(to.spell()),
                    face,
                    ability,
                    you: to.player,
                })
            }
        }
        filter @ (ShieldFilter::Any
        | ShieldFilter::Source(_)
        | ShieldFilter::SourceOfColors(..)
        | ShieldFilter::FromObject(_)
        | ShieldFilter::Permanents(_)
        | ShieldFilter::OtherPermanents(_)
        | ShieldFilter::Sources(_)
        | ShieldFilter::OfColor(_)
        | ShieldFilter::OfCreatureType(_)
        | ShieldFilter::Follows(_)
        | ShieldFilter::Then(_)
        | ShieldFilter::Linked(_)
        | ShieldFilter::DealsTo(_)
        | ShieldFilter::DealsToPlayer(_)
        | ShieldFilter::ByObject(_)
        | ShieldFilter::DealsBack(_)) => filter,
    };
    shield.shield.filter = filter;
    shield
}

/// A shield whose spell deals damage is shown by the permanent dealt it, or by the spell's card
/// where that is a player, and so is one that gives its player life or puts counters. Two copies with different recipients must be distinguishable when the
/// affected player chooses which applies first.
pub(super) fn candidate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    shield: ShieldAt<L>,
) -> Result<Candidate<L::Slot>, crate::fixed::Full> {
    use super::Key;
    use crate::state::ShieldLimit;
    let (change, shown) = match shield.shield.filter {
        ShieldFilter::Linked(link) | ShieldFilter::DealsTo(link)
            if s.permanent(link.target()).is_some()
                && other_than(t, shield.source, link).is_none() =>
        {
            (Change::PreventLinked, Some(link.target().slot))
        }
        ShieldFilter::SourceDealsTo(rider) if s.permanent(rider.target()).is_some() => {
            (Change::PreventLinked, Some(rider.target().slot))
        }
        ShieldFilter::DealsToPlayer(_)
        | ShieldFilter::SourceDealsToPlayer(_)
        | ShieldFilter::DealsBack(_) => (Change::PreventLinked, dealing_card(s, &shield)),
        ShieldFilter::ByObject(rider) => {
            (Change::PreventLinked, card_of(s, &shield, rider.spell()))
        }
        // "For each 1 damage prevented this way, put a +1/+1 counter on that creature".
        ShieldFilter::Then(rider) if shield.shield.scope == ShieldScope::To => (
            Change::PreventLinked,
            rider.by.and_then(|by| card_of(s, &shield, by)),
        ),
        ShieldFilter::Follows(follow) => shield_follows::change(s, t, &shield, follow)?,
        ShieldFilter::Any
        | ShieldFilter::Source(_)
        | ShieldFilter::SourceOfColors(..)
        | ShieldFilter::FromObject(_)
        | ShieldFilter::Sources(_)
        | ShieldFilter::OfColor(_)
        | ShieldFilter::OfCreatureType(_)
        | ShieldFilter::Then(_)
        | ShieldFilter::Permanents(_)
        | ShieldFilter::OtherPermanents(_)
        | ShieldFilter::DealsTo(_)
        | ShieldFilter::SourceDealsTo(_)
        | ShieldFilter::Linked(_) => match shield.shield.limit {
            ShieldLimit::All => (Change::PreventAll, None),
            ShieldLimit::NextTime => (Change::PreventNextTime, None),
            ShieldLimit::Next(_) => (Change::PreventSome, super::shown(s, t, shield.source)?),
        },
    };
    Ok(Candidate {
        key: Key::Shield(shield.timestamp),
        change,
        at: shield.at,
        shown,
    })
}

/// Static rule changes that prevent all damage dealt by matching sources
/// ([`RuleKind::PreventDamageBy`], see [CR 615.1a]): derived continuously from permanents on the
/// battlefield whose condition holds, separate from temporary prevention shields.
///
/// [CR 615.1a]: https://yawgatog.com/resources/magic-rules/#R6151a
#[cold]
#[inline(never)]
pub(super) fn prevented_by_rules<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    add: &mut impl FnMut(Candidate<L::Slot>) -> Result<(), Full>,
) -> Result<(), Full> {
    let kind = RuleKind::PreventDamageBy;
    let of_kind = t.rules_of(kind);
    if of_kind.is_empty() || s.rules_for(s.turn().active()).common(of_kind).is_empty() {
        return Ok(());
    }
    for (slot, made, you) in rule_change::makers(s, t, kind) {
        let Governed::PreventDamageBy {
            combat_only,
            source,
        } = t.rule(made).what
        else {
            continue;
        };
        if combat_only && !p.combat {
            continue;
        }
        let matches = if source == Filter::OneOf(&Objects::AttachedTo) {
            s.object(slot).attached_to() == Some(p.source.slot) && s.is_current(p.source)
        } else {
            accepts_source(s, t, source, p.source, you, &s.words_of(slot))
        };
        if matches && let Some((ability, a)) = rule_change::maker_of(s, t, slot, made) {
            crate::coverage::hit(a);
            add(Candidate {
                key: Key::Ability(slot, ability),
                change: Change::PreventAll,
                at: 0,
                shown: Some(slot),
            })?;
        }
    }
    Ok(())
}

/// Adds the abilities of the players' emblems that prevent all but some of the damage `p`, which can
/// be prevented (see [CR 114.4]): "Abilities of emblems function in the command zone." "You" is the
/// player with the emblem (see [CR 114.2]): "The emblem is both owned and controlled by that player."
/// `sources` tokens of a stack deal the damage together, or 1. Damage that is no more than what the
/// ability leaves waits for an effect that makes it more, as beside a permanent's ability.
///
/// [CR 114.2]: https://yawgatog.com/resources/magic-rules/#R1142
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
#[cold]
#[inline(never)]
pub(super) fn limited_by_emblems<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    sources: u64,
    add: &mut impl FnMut(Candidate<L::Slot>) -> Result<(), Full>,
) -> Result<(), Full> {
    for &slot in s.in_game_order(t, s.emblem_slots())?.as_slice() {
        for (ability, a) in s.abilities(t, slot) {
            let Some(&Replacement {
                replaces: Replaced::Damage(matching),
                rewrite: Rewrite::PreventAllBut(n),
            }) = a.replacement()
            else {
                continue;
            };
            let left = u64::from(n).saturating_mul(sources);
            if vellum_kernel::UnsignedNumber::to_u64(p.amount) <= left
                || !accepts(s, t, matching, slot, p)
            {
                continue;
            }
            crate::coverage::hit(a);
            add(Candidate {
                key: Key::Ability(slot, ability),
                change: Change::PreventAllBut(n),
                at: 0,
                shown: Some(slot),
            })?;
        }
    }
    Ok(())
}

/// The effects of `found` that prevent part of the damage: the first that prevents all but some of
/// it, and the first that prevents some of it. A shield that can't be shown waits for one of the
/// former, and so prevents some of what it leaves.
pub(super) fn partial<S: Copy>(
    found: &(impl Iterator<Item = Candidate<S>> + Clone),
) -> [Option<Candidate<S>>; 2] {
    let all_but = (found.clone()).find(|c| matches!(c.change, Change::PreventAllBut(_)));
    let shield = (found.clone())
        .find(|c| {
            matches!(
                c.change,
                Change::PreventEach(_) | Change::PreventOfSource(_) | Change::MayPreventEach(_)
            )
        })
        .or_else(|| found.clone().find(|c| c.change == Change::PreventSome))
        .filter(|c| all_but.is_none() || c.shown.is_some());
    [all_but, shield]
}

/// The object a player choosing an order is shown for an effect that `card` made: that card,
/// while it is in a public zone, or else a token that is a copy of it.
pub(in crate::replacement) fn shown<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    card: L::Card,
) -> Result<Option<L::Slot>, crate::fixed::Full> {
    shown_of(s, t, card, None)
}

/// [`shown`], with a card that `player` owns before any other, if one is named: two players' effects
/// of the same card are then shown as two cards.
pub(in crate::replacement) fn shown_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    card: L::Card,
    player: Option<Seat>,
) -> Result<Option<L::Slot>, crate::fixed::Full> {
    let mut public = s.zone(ZoneKey::Stack);
    for player in s.players().in_seat_order() {
        for zone in [Zone::Battlefield, Zone::Graveyard, Zone::Exile] {
            public |= s.zone(ZoneKey::Of(player, zone));
        }
    }
    let mut copies = public.filter(|slot| s.card_behind(slot) == Some(card));
    if copies.is_empty() {
        copies = public.filter(|slot| s.object(slot).is_token() && s.card_really_is(slot) == card);
    }
    let own = copies.filter(|slot| player.is_some() && s.object(slot).owner() == player);
    if !own.is_empty() {
        copies = own;
    }
    Ok(s.in_game_order(t, copies)?.as_slice().first().copied())
}

/// The filter `read` finds in the first prevention instruction of `effect` that has one.
#[expect(
    clippy::too_many_lines,
    reason = "the exhaustive match classifies each effect instruction"
)]
fn prevention_filter(effect: &'static Effect, read: FilterOf) -> Option<&'static Filter> {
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
        Effect::Choice(vellum_card::ChoiceEffect::FlipUntilLossOrStop { rewards }) => {
            rewards.into_iter().find_map(find)
        }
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
        | Effect::KeepUpToSacrificeRest { .. }
        | Effect::KeepAndSacrificeRest { .. }
        | Effect::KeepByTypeSacrificeRest { .. }
        | Effect::KeepByTypeDestroyRest { .. }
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
        | Effect::ReattachAura { .. }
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
        | Effect::ReturnFlipped(_)
        | Effect::Transform(_)
        | Effect::Meld(_)
        | Effect::MeldAttacking(_)
        | Effect::Flip(_)
        | Effect::BecomeBlocked(_)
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
        | Effect::CreateTokensTogether(..)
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
        | Effect::Assimilate(_)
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
        | Effect::LinkPlayer(_)
        | Effect::ForLinkedPlayer(_)
        | Effect::NoteLifeLost
        | Effect::GainLinkedLife
        | Effect::ExchangeLife { .. }
        | Effect::ExchangeLifeAndPower { .. }
        | Effect::ExchangeLifeAndToughness { .. }
        | Effect::ExchangeLifeBetween(_)
        | Effect::ExchangeControl(..)
        | Effect::DealDamageSplit { .. }
        | Effect::DamageTargetAndCreatures { .. }
        | Effect::DealDamageToPlayerOrPlaneswalker { .. }
        | Effect::DealDamageFromExcess { .. }
        | Effect::DealDamageFrom { .. }
        | Effect::Fight(..)
        | Effect::MutualDamage { .. }
        | Effect::DealDamageToThemselves(_)
        | Effect::DealDamageByEach { .. }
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
        | Effect::FirstToPay { .. }
        | Effect::ControlPlayer(..)
        | Effect::RestartGame { .. }
        | Effect::CumulativeUpkeep
        | Effect::OnStack(_)
        | Effect::EndTurn
        | Effect::AdditionalStep(_)
        | Effect::AdditionalStepPhases(..)
        | Effect::AdditionalPhases { .. }
        | Effect::PhasesAfterSecondMain(_)
        | Effect::RollAgain
        | Effect::ExtraTurn(..) => None,
    }
}
