//! Whether a prevention shield applies to damage that would be dealt: its source and recipient
//! read through the filters of the instruction that made the shield.
//!
//! Implements: none. Matches shields under the rules its parent module declares.

use vellum_card::DamageInstruction;
mod instruction;

use instruction::instruction_at;
pub(crate) use instruction::number_of;
use vellum_card::{
    ColorWords, Colors, Filter, Follow, Governed, Objects, Players, Prevention, Recipients,
    Replaced, Replacement, Rewrite, Words,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::filter::Evaluate as _;

use super::modifiers::{accepts, accepts_source_x};
use super::{
    Candidate, Change, Damage, Key, Recipient, ability_of, accepts_source, affected, shield_follows,
};
use crate::card::Effect;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{
    AS_PRINTED, ChosenSource, FilterAt, LinkedRider, ObjectRef, PlayerRider, ReturnRider, RuleKind,
    ShieldAt, ShieldFilter, ShieldFollow, ShieldScope, State, Zone, ZoneKey,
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
        | ShieldFilter::CreatedBy(_)
        | ShieldFilter::Then(_)
        | ShieldFilter::Follows(
            ShieldFollow::Counters { .. }
            | ShieldFollow::CountersOfDamage { .. }
            | ShieldFollow::GainLifeBy(_),
        )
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
            let words = s.words_by(None, chosen.filter().words);
            chosen.object() == p.source
                && covers_recipient(s, t, p, shield, chosen.filter(), &words)
                && filter_at::<L, _>(t, shield.source, chosen.filter(), source_filter).is_none_or(
                    // "That source", chosen before the shield began, is asked for no quality.
                    |filter| {
                        matches!(filter, Filter::OneOf(_))
                            || accepts_source(s, t, *filter, p.source, affected(s, p.to), &words)
                    },
                )
        }
        ShieldFilter::FromObject(source) => p.source == source,
        // What resolves now deals the damage or has another object deal it. No spell or ability
        // causes combat damage (see CR 510.2).
        ShieldFilter::Targeting { resolving } => resolving && !p.combat,
        ShieldFilter::DealsBack(rider) => p.source == rider.source(),
        ShieldFilter::ByObject(rider) => p.source == rider.target(),
        // See CR 611.2c. Who blocks what is read as the damage would be dealt. An object that
        // has left the battlefield is no longer attacking, so nothing is blocking it.
        ShieldFilter::InCombatWith(side, with) => {
            s.permanent(with).is_some() && s.in_combat_with(p.source, side, with)
        }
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
        ShieldFilter::Reflects(rider) => {
            let at = rider.at();
            let Recipient::Player(player) = p.to else {
                return covers_group(s, t, p, shield, at, None);
            };
            shield.player == Some(player)
                && filter_at::<L, _>(t, shield.source, at, source_filter).is_some_and(|from| {
                    let words = s.words_by(None, at.words);
                    covers_source(s, t, p.source, (shield.source, at), from, player, &words)
                })
        }
        ShieldFilter::Permanents(at) | ShieldFilter::Follows(ShieldFollow::GainLife(at)) => {
            covers_group(s, t, p, shield, at, None)
        }
        ShieldFilter::OtherPermanents(but) => {
            covers_group(s, t, p, shield, but.filter(), Some(but.object()))
        }
        ShieldFilter::Sources(at) => {
            let Some(from) = filter_at::<L, _>(t, shield.source, at, source_filter) else {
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
                &s.words_by(None, at.words),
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
        filter_at::<L, _>(t, shield.source, at, permanent_filter),
    ) else {
        return false;
    };
    let words = s.words_by(None, at.words);
    // "Creatures target opponent controls": the shield is on that player, who must control
    // the permanent now. Otherwise the filter alone says whose permanents it covers.
    let anyones = filter_at::<L, _>(t, shield.source, at, named_players_filter).is_none();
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
        && filter_at::<L, _>(t, shield.source, at, source_filter).is_none_or(|from| {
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

/// Whether a shield over a player and their permanents ([`ShieldScope::ToYours`]) that names only some
/// of those, "you and/or creatures you control", covers what `p` would be dealt to. The filter is
/// written `at` the instruction that made the shield, and read as the damage would be dealt.
fn covers_recipient<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    shield: ShieldAt<L>,
    at: FilterAt,
    words: &Words,
) -> bool {
    let (ShieldScope::ToYours, Recipient::Permanent(to), Some(you)) =
        (shield.shield.scope, p.to, shield.player)
    else {
        return true;
    };
    filter_at::<L, _>(t, shield.source, at, permanent_filter)
        .is_none_or(|filter| filter.matches(s, t, to.slot, you, words))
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
    if filter_at::<L, _>(t, card, at, any_source_filter).is_some() {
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
    let was_permanent = s.permanent(source).is_some()
        || (s.last_known(source)).is_some_and(vellum_kernel::last_known::LastKnown::was_permanent);
    was_permanent && accepts_source(s, t, *from, source, you, words)
}

/// Reads a filter of a prevention instruction from its `to`, its `from` and how much it prevents.
pub(super) type FilterOf<T = &'static Filter> =
    fn(&'static Recipients, Option<&'static Filter>, Prevention) -> Option<T>;

/// The `from` of a prevention instruction, by which the source of its shield is chosen, or which
/// each source of damage must pass.
fn source_filter(
    _: &'static Recipients,
    from: Option<&'static Filter>,
    _: Prevention,
) -> Option<&'static Filter> {
    from
}

/// The colors of a source whose prevented damage gains its shield's player life.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only one follow names colors"
)]
fn life_colors(
    _: &'static Recipients,
    _: Option<&'static Filter>,
    prevention: Prevention,
) -> Option<Colors> {
    match prevention {
        Prevention::AllThen(Follow::GainLifeFromColors(colors))
        | Prevention::NextTimeThen(Follow::GainLifeFromColors(colors)) => Some(colors),
        _ => None,
    }
}

/// Whether the chosen-source shield on `card` gains life for some sources
/// ([`Follow::GainLifeFromColors`]), and which colors they have.
pub(super) fn gains_for<L: Layout>(
    t: &GameTable,
    card: L::Card,
    chosen: ChosenSource<L>,
) -> Option<Colors> {
    filter_at::<L, _>(t, card, chosen.filter(), life_colors)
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
    let at = FilterAt {
        face: link.face,
        ability: Some(vellum_card::FaceAbility::Own(link.ability)),
        words: AS_PRINTED,
        instruction: link.instruction,
    };
    filter_at::<L, _>(t, card, at, |to, _, _| but_one(*to).map(|(base, _)| base))
}

/// The player whom the spell that made a shield of `card` deals as much damage as the shield prevents:
/// whoever controls the source as it would deal its damage. Nobody where the spell asks something of
/// the source that it is not by then ([`Prevention::NextTimeDealtBackIf`]).
pub(super) fn dealt_back_to<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    card: L::Card,
    rider: ReturnRider<L>,
) -> Option<Seat> {
    let read: FilterOf = |_, _, prevention| {
        if let Prevention::NextTimeDealtBackIf(filter) = prevention {
            Some(filter)
        } else {
            None
        }
    };
    let (source, at) = (rider.source(), rider.at());
    if let Some(filter) = filter_at::<L, _>(t, card, at, read) {
        // The card check asks for a filter that no player's point of view changes.
        let words = s.words_by(None, at.words);
        if !accepts_source(s, t, *filter, source, s.turn().active(), &words) {
            return None;
        }
    }
    super::source_controller(s, source)
}

/// The filter of a shield of the card `card`, which `read` finds in the one prevention
/// instruction that made it ([`FilterAt::instruction`]).
fn filter_at<L: Layout, T>(
    t: &GameTable,
    card: L::Card,
    at: FilterAt,
    read: FilterOf<T>,
) -> Option<T> {
    let ability = ability_of(t, card, at.face, at.ability)?;
    let Effect::Damage(DamageInstruction::PreventDamage {
        to,
        from,
        prevention,
        ..
    }) = instruction_at(ability, at.instruction)?
    else {
        return None;
    };
    read(to, *from, *prevention)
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
                let (face, ability) = (t.def(shield.source).gains_or_exiles_prevented())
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
        | ShieldFilter::CreatedBy(_)
        | ShieldFilter::Targeting { .. }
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
        | ShieldFilter::Reflects(_)
        | ShieldFilter::DealsTo(_)
        | ShieldFilter::DealsToPlayer(_)
        | ShieldFilter::ByObject(_)
        | ShieldFilter::InCombatWith(..)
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
    preventable: bool,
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
        // "Exile cards from the top of your library equal to the damage prevented this way", of an
        // ability whose permanent is still there.
        ShieldFilter::SourceDealsToPlayer(rider) => (
            Change::PreventLinked,
            dealing_card(s, &shield).or_else(|| {
                s.permanent(rider.spell())
                    .map(vellum_kernel::reference::Permanent::slot)
            }),
        ),
        ShieldFilter::DealsToPlayer(_) | ShieldFilter::Reflects(_) | ShieldFilter::DealsBack(_) => {
            (Change::PreventLinked, dealing_card(s, &shield))
        }
        ShieldFilter::ByObject(rider) => {
            (Change::PreventLinked, card_of(s, &shield, rider.spell()))
        }
        // "For each 1 damage prevented this way, put a +1/+1 counter on that creature", or
        // create tokens for combat damage prevented to you.
        ShieldFilter::Then(rider)
            if matches!(shield.shield.scope, ShieldScope::To | ShieldScope::CombatTo) =>
        {
            (
                Change::PreventLinked,
                rider.by.and_then(|by| card_of(s, &shield, by)),
            )
        }
        ShieldFilter::Follows(follow) => {
            shield_follows::change(s, t, &shield, follow, preventable)?
        }
        ShieldFilter::Source(chosen) if gains_for::<L>(t, shield.source, chosen).is_some() => (
            Change::PreventLinked,
            shown_of(s, t, shield.source, shield.player)?,
        ),
        ShieldFilter::Any
        | ShieldFilter::CreatedBy(_)
        | ShieldFilter::Targeting { .. }
        | ShieldFilter::Source(_)
        | ShieldFilter::SourceOfColors(..)
        | ShieldFilter::FromObject(_)
        | ShieldFilter::Sources(_)
        | ShieldFilter::OfColor(_)
        | ShieldFilter::OfCreatureType(_)
        | ShieldFilter::Then(_)
        | ShieldFilter::Permanents(_)
        | ShieldFilter::OtherPermanents(_)
        | ShieldFilter::InCombatWith(..)
        | ShieldFilter::DealsTo(_)
        | ShieldFilter::SourceDealsTo(_)
        | ShieldFilter::Linked(_) => match shield.shield.limit {
            ShieldLimit::All => (Change::PreventAll, None),
            ShieldLimit::NextTime => (Change::PreventNextTime, None),
            ShieldLimit::Next(_)
            | ShieldLimit::NextTimeAllBut(_)
            | ShieldLimit::NextTimeHalf
            | ShieldLimit::NextTimeUpTo(_) => {
                (Change::PreventSome, super::shown(s, t, shield.source)?)
            }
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
pub(crate) fn shown_of<L: Layout>(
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
