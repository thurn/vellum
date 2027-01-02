//! The casts for an alternative cost that a rule change in force gives a spell: free, as
//! Omniscience does, for some mana, as "You may pay {W}{U}{B}{R}{G} rather than pay the mana cost
//! for spells you cast." does, for a keyword cost, as "Each legendary spell you cast that's one
//! or more colors has web-slinging {G}{W}{U}." and "Artifact cards and red creature cards in your
//! hand have warp {2}{R}." do, for evidence, as "You may collect evidence 10 rather than pay the
//! mana cost for spells you cast." does, for nothing once on each of a player's turns, or for emerge, as "Each creature spell you cast has emerge."
//! does.
//!
//! Implements: none. Offers the casts whose rules `casting::keyed` and `casting::reduced` hold.

use crate::bitboard::Bitboard;
use crate::card::{
    Amount, Castings, Face, FaceIx, Filter, Governed, GrantedKeyword, Prompt, Purpose, Types,
};
use crate::continuous::rule_change::{self, Spelled};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{RuleId, RuleKind, Rules, StackItem, State, Zone};
use crate::table::{Capability, GameTable};

use super::super::costs::{From, option_sets};
use super::super::steps::top;
use super::free::free_by_permission;
use super::refusal::{checked, refused_apart};
use super::ways::free_by_rule;
use super::{Situation, Ways, cast_condition_holds, copies, given_conspire, keep_furthest};
use vellum_card::{Comparison, Condition, KeyedGrant, Stat, StatValue, When};
use vellum_kernel::memos::AbilityKey;

/// The costs of mana, with a keyword or without, that the rule changes in force give `face` as the
/// card in `slot` is proposed as a spell, by their numbers in the game's [`GameTable::keyed_grants`]. The filter
/// reads the characteristics of the face being cast, in whatever zone the card is. Warp is given
/// to a card in its owner's hand, so the card must have it there too: a card whose other face the
/// filter accepts does not (see CR 712.6a). A cost of spells cast from a named zone is for a card
/// there, and one offered once each turn is given while a permanent that says it has not been used
/// this turn. A blitz costs the mana cost of the face, so a face with none has no blitz cost that can
/// be paid (see CR 118.6). A free cast "once during each of your turns" is given on that player's turn alone.
fn numbers<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: &Face,
) -> impl Iterator<Item = u8> {
    let in_force = s
        .rules_for(now.player)
        .common(t.rules_of(RuleKind::KeyedCost));
    let spelled = Spelled::of(s, t, now.player, slot, face, Castings::NONE);
    t.keyed_grants().iter().filter_map(move |(number, grant)| {
        let given = in_force.iter().any(|id| {
            let what = t.rule(id).what;
            what.keyed_grant() == Some(grant)
                && accepts(s, t, now.player, id, face, spelled.as_ref())
                && if let Governed::AlternativeCost {
                    from,
                    once_each_turn,
                    ..
                } = what
                {
                    from.is_none_or(|from| from == s.object(slot).zone())
                        && (!once_each_turn || unused(s, t, now.player, id).is_some())
                } else if let Governed::CastFreeOnceEachTurn { from, .. } = what {
                    let zone = s.object(slot).zone();
                    s.turn().active() == now.player
                        && from.contains(zone)
                        && (zone != Zone::Library || is_top(s, now.player, slot))
                        && unused(s, t, now.player, id).is_some()
                } else if let Governed::LifeForManaValueOnce { from, .. } = what {
                    if t.rule_id(&vellum_card::NEXT_SPELL_LIFE_COST) == Some(id) {
                        s.player_rule_numbers(now.player, id).next().is_some()
                    } else {
                        let zone = s.object(slot).zone();
                        s.turn().active() == now.player
                            && from.contains(zone)
                            && unused(s, t, now.player, id).is_some()
                    }
                } else if let Governed::GrantEvoke { from, .. } = what {
                    // "From your hand": each player's exiled cards share one zone.
                    let object = s.object(slot);
                    from == object.zone()
                        && (from == Zone::Exile || object.owner() == Some(now.player))
                } else {
                    true
                }
        });
        let holds = |condition: &Condition| {
            // See CR 702.76a: asks for this spell's creature types, which are those of the face
            // being cast (see CR 601.2a), not the card's front face.
            if matches!(condition, Condition::DealtCombatDamageWithTypeOfThis) {
                let types = spelled.map_or_else(
                    || t.subtypes().of(face.subtypes.read(&s.words_of(slot))),
                    |spelled| spelled.subtypes,
                );
                crate::interpret::dealt_damage_with_types(s, t, now.player, types)
            } else {
                crate::interpret::holds_for(s, t, slot, now.player, condition)
            }
        };
        (given
            && grant.condition().is_none_or(holds)
            && (!grant.is_blitz() || face.has_mana_cost)
            && (grant.keyword != GrantedKeyword::Warp || s.is_given_warp(t, slot)))
        .then_some(number)
    })
}

/// Whether the card in `slot` is on top of `player`'s library. A card below it may be cast too, as
/// one with "While you're searching your library, you may cast this card from your library" is, but
/// not for a cost of spells cast from the top.
#[cold]
#[inline(never)]
fn is_top<L: Layout>(s: &State<L>, player: Seat, slot: L::Slot) -> bool {
    s.library_cards_from_top(player).next() == Some(slot)
}

/// Whether the rule change `id`, of the kind that gives spells a cost of mana, gives `player`'s
/// spell of `face` that cost, where its types are `spelled` if an effect may make them others. A
/// limit counted on the permanent that offers the cost is met if one of them with an offer left
/// meets it.
fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
    face: &Face,
    spelled: Option<&Spelled>,
) -> bool {
    let what = t.rule(id).what;
    if let Some((limit, once)) = counted_limit(what) {
        return offering(s, t, player, id, face, limit, once)
            .next()
            .is_some();
    }
    let (Governed::KeyedCost { spells, .. }
    | Governed::GrantWarp { cards: spells, .. }
    | Governed::GrantEvoke { filter: spells, .. }
    | Governed::CastFreeOnceEachTurn { spells, .. }
    | Governed::LifeForManaValueOnce { spells, .. }
    | Governed::CollectEvidenceInstead { spells, .. }
    | Governed::GrantBlitzAtManaCost(spells)
    | Governed::PayManaValueInstead(spells)
    | Governed::AlternativeCost { spells, .. }) = what
    else {
        unreachable!("a rule of kind KeyedCost")
    };
    // The spell may have it for some X, which the caster then has to announce (see CR 601.2b).
    let x = (what.keyed_grant()).map_or(0, |grant| u64::from(grant.least_x(face.cost)));
    rule_change::any_accepts(s, t, player, Rules::NONE.with(id), &|_, words| {
        rule_change::accepts_through(spells, face, spelled, x, words)
    })
}

/// The amount that limits the mana value of the spells `what` gives a cost to, counted on the
/// permanent that says it, and whether it offers the cost once each turn.
fn counted_limit(what: Governed) -> Option<(&'static Amount, bool)> {
    let Governed::AlternativeCost {
        spells:
            Filter::Stat {
                stat: Stat::ManaValue,
                cmp: Comparison::AtMost,
                value: StatValue::Amount(limit),
            },
        once_each_turn,
        ..
    } = what
    else {
        return None;
    };
    Some((limit, once_each_turn))
}

/// The permanents of `player` that offer the cost of the rule change `id` to the spell of
/// `face`, whose mana value is at most the `limit` counted on each. Where the
/// cost is offered `once` each turn, only those whose offer is unused.
#[cold]
#[inline(never)]
fn offering<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
    face: &Face,
    limit: &'static Amount,
    once: bool,
) -> impl Iterator<Item = L::Slot> {
    // X is 0 in a spell cast for a cost without it (see CR 107.3b).
    let value = face.cost.mana_value_with_x(0);
    rule_change::makers(s, t, RuleKind::KeyedCost).filter_map(move |(maker, made, controller)| {
        let count = crate::interpret::amount_for(s, t, maker, controller, *limit).unwrap_or(0);
        (made == id
            && controller == player
            && value <= u64::from(count)
            && (!once || rule_change::unused_ability(s, t, maker, id).is_some()))
        .then_some(maker)
    })
}

/// Adds to `offers` each permanent of `player` whose once-a-turn offer of the rule change `id`
/// reaches a spell of `face` and is unused, with the key of its ability. A permanent that offers the
/// cost by two abilities is there once.
fn add_offers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
    face: &Face,
    offers: &mut Vec<(L::Slot, AbilityKey<L>)>,
) {
    let mut add = |maker: L::Slot| {
        if offers.iter().all(|&(other, _)| other != maker)
            && let Some(key) = rule_change::unused_ability(s, t, maker, id)
        {
            offers.push((maker, key));
        }
    };
    if let Some((limit, once)) = counted_limit(t.rule(id).what) {
        for maker in offering(s, t, player, id, face, limit, once) {
            add(maker);
        }
    } else {
        for (maker, made, controller) in rule_change::makers(s, t, RuleKind::KeyedCost) {
            if made == id && controller == player {
                add(maker);
            }
        }
    }
}

/// Whether a rule change that gives `face` of the card in `slot` the cost `costs` pays also lets it
/// be cast for that cost as though it had flash, as Primal Prayers' "If you cast a spell this way,
/// you may cast it as though it had flash." does. The flash is of that cost alone (see CR 601.3b).
#[cold]
#[inline(never)]
pub(super) fn cost_as_instant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    let grant = costs
        .granted_keyed()
        .and_then(|number| t.keyed_grants().get(number));
    grant.is_some() && gives_instant(s, t, player, slot, face, |given| given == grant)
}

/// Whether a rule change in force lets `player` cast `face` of the card in `slot` as though it had
/// flash for a cost it gives, one that `wanted` accepts.
fn gives_instant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    wanted: impl Fn(Option<KeyedGrant>) -> bool,
) -> bool {
    if face.types.intersects(Types::LAND) {
        return false;
    }
    let in_force = s.rules_for(player).common(t.rules_of(RuleKind::KeyedCost));
    let spelled = Spelled::of(s, t, player, slot, face, Castings::NONE);
    in_force.iter().any(|id| {
        let rule = t.rule(id);
        rule.when == When::AsInstant
            && wanted(rule.what.keyed_grant())
            && matches!(rule.what, Governed::AlternativeCost { from, .. }
                if from.is_none_or(|from| from == s.object(slot).zone()))
            && accepts(s, t, player, id, face, spelled.as_ref())
    })
}

/// Whether some cost a rule change gives lets `player` cast `face` of the card in `slot` as though
/// it had flash ([`cost_as_instant`]).
#[inline]
pub(super) fn some_cost_as_instant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    t.can(Capability::KeyedCostRule) && gives_instant(s, t, player, slot, face, |_| true)
}

/// The cards of `cards` with a face that a cost a rule change gives lets `player` cast now although
/// its own timing does not. In most decisions no such rule change is in force, so they are found
/// before any card is read.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub(super) fn at_instant_speed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let in_force = s.rules_for(player).common(t.rules_of(RuleKind::KeyedCost));
    if !in_force.iter().any(|id| t.rule(id).when == When::AsInstant) {
        return Bitboard::EMPTY;
    }
    cards.filter(|slot| {
        copies::castable_def(s, t, slot, From::Priority).is_some_and(|def| {
            def.face_ixs().any(|f| {
                let face = def.face(f);
                face.playable()
                    && gives_instant(s, t, player, slot, face, |_| true)
                    && cast_condition_holds(s, t, player, slot, face)
            })
        })
    })
}

/// Whether the timing of the cast of `face` with `costs` needs no more checking, because the cost
/// it pays lets it be cast as though it had flash and nothing limits it to sorcery speed.
fn timing_given<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    cost_as_instant(s, t, player, slot, face, costs)
        && !rule_change::cast_only_as_sorcery(s, t, player, face)
}

/// The first permanent of `player` that makes the rule change `id`, one offered once each turn,
/// and has not been used for it this turn.
fn unused<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
) -> Option<(L::Slot, AbilityKey<L>)> {
    rule_change::unused_this_turn(s, t, RuleKind::KeyedCost, id, player)
}

/// The permanents whose once-a-turn offer the spell on top of the stack, which `player` casts,
/// may use up, each with the key of the ability that offers it ([`Governed::AlternativeCost`],
/// [`Governed::CastFreeOnceEachTurn`], [`Governed::LifeForManaValueOnce`]). None for a spell cast for
/// no such cost, and none where a rule change without the limit gives the spell the same cost.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn offers_for_top<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Vec<(L::Slot, AbilityKey<L>)> {
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = top(s).item
    else {
        return Vec::new();
    };
    let Some(grant) = (costs.granted_keyed()).and_then(|number| t.keyed_grants().get(number))
    else {
        return Vec::new();
    };
    let face = t.def(card).face(face);
    let once = |id| {
        matches!(
            t.rule(id).what,
            Governed::AlternativeCost {
                once_each_turn: true,
                ..
            } | Governed::CastFreeOnceEachTurn { .. }
                | Governed::LifeForManaValueOnce { .. }
        )
    };
    let spelled = Spelled::of(s, t, player, object.slot, face, costs);
    let giving = s.rules_for(player).common(t.rules_of(RuleKind::KeyedCost));
    let gives = |&id: &RuleId| {
        t.rule(id).what.keyed_grant() == Some(grant)
            && accepts(s, t, player, id, face, spelled.as_ref())
    };
    if giving.iter().filter(gives).any(|id| !once(id)) {
        return Vec::new();
    }
    if t.rule_id(&vellum_card::NEXT_SPELL_LIFE_COST)
        .is_some_and(|id| giving.contains(id) && gives(&id))
    {
        return Vec::new();
    }
    let mut offers = Vec::new();
    for id in giving.iter().filter(gives) {
        add_offers(s, t, player, id, face, &mut offers);
    }
    offers
}

/// Settles whose once-a-turn offer the spell on top of the stack, just begun by `player`, is cast
/// for, and says whether they must choose among several ([`offer_decision`]). A single one is used
/// up at once.
///
/// The choice belongs to the announcement of the alternative cost (see [CR 601.2b]): "If the spell
/// has alternative or additional costs that will be paid as it's being cast such as buyback or
/// kicker costs (see rules 118.8 and 118.9), the player announces their intentions to pay any or all
/// of those costs (see rule 601.2f)." So the offer is used even if its permanent is then sacrificed
/// to pay for the spell, and the offers of the others are not.
///
/// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
#[cold]
#[inline(never)]
pub(in crate::casting) fn asks_offer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<bool, Full> {
    match *offers_for_top(s, t, player) {
        [] => Ok(false),
        [only] => use_offer(s, sink, only).map(|()| false),
        _ => Ok(true),
    }
}

/// The question whose offer the spell on top of the stack uses up ([`CastStep::Offer`]), about the
/// spell.
///
/// [`CastStep::Offer`]: crate::state::CastStep::Offer
#[cold]
#[inline(never)]
pub(in crate::casting) fn offer_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Decision<L> {
    let offers = offers_for_top(s, t, player);
    Decision {
        player,
        decider: player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(offers.iter().map(|&(maker, _)| maker).collect()),
        prompt: Prompt::new(Purpose::OfferToUse).most(1),
        about: top(s)
            .object()
            .map_or(Bitboard::EMPTY, |spell| Bitboard::single(spell.slot)),
        filter: None,
    }
}

/// Uses up the offer of the permanent in `maker`, which `player` chose.
#[cold]
#[inline(never)]
pub(in crate::casting) fn choose_offer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    maker: L::Slot,
) -> Result<(), Full> {
    let chosen = (offers_for_top(s, t, player).into_iter()).find(|&(slot, _)| slot == maker);
    use_offer(s, sink, chosen.expect("a permanent that offers the cost"))
}

/// Has `permanent` remember for the turn that its offer is used, as it would remember using an
/// `ability` with that limit.
fn use_offer<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    (permanent, ability): (L::Slot, AbilityKey<L>),
) -> Result<(), Full> {
    // One of a stack of like tokens is used, and the rest still offer it.
    let permanent = crate::zones::tokens::stack::split_one(s, sink, permanent)?;
    s.mark_ability_used(permanent, ability)
}

/// Whether a rule change in force gives the spell `face` of the card in `slot` emerge. A face with no mana cost,
/// as a face-down spell's, has no cost for emerge to equal (see CR 118.6).
pub(in crate::casting) fn given_emerge<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    let in_force = s
        .rules_for(player)
        .common(t.rules_of(RuleKind::GrantEmerge));
    if !face.has_mana_cost || in_force.is_empty() {
        return false;
    }
    let spelled = Spelled::of(s, t, player, slot, face, Castings::NONE);
    in_force.iter().any(|id| {
        let Governed::GrantEmerge { spells } = t.rule(id).what else {
            unreachable!("a rule of kind GrantEmerge");
        };
        rule_change::accepts_spelled(spells, face, spelled.as_ref(), 0)
    })
}

/// Shows `visit` each cast of `face` for the emerge a rule change gives it, as [`each`] does
/// for a keyword cost: emerge is an alternative cost too, so it is paid with none other (see
/// [CR 118.9a]), with a retrace the face prints or what a permission asks beside the other costs,
/// and beside any emerge it prints. The code of a cast has no room for a granted retrace beside it
/// ([`Castings::GRANTED_EMERGE`]).
///
/// [CR 118.9a]: https://yawgatog.com/resources/magic-rules/#R1189a
#[allow(clippy::too_many_arguments)]
fn each_emerge<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: &Face,
    ways: Ways,
    in_own_hand: &dyn Fn() -> bool,
    visit: &mut dyn FnMut(Castings, u8) -> Result<bool, Full>,
) -> Result<(), Full> {
    if !given_emerge(s, t, now.player, slot, face) {
        return Ok(());
    }
    if ways.plain && !ways.alternative {
        for costs in option_sets::<false>(face, true, in_own_hand, |_| false) {
            let costs = costs.with_emerge();
            if ways.permitted(s, t, now.player, slot, face, costs) && !visit(costs, ways.increase)?
            {
                return Ok(());
            }
        }
    }
    if ways.printed_graveyard {
        for costs in option_sets::<true>(face, true, || false, |_| false) {
            if !visit(costs.with_emerge(), 0)? {
                return Ok(());
            }
        }
    }
    for costs in (ways.added).casts_paying(face, t.keyed_grants(), &Castings::with_emerge) {
        if !visit(costs, 0)? {
            return Ok(());
        }
    }
    Ok(())
}

/// Shows `visit` each cast of `face` for a cost of mana a rule change gives it, with any of
/// the face's additional costs and the generic mana a permission adds, until it answers
/// `false`. The cost is an alternative cost, so it is paid with none of the face's own
/// and not where the cast is already free or for flashback (see [CR 118.9a]): "Only one
/// alternative cost can be applied to any one spell as it's being cast." A retrace, printed or
/// granted, is an additional cost, so it is paid with this one, and so is what a permission asks
/// beside the spell's other costs ([`super::ways::added`]).
///
/// [CR 118.9a]: https://yawgatog.com/resources/magic-rules/#R1189a
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn each<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: &Face,
    ways: Ways,
    in_own_hand: &dyn Fn() -> bool,
    visit: &mut dyn FnMut(Castings, u8) -> Result<bool, Full>,
) -> Result<(), Full> {
    for number in numbers(s, t, now, slot, face) {
        let from_graveyard = (t.keyed_grants().get(number)).is_some_and(KeyedGrant::from_graveyard);
        if ways.plain && !ways.alternative {
            for costs in option_sets::<false>(face, true, in_own_hand, |_| false) {
                let costs = costs.with_keyed(number);
                if ways.permitted(s, t, now.player, slot, face, costs)
                    && !visit(costs, ways.increase)?
                {
                    return Ok(());
                }
            }
        }
        if from_graveyard && ways.granted_retrace && Castings::retraces_with(number) {
            for costs in option_sets::<false>(face, true, || false, |_| false) {
                if !visit(costs.with_retrace().with_keyed(number), 0)? {
                    return Ok(());
                }
            }
        }
        if from_graveyard && ways.printed_graveyard {
            for costs in option_sets::<true>(face, true, || false, |_| false) {
                if !visit(costs.with_keyed(number), 0)? {
                    return Ok(());
                }
            }
        }
        let pay = |costs: Castings| costs.with_keyed(number);
        for costs in ways.added.casts_paying(face, t.keyed_grants(), &pay) {
            if !visit(costs, 0)? {
                return Ok(());
            }
        }
    }
    each_emerge(s, t, now, slot, face, ways, in_own_hand, visit)
}

/// Appends the casts of `face` for a cost of mana or an emerge cost that a rule change gives it,
/// in a game with such a rule: at priority, or during the resolution `from` that offers the cast.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    f: FaceIx,
    face: &'static Face,
    ways: Ways,
    from: From,
    in_own_hand: &dyn Fn() -> bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if t.can(Capability::KeyedCostRule) {
        offer(s, t, now, slot, f, face, ways, from, in_own_hand, out)?;
    }
    Ok(())
}

/// [`options`], out of line: only a game with such a rule comes here.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn offer<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    f: FaceIx,
    face: &'static Face,
    ways: Ways,
    from: From,
    in_own_hand: &dyn Fn() -> bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    // The spell is paid for with this cost, whatever a permission for the card says of its own.
    let from = if from == From::PriorityFree {
        From::Priority
    } else {
        from
    };
    each(
        s,
        t,
        now,
        slot,
        face,
        ways,
        in_own_hand,
        &mut |costs, increase| {
            let refused = refused_apart(
                s,
                t,
                now,
                slot,
                f,
                face,
                costs,
                from,
                increase,
                timing_given(s, t, now.player, slot, face, costs),
                &mut false,
            );
            if refused.is_none() {
                given_conspire::push(s, t, now, slot, f, costs, from, increase, out)?;
            }
            Ok(true)
        },
    )
}

/// Keeps in `most` the furthest refusal among the free casts of `face` that a rule change or its
/// permission allows and those [`options`] would offer, for the card a player clicked; whether one of them
/// may be made.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn castable<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    f: FaceIx,
    face: &'static Face,
    ways: Ways,
    from: From,
    in_own_hand: bool,
    prohibited: &mut bool,
    most: &mut Option<Refusal<L>>,
) -> Result<bool, Full> {
    if ways.may_be_free()
        && (free_by_rule(s, t, now.player, slot, face)
            || t.can(Capability::AlternativeCostRule)
                && free_by_permission(s, t, now.player, slot, f, face, from))
    {
        for costs in option_sets::<false>(face, true, || in_own_hand, |_| false) {
            let costs = costs.with_free();
            if !ways.permitted(s, t, now.player, slot, face, costs) {
                continue;
            }
            let free = from.without_paying();
            let refused = checked(s, t, now, slot, f, costs, free, ways.increase, prohibited);
            let Some(r) = refused else {
                return Ok(true);
            };
            keep_furthest(most, r);
        }
    }
    if ways.added.any() && free_by_rule(s, t, now.player, slot, face) {
        let from = From::Priority.without_paying();
        for costs in (ways.added).casts_paying(face, t.keyed_grants(), &Castings::with_free) {
            let Some(r) = checked(s, t, now, slot, f, costs, from, 0, prohibited) else {
                return Ok(true);
            };
            keep_furthest(most, r);
        }
    }
    if !t.can(Capability::KeyedCostRule) {
        return Ok(false);
    }
    let mut castable = false;
    each(
        s,
        t,
        now,
        slot,
        face,
        ways,
        &|| in_own_hand,
        &mut |costs, increase| {
            let from = From::Priority;
            let refused = refused_apart(
                s,
                t,
                now,
                slot,
                f,
                face,
                costs,
                from,
                increase,
                timing_given(s, t, now.player, slot, face, costs),
                prohibited,
            );
            match refused {
                None => castable = true,
                Some(r) => keep_furthest(most, r),
            }
            Ok(!castable)
        },
    )?;
    Ok(castable)
}
