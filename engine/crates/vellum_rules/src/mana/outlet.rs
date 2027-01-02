//! Outlet mana abilities activated at priority (see [CR 605.3b]): mana abilities whose cost
//! sacrifices, exiles, taps or untaps chosen permanents on the battlefield, exiles chosen cards of a
//! graveyard or a hand, or discards one, or whose mana goes to a chosen player ([`for_chosen`]). A
//! mana cost has been paid by the time an activation begins here
//! ([`super::price`]).
//!
//! Implements: none. Offers and carries out outlet activations of CR 605.3.
//!
//! [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, AbilityIx, AbilityKind, Chosen, CostAction, CostPart, ManaColor, ObjectAbility,
    Prompt, Purpose,
};
use crate::decision::{Candidates, Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{self, Sink};
use crate::state::{
    AbilityRef, FirstColors, OutletPaid, Pending, PendingTrigger, State, TriggeredAbility, Zone,
};
use crate::table::{Capability, GameTable, evidence_taken, outlet_part, outlet_takes};
use vellum_card::Amount;
use vellum_kernel::reference::Permanent;

mod evidence;
pub(super) use evidence::enough;
use evidence::evidence_question;
mod for_chosen;
mod made;
pub(crate) use evidence::{evidence_options, evidence_question as outlet_evidence, evidence_sets};
pub(super) use made::fixed_terms;
pub(crate) use made::{Made, kinds};
use made::{amount, kinds_taking, units};

use super::changes::{self, Product};
use super::pay::printed::resolve_changed;
use super::production;
use super::resolved;
use super::solver::lowest_kind;

/// Whether the permanent in `slot` may have to make its mana before an outlet is activated in
/// the same payment: an outlet could sacrifice or exile it (it is in `fodder`), or the amount it makes
/// is counted from the game, so sacrificing another permanent could lower it, as sacrificing a
/// creature lowers "Add {G} for each creature you control". A mana ability with a condition may
/// stop being activatable the same way, as sacrificing an artifact creature can stop "Activate
/// only if you control three or more artifacts" (see [CR 602.5]): "A player can't begin to
/// activate an ability that's prohibited from being activated." So may the mana that an effect gives
/// it be gone once the outlet has sacrificed what the effect is from: a nonbasic land makes {R}
/// only while a creature with "Nonbasic lands are Mountains" is there. See [CR 605.3a]: "A player may
/// activate an activated mana ability whenever they have priority, whenever they are casting a
/// spell or activating an ability that requires a mana payment, or whenever a rule or effect
/// asks for a mana payment".
///
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
pub(crate) fn floats_first<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    fodder: Bitboard<L::Slot>,
) -> bool {
    fodder.contains(slot)
        || s.abilities(t, slot).any(|(_, printed)| {
            let mut terms = printed.product().iter();
            terms.any(|term| !matches!(term.amount, Amount::Fixed(_)))
                || printed.kind() == AbilityKind::Mana && printed.condition().is_some()
        })
        || mana_from_effect(s, t, slot) && gives_effects(s, t, fodder)
        || counts_others(s, t, slot)
        || adds_from_fodder(s, t, slot, fodder)
}

/// Whether one of `fodder` has a triggered mana-adding ability that matches tapping `slot` for
/// mana, so `slot` may have to tap before an outlet sacrifices that permanent.
fn adds_from_fodder<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    fodder: Bitboard<L::Slot>,
) -> bool {
    s.has_mana_changes()
        && !(super::changes::addition_sources(s, t, (s.controller(slot), slot), true) & fodder)
            .is_empty()
}

/// Whether tapping the permanent in `slot` adds mana for each of some permanents, such as those with
/// its name ([`vellum_card::Added::TypeProducedPerNamesake`]) or each Elf
/// ([`vellum_card::Added::Counted`]), one of which could be sacrificed first.
/// With no change to mana in force, one AND.
fn counts_others<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.has_mana_changes()
        && super::changes::matching(s, t, (s.controller(slot), slot))
            .is_ok_and(|changes| changes.counts_others)
}

/// Whether an effect changed the mana that the permanent in `slot` makes: its land types, or a
/// mana ability it was given.
fn mana_from_effect<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.definition(slot).facts(t).land_mana != s.intrinsic_mana(t, slot)
        || s.abilities(t, slot).any(|(ability, printed)| {
            let own = matches!(ability, ObjectAbility::Own(_) | ObjectAbility::Merged(..));
            !own && printed.kind() == AbilityKind::Mana
        })
}

/// Whether one of `permanents` has a static ability, which stops as it leaves the battlefield.
fn gives_effects<L: Layout>(s: &State<L>, t: &GameTable, permanents: Bitboard<L::Slot>) -> bool {
    !permanents
        .filter(|slot| (s.abilities(t, slot)).any(|(_, a)| a.kind() == AbilityKind::Static))
        .is_empty()
}

/// Whether `a`'s cost keeps one token of its own source from paying `action` (as `{T}` keeps a
/// permanent from tapping itself, and a self-sacrifice keeps it from sacrificing itself).
pub(super) fn removes_self(a: &Ability, action: CostAction) -> bool {
    (action == CostAction::Tap && a.cost().does(CostAction::Tap))
        || (action != CostAction::Tap && a.cost().does(CostAction::Sacrifice))
}

/// The permanents `player` may choose to pay `a`'s outlet cost part: those
/// [`crate::casting::parts::candidates_through`] accepts, excluding `slot` itself when the cost both
/// taps the source (`{T}`) and taps a chosen permanent (a permanent cannot be tapped twice), or takes both off the battlefield.
/// When `slot` holds a stack of tokens, its twins may still pay, so `slot` stays and callers exclude
/// one token of it when counting ([`enough`]).
#[allow(clippy::too_many_arguments)]
pub(super) fn outlet_candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    action: CostAction,
    chosen: &Chosen,
) -> Bitboard<L::Slot> {
    let words = s.ability_words(t, slot, ability);
    let mut able =
        crate::casting::parts::candidates_through(s, t, player, slot, action, chosen, words);
    // Each action is a constant here: asked of a variable one, `Cost::does` is not inlined anywhere.
    if removes_self(a, action) && s.multiplicity(slot) <= 1 {
        able.remove(slot);
    }
    able
}

/// Whether a cost that takes `chosen` by `action` takes a permanent off the battlefield.
pub(super) fn removes_a_permanent(action: CostAction, chosen: &Chosen) -> bool {
    matches!(action, CostAction::Sacrifice | CostAction::Exile) && chosen.zone == Zone::Battlefield
}

/// One way to pay an outlet's cost now, and the objects it may take.
pub(super) struct Way<L: Layout> {
    pub(super) action: CostAction,
    pub(super) chosen: Chosen,
    pub(super) able: Bitboard<L::Slot>,
}

/// The ways `player` can pay the cost of the outlet `a` of the permanent in `slot`, those in
/// `paid` chosen: every way that has enough objects to take, or, once an object is chosen, the
/// one way that takes objects of its zone ([`crate::table::OutletCost::Forage`]).
#[allow(clippy::too_many_arguments)]
pub(super) fn ways<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    paid: Bitboard<L::Slot>,
) -> Vec<Way<L>> {
    // The life that a static ability adds to its cost comes first of what it takes.
    if paid.is_empty() && !super::toll::can_pay_added(s, t, player, slot) {
        return Vec::new();
    }
    let cost = outlet_part(a).expect("an outlet mana ability");
    let zone = paid.min(|slot| slot).map(|one| s.object(one).zone());
    (cost.ways())
        .filter(|(_, chosen)| zone.is_none_or(|zone| zone == chosen.zone))
        .map(|(action, chosen)| Way {
            action,
            chosen,
            able: outlet_candidates(s, t, player, slot, ability, a, action, &chosen),
        })
        .filter(|way| {
            let without = removes_self(a, way.action).then_some(slot);
            enough(s, t, &way.chosen, way.able, without)
        })
        .collect()
}

/// Whether `player` has the objects some way to pay the cost of the outlet `a` takes.
pub(super) fn can_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    !ways(s, t, player, slot, ability, a, Bitboard::EMPTY).is_empty()
}

/// What choosing the next object an outlet's cost takes is asked as: `ways` are the actions and
/// parts that could still pay it. Forage that can be paid both ways asks for its first object
/// among the cards and the Foods together.
pub(crate) fn pick_purpose(ways: &[(CostAction, Chosen)]) -> Purpose {
    match ways {
        [(action, chosen)] => crate::casting::parts::purpose(*action, chosen),
        _ => Purpose::ForageCost,
    }
}

/// Begins activating an outlet mana ability at priority: takes the objects its cost must
/// take without asking, else asks [`Pending::Outlet`] for each.
#[cold]
#[inline(never)]
pub(super) fn begin_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
) -> Result<(), Full> {
    pick_outlet(s, t, sink, permanent, ability, printed, Bitboard::EMPTY)
}

/// Goes on choosing the objects an outlet's cost takes, with those in `paid` chosen: takes one
/// without asking where the rest of the cost can take no other, or only interchangeable ones,
/// and asks [`Pending::Outlet`] where there is a choice.
fn pick_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    mut paid: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let player = super::shared::activator(s, t, slot, printed);
    loop {
        let ways = ways(s, t, player, slot, ability, printed, paid);
        if let [way] = ways.as_slice()
            && let Some(n) = evidence_taken(&way.chosen)
        {
            // The end, or a card with no other answer beside it, is taken without asking.
            let options = evidence_options(s, t, player, n, way.able, paid)?;
            match options.as_slice() {
                [Opt::Done] => {
                    return choose_colors(
                        s,
                        t,
                        sink,
                        permanent,
                        ability,
                        printed,
                        paid,
                        FirstColors::NONE,
                    );
                }
                [Opt::Object(only)] => paid.insert(*only),
                _ => {
                    s.ask(Pending::Outlet {
                        slot,
                        ability,
                        paid: OutletPaid::of(paid),
                    });
                    return Ok(());
                }
            }
            continue;
        }
        let left = (ways.iter()).fold(Bitboard::EMPTY, |all, way| all | way.able) & !paid;
        let only = if let [way] = ways.as_slice() {
            let takes = outlet_takes(&way.chosen);
            if paid.one_per_stack().count() == takes {
                return choose_colors(
                    s,
                    t,
                    sink,
                    permanent,
                    ability,
                    printed,
                    paid,
                    FirstColors::NONE,
                );
            }
            s.each_token(left).count() == u64::from(takes - paid.one_per_stack().count())
        } else {
            false
        };
        let offered = crate::engine::collapse(s, left);
        if offered.one_per_stack().count() != 1 && !only {
            s.ask(Pending::Outlet {
                slot,
                ability,
                paid: OutletPaid::of(paid),
            });
            return Ok(());
        }
        let (_, next) = offered
            .min(|slot| (s.battlefield_position(slot), slot))
            .expect("an outlet offered can be paid");
        paid.insert(crate::zones::tokens::stack::split_one(s, sink, next)?);
    }
}

/// Completes the choice of objects for an outlet: activates at once when the ability produces
/// one kind of mana, or mana whose player chooses its kind as it is added, or asks [`Pending::Outlet`] for a color. `first` holds those chosen before it.
#[allow(clippy::too_many_arguments)]
fn choose_colors<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    paid: Bitboard<L::Slot>,
    first: FirstColors,
) -> Result<(), Full> {
    let kinds = kinds_taking(s, t, printed, paid);
    if kinds.is_power_of_two() || kinds == 0 || printed.is_for_chosen_player() {
        // A permanent that could produce no mana makes none ([`amount`]), whatever color this is.
        let made = Made::one(ManaColor::ALL[lowest_kind(kinds.max(1))]);
        let player = super::shared::activator(s, t, permanent.slot(), printed);
        let of = (permanent, player);
        return activate_outlet(s, t, sink, of, ability, printed, paid, made, None);
    }
    s.ask(Pending::Outlet {
        slot: permanent.slot(),
        ability,
        paid: OutletPaid::of(paid)
            .after(first)
            .ending(collects_evidence(printed)),
    });
    Ok(())
}

/// Whether the outlet `a` collects evidence, so that its player ends the choice of cards.
fn collects_evidence(a: &Ability) -> bool {
    matches!(outlet_part(a), Some(crate::table::OutletCost::Evidence(_)))
}

/// Whether the permanent in `slot` is still there with `ability`, a mana ability of its own
/// that its controller is activating as another player leaves the game. An ability that another
/// permanent grants is named by its place among the granted ones, which may now be another's,
/// so it counts as gone.
#[cold]
pub(crate) fn keeps_own_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    (s.permanent_at(slot).is_some() || super::graveyard::is_ability(s, t, slot, ability))
        && matches!(ability, ObjectAbility::Own(_))
        && s.abilities(t, slot).any(|(own, _)| own == ability)
}

/// The decision for [`Pending::Outlet`]: choosing which object pays next, or which color of
/// mana the ability adds once `paid` holds every object the cost takes.
#[cold]
#[inline(never)]
pub(crate) fn outlet_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    outlet: OutletPaid<L>,
) -> Result<Decision<L>, Full> {
    let paid = outlet.slots();
    let printed = s
        .abilities(t, slot)
        .find(|&(a, _)| a == ability)
        .map(|(_, a)| a)
        .expect("the outlet ability asked about");
    let player = super::shared::activator(s, t, slot, printed);
    let ways = ways(s, t, player, slot, ability, printed, paid);
    if !outlet.ended
        && let [way] = ways.as_slice()
        && let Some(n) = evidence_taken(&way.chosen)
    {
        let options = evidence_options(s, t, player, n, way.able, paid)?;
        return Ok(evidence_question(player, n, options));
    }
    let most = (ways.iter().map(|way| outlet_takes(&way.chosen)).max()).unwrap_or(0);
    let left = most.saturating_sub(paid.one_per_stack().count());
    if left == 0 || outlet.ended {
        return super::types::question(
            t,
            player,
            slot,
            kinds_taking(s, t, printed, paid),
            Prompt::new(Purpose::ManaColor),
        );
    }
    let able = (ways.iter()).fold(Bitboard::EMPTY, |all, way| all | way.able);
    let offered = crate::engine::collapse(s, able & !paid);
    let parts: Vec<_> = (ways.iter()).map(|way| (way.action, way.chosen)).collect();
    let purpose = pick_purpose(&parts);
    Ok(Decision {
        player,
        decider: player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(offered),
        prompt: Prompt::new(purpose).most(u16::try_from(left).unwrap_or(u16::MAX)),
        about: Bitboard::EMPTY,
        filter: None,
    })
}

/// Applies the answer to [`Pending::Outlet`].
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn answer_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    outlet: OutletPaid<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let printed = s
        .abilities(t, slot)
        .find(|&(a, _)| a == ability)
        .map(|(_, a)| a)
        .expect("the outlet ability asked about");
    let mut paid = outlet.slots();
    if collects_evidence(printed) && !outlet.ended {
        let Some(Opt::Object(next)) = option else {
            return choose_colors(
                s,
                t,
                sink,
                permanent,
                ability,
                printed,
                paid,
                FirstColors::NONE,
            );
        };
        paid.insert(next);
        return pick_outlet(s, t, sink, permanent, ability, printed, paid);
    }
    // A type of mana among several with {C} is an option that names the outlet, and no object.
    if let Some(next) = object.filter(|_| !matches!(option, Some(Opt::Mana { .. }))) {
        paid.insert(next);
        return pick_outlet(s, t, sink, permanent, ability, printed, paid);
    }
    let color = super::types::answered(option);
    let Some(made) = Made::chosen(printed, outlet.first, color) else {
        let first = outlet.first.with(color);
        return choose_colors(s, t, sink, permanent, ability, printed, paid, first);
    };
    let of = (permanent, super::shared::activator(s, t, slot, printed));
    activate_outlet(s, t, sink, of, ability, printed, paid, made, None)
}

/// Activates the outlet mana ability `ability` of the permanent in `slot`, its cost taking the
/// objects in `paid` and adding `made`, in the middle of a payment (see CR 605.3a): the
/// payment's steps chose both.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn activate_paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    paid: Bitboard<L::Slot>,
    made: Made,
    product: Option<Product>,
) -> Result<(), Full> {
    let permanent = s.permanent_at(slot).expect("an outlet on the battlefield");
    let printed = s
        .abilities(t, slot)
        .find(|&(a, _)| a == ability)
        .map(|(_, a)| a)
        .expect("the outlet ability chosen");
    let of = (permanent, s.controller(slot));
    activate_outlet(s, t, sink, of, ability, printed, paid, made, product)
}

/// Replacement outcomes for an outlet. `None` lets the ordinary activation apply any
/// fixed multiplier or triggered additions.
pub(crate) fn products<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
    paid: Bitboard<L::Slot>,
) -> Result<Vec<Option<Product>>, Full> {
    if t.can(Capability::ManaReplacementOrder)
        && s.has_mana_changes()
        && (a.cost().does(CostAction::Tap)
            || changes::colored_becomes(s, t, s.controller(slot)).is_some())
    {
        let tapped = a.cost().does(CostAction::Tap);
        let changes = changes::of_cost(s, t, (s.controller(slot), slot), tapped)?;
        if changes.can_replace() {
            return Ok(changes
                .products((amount(s, t, a, paid), kinds_taking(s, t, a, paid)))
                .into_iter()
                .flat_map(Product::each_kind)
                .map(Some)
                .collect());
        }
    }
    Ok(vec![None])
}

/// Pays the cost of the outlet mana ability of the permanent `of`, which the player beside it
/// activates, and adds its mana in one event group (see CR 605.3b).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn activate_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    of: (Permanent<L>, Seat),
    ability: ObjectAbility,
    printed: &'static Ability,
    paid: Bitboard<L::Slot>,
    made: Made,
    product: Option<Product>,
) -> Result<(), Full> {
    sink.together();
    let done = event::as_one_event(s, t, sink, |s, sink| {
        activate_outlet_whole(s, t, sink, of, ability, printed, paid, made, product)
    });
    sink.apart();
    done
}

/// The way to pay the cost of `printed` that `taken` pays: the one that takes objects of their
/// zone, or the only one of a cost that takes none.
fn way_paid<L: Layout>(
    s: &State<L>,
    printed: &Ability,
    taken: Bitboard<L::Slot>,
) -> (CostAction, Chosen) {
    let zone = (taken.min(|slot| slot)).map(|one| s.object(one).zone());
    outlet_part(printed)
        .and_then(|cost| (cost.ways()).find(|(_, way)| zone.is_none_or(|zone| zone == way.zone)))
        .expect("an outlet mana ability and what pays it")
}

/// The place of `ability` on its own object's face, or the first place for one that an effect
/// gave the object, which has none there.
fn index_on_face(ability: ObjectAbility) -> AbilityIx {
    match ability {
        ObjectAbility::Own(i) | ObjectAbility::Merged(_, i) => i,
        ObjectAbility::Granted(_) | ObjectAbility::Lent(..) | ObjectAbility::CardGrant(_) => {
            AbilityIx::new(0)
        }
    }
}

/// Pays what the cost of the outlet `printed` of the permanent in `slot` takes besides `{T}`: the
/// objects in `taken` by the way `(action, chosen)`, and then the permanent itself where it is
/// sacrificed too.
#[allow(clippy::too_many_arguments)]
fn pay_parts<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    printed: &Ability,
    controller: Seat,
    taken: Bitboard<L::Slot>,
    (action, chosen): (CostAction, Chosen),
) -> Result<(), Full> {
    match action {
        CostAction::Sacrifice | CostAction::Exile | CostAction::Discard | CostAction::Untap => {
            crate::casting::parts::pay_with_all(s, t, sink, action, &chosen, controller, taken)?;
        }
        CostAction::Tap => {
            for one in taken.one_per_stack().sorted(|slot| slot) {
                if let Some(target) = s.permanent_at(one) {
                    event::tap_together(s, t, sink, target)?;
                    let source = s.object_ref(slot);
                    crate::casting::parts::note_tapped_for_mana_ability(s, t, source, one)?;
                }
            }
        }
        CostAction::Reveal
        | CostAction::RevealChoice
        | CostAction::RevealChosenOpponent
        | CostAction::RemoveCounter(_)
        | CostAction::RemoveCounters(..)
        | CostAction::RemoveCountersFromOne
        | CostAction::PutCounters(..)
        | CostAction::PutXCounters(_)
        | CostAction::Choose
        | CostAction::Exert
        | CostAction::Unattach
        | CostAction::Process
        | CostAction::PutExiledWithThis
        | CostAction::ExileAny
        | CostAction::ExileFromOneGraveyard
        | CostAction::Bottom
        | CostAction::PutOnTop
        | CostAction::BeamUp { .. }
        | CostAction::ReturnToHand => {
            unreachable!("an outlet cost takes a permanent or cards of a hand or graveyard")
        }
    }
    if printed.cost().parts().iter().any(CostPart::is_forage) {
        crate::casting::raise_foraged(s, t, controller)?;
    }
    if printed.cost().does(CostAction::Sacrifice) {
        event::move_one(s, t, sink, slot, Zone::Graveyard, event::Reason::Sacrifice)?;
    }
    Ok(())
}

/// [`keep_waiting_sources`] for the outlet in `slot` whose cost takes `taken`. Returns the
/// permanents it asked about, whose rows go if the cost left them in place.
fn keep_taken_sources<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    printed: &Ability,
    slot: L::Slot,
    taken: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut moving = taken;
    if printed.cost().does(CostAction::Sacrifice) {
        moving.insert(slot);
    }
    keep_waiting_sources(s, t, moving)?;
    Ok(moving)
}

/// Keeps what each permanent in `moving` is, where it is the source of an ability on the stack
/// and a mana ability's cost is about to move it: the ability goes on without it (see [CR
/// 113.7a]), and reads what it was (see [CR 608.2h]): "the effect uses the object's last known
/// information."
///
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(super) fn keep_waiting_sources<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moving: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let mut permanents = s.permanents_in(moving);
    while let Some(permanent) = s.next_permanent(&mut permanents) {
        if (s.stack().iter()).any(|entry| entry.source() == Some(permanent.into())) {
            s.record_last_known(t, permanent)?;
        }
    }
    Ok(())
}

/// Permanents that paying the outlet's cost moves off the battlefield before the ability resolves.
fn removed_by_cost<S: crate::ids::SlotId>(
    slot: S,
    printed: &Ability,
    taken: Bitboard<S>,
    (action, chosen): &(CostAction, Chosen),
) -> Bitboard<S> {
    let mut removed = if removes_a_permanent(*action, chosen) {
        taken
    } else {
        Bitboard::EMPTY
    };
    if printed.cost().does(CostAction::Sacrifice) {
        removed.insert(slot);
    }
    removed
}

/// Live mana changes and replacement product for activating an outlet, dropping triggered
/// mana-adding abilities whose source permanent the cost moves off the battlefield.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn outlet_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (controller, slot): (Seat, L::Slot),
    printed: &'static Ability,
    taken: Bitboard<L::Slot>,
    way: &(CostAction, Chosen),
    amount: u64,
    tapped: bool,
    product: Option<Product>,
) -> Result<Option<(super::changes::MatchingChanges<L::Slot>, Product)>, Full> {
    if !(t.can(Capability::ManaChanges) && s.has_mana_changes()) {
        return Ok(None);
    }
    let removed = removed_by_cost(slot, printed, taken, way);
    let changes = super::changes::of_cost_without(s, t, (controller, slot), tapped, removed)?;
    let product = if let Some(product) = product {
        product
    } else {
        let kinds = kinds_taking(s, t, printed, taken);
        changes.choose(s, t, sink, (controller, slot), (amount, kinds))?
    };
    Ok(Some((changes, product)))
}

#[allow(clippy::too_many_arguments)]
fn activate_outlet_whole<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (permanent, controller): (Permanent<L>, Seat),
    ability: ObjectAbility,
    printed: &'static Ability,
    paid: Bitboard<L::Slot>,
    made: Made,
    product: Option<Product>,
) -> Result<(), Full> {
    let permanent = crate::zones::tokens::stack::split_permanent(s, sink, permanent)?;
    let mut taken = Bitboard::EMPTY;
    for one in paid.one_per_stack().sorted(|slot| slot) {
        taken.insert(crate::zones::tokens::stack::split_one(s, sink, one)?);
    }
    let slot = permanent.slot();
    // Priority marks the use as the activation begins, and a payment marks it here.
    if !super::limits::used_up(s, t, slot, ability, printed) {
        super::limits::mark_used(s, t, slot, ability, printed)?;
    }
    let source = permanent.into();
    // A source that stays keeps no row, as its characteristics can still be read from it (see
    // CR 608.2h): "the effect uses the current information of that object if it's in the public
    // zone it was expected to be in".
    if printed.cost().does(CostAction::Sacrifice) || taken.contains(slot) {
        super::remembered::keep_source(s, t, permanent)?;
    }
    let words = s.ability_words(t, slot, ability);
    let (card, face) = s.definition(slot).record(t);
    let way = way_paid(s, printed, taken);
    let amount = amount(s, t, printed, taken);
    // Read before a sacrifice moves the source (see CR 106.6).
    let restricted = super::borrowed::restricted(s, t, (controller, slot), printed, &words)?;
    let tapped = printed.cost().does(CostAction::Tap);
    let changed = outlet_changes(
        s,
        t,
        sink,
        (controller, slot),
        printed,
        taken,
        &way,
        amount,
        tapped,
        product,
    )?;
    let mut watched = resolved::begin(s, t, controller, slot, tapped)?;
    if tapped {
        event::tap_together(s, t, sink, permanent)?;
    }
    super::production::pay_life_added(s, t, sink, controller, permanent)?;
    let moving = keep_taken_sources(s, t, printed, slot, taken)?;
    pay_parts(s, t, sink, slot, printed, controller, taken, way)?;
    // So do the rows of the permanents that were only tapped.
    s.forget_current_sources(moving);
    // The row kept above goes if the source stayed, only tapped or with another permanent
    // sacrificed.
    if s.permanent(source).is_some() {
        s.forget_current_sources(core::iter::once(slot).collect());
    }
    let index = index_on_face(ability);
    let activation = || PendingTrigger {
        of: AbilityRef {
            source: Some(source),
            controller: controller.into(),
            ability: TriggeredAbility::own(index),
            card,
            face,
        },
        ..PendingTrigger::default()
    };
    let color = made.color;
    if printed.is_for_chosen_player() {
        let (activation, made) = (activation(), (made, amount));
        return for_chosen::add(
            s, t, sink, activation, printed, words, made, changed, watched,
        );
    }
    if let Some(mut units) = units(printed, restricted.is_some(), made, amount) {
        // An effect may make the ability add other mana than it says.
        if let Some(mana) = changed.as_ref().and_then(|(_, product)| product.mana) {
            units = vec![(ManaColor::ALL[lowest_kind(mana.colors)], mana.amount)];
        } else if let Some((_, product)) = &changed {
            product.recolor_units(&mut units);
        }
        crate::coverage::hit(printed);
        let altered = changed.unwrap_or_default();
        let to = (source, controller);
        if let Some(watched) = watched {
            let made = units
                .iter()
                .fold(0, |sum: u64, &(_, n)| sum.saturating_add(n));
            let total = made.checked_mul(altered.1.multiplier.max(1));
            let kinds = (units.iter().filter(|&&(_, n)| n > 0))
                .fold(0, |kinds, &(color, _)| kinds | 1 << color.index());
            watched.begin_product(s, t, sink, source, total.ok_or(Full::here())?, kinds)?;
        }
        return production::add_fixed(s, t, sink, to, &units, restricted, words, tapped, altered);
    }
    let before = resolved::before_tap(s, t, controller, tapped);
    let mut added = [0; crate::mana::KINDS];
    if let Some((changes, product)) = changed {
        added = resolve_changed(
            s,
            t,
            sink,
            activation,
            printed,
            color,
            Some(words),
            &changes,
            // The outlet's amount, which the ability itself does not say.
            product.replacing(color, amount),
            watched.as_deref_mut(),
        )?;
    } else {
        crate::interpret::mana_ability(s, t, sink, activation, printed, color, Some(words))?;
    }
    let kinds = before.map(|before| resolved::produced_since(s, controller, before, added));
    if let Some(watched) = watched {
        watched.finish(s, t, sink, source)?;
    }
    if let Some(kinds) = kinds {
        crate::stack::trigger::tapped_for_mana(s, t, source, controller, kinds)?;
    }
    Ok(())
}
