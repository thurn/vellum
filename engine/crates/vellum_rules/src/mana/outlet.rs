//! Outlet mana abilities activated at priority (see [CR 605.3b]): mana abilities whose cost
//! sacrifices, exiles or taps chosen permanents on the battlefield, exiles chosen cards of a
//! graveyard or a hand, or discards one, or whose mana goes to a chosen player ([`for_chosen`]). A
//! mana cost has been paid by the time an activation begins here
//! ([`super::price`]).
//!
//! Implements: none. Offers and carries out outlet activations of CR 605.3.
//!
//! [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, AbilityIx, AbilityKind, Chosen, ChosenKind, CostAction, CostPart, ManaColor,
    ObjectAbility, Prompt, Purpose,
};
use crate::decision::{Candidates, Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{self, Sink};
use crate::state::{
    AbilityRef, FirstColors, OutletPaid, Pending, PendingTrigger, State, TriggeredAbility, Zone,
};
use crate::table::{
    Capability, GameTable, OutletMana, evidence_taken, outlet_mana, outlet_part, outlet_takes,
};
use vellum_card::{Amount, Kinds, Term};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::reference::Permanent;

mod evidence;
pub(super) use evidence::enough;
use evidence::evidence_question;
mod for_chosen;
pub(crate) use evidence::{evidence_options, evidence_question as outlet_evidence, evidence_sets};

use super::KINDS;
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
}

/// Whether tapping the permanent in `slot` adds mana for each of some permanents, such as those with
/// its name ([`vellum_card::Added::TypeProducedPerNamesake`]) or each Elf
/// ([`vellum_card::Added::Counted`]), one of which could be sacrificed first.
/// With no change to mana in force, one AND.
fn counts_others<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.has_mana_changes()
        && super::changes::matching(s, t, slot).is_ok_and(|changes| changes.counts_others)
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

/// The permanents `player` may choose to pay `a`'s outlet cost part: those
/// [`crate::casting::parts::candidates_through`] accepts, excluding `slot` itself when the cost both
/// taps the source (`{T}`) and taps a chosen permanent (a permanent cannot be tapped twice), or takes both off the battlefield.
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
    if (action == CostAction::Tap && a.cost().does(CostAction::Tap))
        || (action != CostAction::Tap && a.cost().does(CostAction::Sacrifice))
    {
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
        .filter(|way| enough(s, t, &way.chosen, way.able))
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
    let player = s.controller(slot);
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
            if paid.count() == takes {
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
            s.count_objects(left) == u64::from(takes - paid.count())
        } else {
            false
        };
        let offered = crate::engine::collapse(s, left);
        if offered.count() != 1 && !only {
            s.ask(Pending::Outlet {
                slot,
                ability,
                paid: OutletPaid::of(paid),
            });
            return Ok(());
        }
        let next = offered.min(|s| s).expect("an outlet offered can be paid");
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
    let kinds = kinds(printed);
    if kinds.is_power_of_two() || printed.is_for_chosen_player() {
        let made = Made::one(ManaColor::ALL[lowest_kind(kinds)]);
        return activate_outlet(s, t, sink, permanent, ability, printed, paid, made, None);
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

/// The kinds of mana the player chooses among as they activate the outlet `a`, a bit per
/// [`ManaColor`]: one bit for an outlet that leaves them no choice.
pub(crate) fn kinds(a: &Ability) -> u8 {
    match outlet_mana(a).expect("an outlet's mana") {
        OutletMana::OneKind { kinds, .. } | OutletMana::ManaValue { kinds, .. } => kinds,
        OutletMana::Each { colors, .. } => colors,
        // Nothing is chosen, so any kind stands for the whole of it.
        OutletMana::Terms(_) => 1,
    }
}

/// How many colors the player chooses apart for one activation of the outlet `a`.
fn colors_chosen(a: &Ability) -> usize {
    match outlet_mana(a) {
        Some(OutletMana::Each { amount, .. }) => amount.into(),
        _ => 1,
    }
}

/// The mana an outlet adds, as its controller chose it: all of one `color`, or one of each color
/// of `first` and one of `color` ([`OutletMana::Each`]).
#[derive(Clone, Copy)]
pub(crate) struct Made {
    first: FirstColors,
    color: ManaColor,
    /// The player who adds it, chosen already with the color they chose, for an ability that has
    /// its controller choose one ([`Ability::is_for_chosen_player`]). `None` where they are asked
    /// for as the ability resolves, and for any other ability.
    to: Option<Seat>,
}

impl Made {
    pub(crate) fn one(color: ManaColor) -> Self {
        Self {
            first: FirstColors::NONE,
            color,
            to: None,
        }
    }

    /// The same mana, added by `player`, whom the controller of the ability chose.
    pub(crate) fn given_to(self, player: Seat) -> Self {
        let to = Some(player);
        Self { to, ..self }
    }

    /// The mana of the outlet `a` with `color` chosen after `first`, or `None` while another color
    /// is still to choose.
    pub(crate) fn chosen(a: &Ability, first: FirstColors, color: ManaColor) -> Option<Self> {
        let to = None;
        (first.count() + 1 == colors_chosen(a)).then_some(Self { first, color, to })
    }

    /// Each mana that the outlet `a` may add with `color` chosen after `first`: one for each set of
    /// the colors still to choose.
    pub(crate) fn completions(a: &Ability, first: FirstColors, color: ManaColor) -> Vec<Self> {
        let mut found = Vec::new();
        let mut open = vec![(first, color, 0)];
        while let Some((first, color, from)) = open.pop() {
            if let Some(made) = Self::chosen(a, first, color) {
                found.push(made);
                continue;
            }
            let first = first.with(color);
            let kinds = kinds(a);
            // Pushed last to first, so that the lowest color is tried first.
            for k in (from..KINDS).rev().filter(|k| kinds & (1 << k) != 0) {
                open.push((first, ManaColor::ALL[k], k));
            }
        }
        found
    }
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
    let player = s.controller(slot);
    let printed = s
        .abilities(t, slot)
        .find(|&(a, _)| a == ability)
        .map(|(_, a)| a)
        .expect("the outlet ability asked about");
    let ways = ways(s, t, player, slot, ability, printed, paid);
    if !outlet.ended
        && let [way] = ways.as_slice()
        && let Some(n) = evidence_taken(&way.chosen)
    {
        let options = evidence_options(s, t, player, n, way.able, paid)?;
        return Ok(evidence_question(player, n, options));
    }
    let most = (ways.iter().map(|way| outlet_takes(&way.chosen)).max()).unwrap_or(0);
    let left = most.saturating_sub(paid.count());
    if left == 0 || outlet.ended {
        return crate::interpret::catalog::decision_among(
            t,
            player,
            ChosenKind::Color,
            Prompt::new(Purpose::ManaColor),
            Bitboard::single(slot),
            |n| {
                matches!(ChosenValue::<L>::of_number(ChosenKind::Color, n),
                    Some(ChosenValue::Color(c)) if c.0 & kinds(printed) != 0)
            },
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
    if let Some(next) = object {
        paid.insert(crate::zones::tokens::stack::split_one(s, sink, next)?);
        return pick_outlet(s, t, sink, permanent, ability, printed, paid);
    }
    let ChosenValue::Color(colors) = crate::interpret::catalog::value(ChosenKind::Color, option)
    else {
        unreachable!("a color among a color's candidates");
    };
    let color = ManaColor::ALL[lowest_kind(colors.0)];
    let Some(made) = Made::chosen(printed, outlet.first, color) else {
        let first = outlet.first.with(color);
        return choose_colors(s, t, sink, permanent, ability, printed, paid, first);
    };
    activate_outlet(s, t, sink, permanent, ability, printed, paid, made, None)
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
    activate_outlet(s, t, sink, permanent, ability, printed, paid, made, product)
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
        && a.cost().does(CostAction::Tap)
    {
        let changes = changes::matching(s, t, slot)?;
        if changes.can_replace() {
            return Ok(changes
                .products(amount(s, t, a, paid))
                .into_iter()
                .flat_map(Product::each_kind)
                .map(Some)
                .collect());
        }
    }
    Ok(vec![None])
}

/// How much mana the outlet `a` adds, its cost taking the objects in `paid`, before any effect
/// changes it. Read before the cost is paid, while the objects are where they were.
fn amount<L: Layout>(s: &State<L>, t: &GameTable, a: &Ability, paid: Bitboard<L::Slot>) -> u64 {
    match outlet_mana(a).expect("an outlet's mana") {
        OutletMana::OneKind { amount, .. } | OutletMana::Each { amount, .. } => amount.into(),
        OutletMana::Terms(terms) => fixed_terms(terms).map(|(_, n)| n).sum(),
        OutletMana::ManaValue { more, .. } => paid_value(s, t, paid).saturating_add(more.into()),
    }
}

/// The mana value of the one object in `paid`.
pub(super) fn paid_value<L: Layout>(s: &State<L>, t: &GameTable, paid: Bitboard<L::Slot>) -> u64 {
    paid.fold(0, |all: u64, slot| {
        all.saturating_add(s.mana_value(t, slot))
    })
}

/// The kind and the amount of each of `terms`, the product of an outlet that leaves no choice
/// ([`OutletMana::Terms`]).
pub(super) fn fixed_terms(terms: &[Term]) -> impl Iterator<Item = (ManaColor, u64)> {
    terms.iter().map(|term| match *term {
        Term {
            kinds: Kinds::Fixed(kind),
            amount: Amount::Fixed(n),
            ..
        } => (ManaColor::ALL[lowest_kind(kind)], u64::from(n)),
        _ => unreachable!("`outlet_mana` accepts only terms of one kind and a fixed amount"),
    })
}

/// The mana the outlet `a` adds as `made` says, `amount` in all, each kind with how much of it,
/// for one that adds it here rather than through its effect: mana of one kind that nothing
/// restricts is `None`.
fn units(a: &Ability, made: Made, amount: u64) -> Option<Vec<(ManaColor, u64)>> {
    Some(match outlet_mana(a).expect("an outlet's mana") {
        OutletMana::OneKind { .. } if a.spend().is_none() => return None,
        OutletMana::OneKind { .. } | OutletMana::ManaValue { .. } => vec![(made.color, amount)],
        OutletMana::Each { .. } => (made.first.iter().chain([made.color]))
            .map(|color| (color, 1))
            .collect(),
        OutletMana::Terms(terms) => fixed_terms(terms).collect(),
    })
}

/// Pays an outlet mana ability's cost and adds its mana in one event group (see CR 605.3b).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn activate_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    paid: Bitboard<L::Slot>,
    made: Made,
    product: Option<Product>,
) -> Result<(), Full> {
    sink.together();
    let done = event::as_one_event(s, t, sink, |s, sink| {
        activate_outlet_whole(s, t, sink, permanent, ability, printed, paid, made, product)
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
        CostAction::Sacrifice | CostAction::Exile | CostAction::Discard => {
            crate::casting::parts::pay_with_all(s, t, sink, action, &chosen, controller, taken)?;
        }
        CostAction::Tap => {
            for one in taken.sorted(|slot| slot) {
                if let Some(target) = s.permanent_at(one) {
                    event::tap_together(s, t, sink, target)?;
                }
            }
        }
        CostAction::Untap
        | CostAction::Reveal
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

#[allow(clippy::too_many_arguments)]
fn activate_outlet_whole<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    paid: Bitboard<L::Slot>,
    made: Made,
    product: Option<Product>,
) -> Result<(), Full> {
    let permanent = crate::zones::tokens::stack::split_permanent(s, sink, permanent)?;
    let mut taken = Bitboard::EMPTY;
    for one in paid.sorted(|slot| slot) {
        taken.insert(crate::zones::tokens::stack::split_one(s, sink, one)?);
    }
    let slot = permanent.slot();
    // Priority marks the use as the activation begins, and a payment marks it here.
    if !super::limits::used_up(s, t, slot, ability, printed) {
        super::limits::mark_used(s, t, slot, ability, printed)?;
    }
    let controller = s.controller(slot);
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
    let restricted = super::remembered::made_by(s, t, slot, printed, &words)?;
    let tapped = printed.cost().does(CostAction::Tap);
    let has_changes = t.can(Capability::ManaChanges) && s.has_mana_changes();
    let changed = if has_changes {
        let changes = super::changes::of_cost(s, t, slot, tapped)?;
        let product = match product {
            Some(product) => product,
            None => changes.choose(s, t, sink, (controller, slot), amount)?,
        };
        Some((changes, product))
    } else {
        None
    };
    let mut watched = resolved::begin(s, t, controller, slot, tapped)?;
    if tapped {
        event::tap_together(s, t, sink, permanent)?;
    }
    super::production::pay_life_added(s, t, sink, permanent)?;
    pay_parts(s, t, sink, slot, printed, controller, taken, way)?;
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
    if let Some(mut units) = units(printed, made, amount) {
        // An effect may make the ability add other mana than it says.
        if let Some(mana) = changed.as_ref().and_then(|(_, product)| product.mana) {
            let color = ManaColor::ALL[lowest_kind(mana.colors)];
            units = vec![(color, mana.amount)];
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
            product,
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
