//! The abilities lent to each permanent, checked against the static abilities that lend them
//! without using [`State::grant_rows`]: the effects are put in order here (see [CR 613.8])
//! by applying each to plain lists.
//!
//! Implements: none. Checks the lent abilities against a reference calculation.
//!
//! [CR 613.8]: https://yawgatog.com/resources/magic-rules/#R6138

use vellum_card::{Filter, Lends, Lent, LentFrom, Words, Zone};

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, Modification, ObjectAbility, Objects};
use crate::filter::Evaluate;
use crate::ids::{CardId, SlotId};
use crate::invariants::{At, Violation};
use crate::layout::{Layout, Queue};
use crate::state::{LayerChange, LinkKind, Permanents, State};
use crate::table::GameTable;

use super::check;
use super::grants::affects;

/// One lent ability's identity: the index of the card that prints it, its face's index and the
/// ability's number on that face ([`vellum_card::FaceAbility::number`]).
type LentKey = (usize, u8, u8);

/// A lent ability and its identity.
type Loan = (LentKey, &'static Ability);

/// What each permanent was lent, by its place on the battlefield.
type Loans = Vec<Vec<Loan>>;

/// The effect of one static ability that lends abilities.
struct Lender<L: Layout> {
    from: L::Slot,
    lent: Vec<&'static Lent>,
    /// The places on the battlefield of the permanents it lends to.
    to: Vec<usize>,
}

/// The most abilities one effect lends in a game the reference reads. The engine numbers a few
/// more, and drops the rest.
const MOST: usize = 200;

/// The abilities lent to each permanent, against those [`reference_loans`] finds.
pub(super) fn check_loans<L: Layout>(s: &State<L>, t: &GameTable) -> Result<(), Violation> {
    let Some(expected) = reference_loans(s, t) else {
        return Ok(());
    };
    for (&slot, loans) in s.battlefield().iter().zip(expected) {
        let mut expected: Vec<LentKey> = loans.into_iter().map(|(key, _)| key).collect();
        let mut found: Vec<LentKey> = (s.abilities(t, slot))
            .filter_map(|(ability, _)| s.lent_ability(t, slot, ability))
            .map(|(card, face, index, _)| (card.index(), face.get(), index.number()))
            .collect();
        vellum_kernel::sorting::sort(&mut expected);
        vellum_kernel::sorting::sort(&mut found);
        check(
            found == expected,
            "lent abilities differ from the static abilities that lend them",
            Some(At::Slot(slot.index())),
        )?;
    }
    Ok(())
}

/// What each permanent on the battlefield is lent once every lending effect has applied, each
/// after those it depends on, or in timestamp order within a loop (see [CR 613.8b]): "If several
/// dependent effects form a dependency loop, then this rule is ignored and the effects in the
/// dependency loop are applied in timestamp order." `None` where the reference cannot say.
///
/// [CR 613.8b]: https://yawgatog.com/resources/magic-rules/#R6138b
#[allow(
    clippy::disallowed_methods,
    reason = "an effect that lends one card lends what its printed front face says"
)]
fn reference_loans<L: Layout>(s: &State<L>, t: &GameTable) -> Option<Loans> {
    let mut loans: Loans = s.battlefield().iter().map(|_| Vec::new()).collect();
    // An effect that lends one card reads nothing another lends, so each applies first.
    for (_, on, change) in s.layer_effects() {
        let LayerChange::LendCard {
            card, which, one, ..
        } = change
        else {
            continue;
        };
        for (loans, &slot) in loans.iter_mut().zip(s.battlefield()) {
            let affects = match on {
                Permanents::One(object) => object.slot == slot && s.is_current(object),
                Permanents::Set(set) => s.locked_in(set).contains(slot),
            };
            if affects && let Some(one) = one {
                let key = (card.index(), one.face.get(), one.ability.number());
                loans.push((key, t.def(card).face(one.face).ability(one.ability)));
            } else if affects {
                let printed = (0u8..).zip(t.def(card).front().abilities);
                loans.extend(
                    printed
                        .filter(|(_, a)| is_lent(which, a))
                        .map(|(i, a)| ((card.index(), 0, i), a)),
                );
            }
        }
    }
    let mut waiting = lenders(s, t)?;
    let lost: Vec<_> = (s.layer_effects())
        .filter_map(|(e, on, change)| {
            if let LayerChange::LoseThisAbility(lost) = change {
                Some((e.timestamp, on, lost))
            } else {
                None
            }
        })
        .collect();
    // An ability lent after the loss stays, and what a permanent lost it lends no more: the
    // reference reads only a loss after every loan, from permanents that lend nothing on.
    if let Some(&(first, ..)) = lost.iter().min_by_key(|(timestamp, ..)| *timestamp)
        && (waiting.iter().any(|lender| {
            s.object(lender.from).timestamp() > first
                || (lender.lent.iter()).any(|lent| lent.from.takes_from_permanents())
        }) || s.layer_effects().any(|(e, _, change)| {
            matches!(change, LayerChange::LendCard { .. }) && e.timestamp > first
        }))
    {
        return None;
    }
    while !waiting.is_empty() {
        let mut depends = Vec::new();
        for a in &waiting {
            let now = lends(s, t, a, &loans)?.len();
            let mut on = Vec::new();
            for (i, b) in waiting.iter().enumerate() {
                let mut after = loans.clone();
                apply(b, &lends(s, t, b, &loans)?, &mut after);
                // An effect that lends takes nothing away, so what differs is how much there is.
                if !std::ptr::eq(a, b) && lends(s, t, a, &after)?.len() != now {
                    on.push(i);
                }
            }
            depends.push(on);
        }
        let next = (0..waiting.len())
            .find(|&i| depends[i].is_empty())
            .or_else(|| (0..waiting.len()).find(|&i| reaches_itself(&depends, i)))?;
        let effect = waiting.remove(next);
        let given = lends(s, t, &effect, &loans)?;
        apply(&effect, &given, &mut loans);
    }
    for (_, on, lost) in lost {
        let key = (lost.card.index(), lost.face.get(), lost.ability.number());
        for (loans, &slot) in loans.iter_mut().zip(s.battlefield()) {
            let affects = match on {
                Permanents::One(object) => object.slot == slot && s.is_current(object),
                Permanents::Set(set) => s.locked_in(set).contains(slot),
            };
            if affects {
                loans.retain(|&(lent, _)| lent != key);
            }
        }
    }
    Some(loans)
}

/// Whether the effect at `start` depends on itself through the effects it depends on.
fn reaches_itself(depends: &[Vec<usize>], start: usize) -> bool {
    let mut met = vec![false; depends.len()];
    let mut next = depends[start].clone();
    while let Some(i) = next.pop() {
        if !std::mem::replace(&mut met[i], true) {
            next.extend(&depends[i]);
        }
    }
    met[start]
}

/// Lends `given`, what `effect` lends, to each permanent it affects.
fn apply<L: Layout>(effect: &Lender<L>, given: &[Loan], loans: &mut Loans) {
    for &at in &effect.to {
        loans[at].extend(given);
    }
}

/// The effects of the static abilities on the battlefield that lend abilities, in timestamp order.
fn lenders<L: Layout>(s: &State<L>, t: &GameTable) -> Option<Vec<Lender<L>>> {
    let mut found = Vec::new();
    for &from in s.battlefield() {
        for (ability, a) in s.abilities(t, from) {
            let Some(spec) = (a.layer()).filter(|_| a.zones().contains(Zone::Battlefield)) else {
                continue;
            };
            let lent: Vec<&'static Lent> = (spec.modifications.iter())
                .filter_map(|m| {
                    if let Modification::Lend(lent) = *m {
                        Some(lent)
                    } else {
                        None
                    }
                })
                .collect();
            if lent.is_empty() {
                continue;
            }
            if !matches!(ability, ObjectAbility::Own(_)) {
                return None;
            }
            let mut to = Vec::new();
            for (at, &slot) in s.battlefield().iter().enumerate() {
                if affects(s, t, from, spec, slot)? {
                    to.push(at);
                }
            }
            found.push(Lender { from, lent, to });
        }
    }
    // A stable sort: the abilities of one permanent stay in the order its card says them.
    found.sort_by_key(|lender| s.object(lender.from).timestamp());
    Some(found)
}

/// What `effect` lends while each permanent has been lent what `loans` says.
fn lends<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    effect: &Lender<L>,
    loans: &Loans,
) -> Option<Vec<Loan>> {
    let from = effect.from;
    let (you, words) = (s.controller(from), s.words_of(from));
    let mut out = Vec::new();
    for spec in &effect.lent {
        if spec.from.takes_from_permanents() {
            lent_by_permanents(s, t, from, &words, spec, loans, &mut out)?;
        } else {
            lent_by_cards(s, t, from, you, &words, spec, &mut out)?;
        }
    }
    (out.len() <= MOST).then_some(out)
}

/// Appends each ability of a card away from the battlefield that `spec` lends from `from` to `out`.
fn lent_by_cards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    from: L::Slot,
    you: crate::ids::Seat,
    words: &vellum_card::Words,
    spec: &vellum_card::Lent,
    out: &mut Vec<Loan>,
) -> Option<()> {
    let (pool, filter) = match spec.from {
        LentFrom::ExiledWithThis(f) => {
            let source = s.object_ref(from);
            let linked = s.exiled_by_abilities_of(source);
            let (card, _) = s.definition(from).record(t);
            (s.referred_to(t, card, linked), f)
        }
        LentFrom::Graveyards(f) => (s.in_zone(Zone::Graveyard), f),
        LentFrom::Exile(f) => (s.in_zone(Zone::Exile), f),
        LentFrom::ChosenPermanent | LentFrom::Battlefield(_) => {
            unreachable!("permanents are read by the abilities they have")
        }
        LentFrom::LastChosen => (
            s.linked(LinkKind::LastChosen, s.object_ref(from)),
            vellum_card::Filter::Any,
        ),
        LentFrom::LibraryTop(f) => {
            let top = (s.library_cards_from_top(you).next())
                .filter(|&top| s.known_to_all(top) && !s.is_casting_from_library_of(you));
            (top.map_or(Bitboard::EMPTY, Bitboard::single), f)
        }
        LentFrom::DelvePayment => {
            unreachable!("the definition check refuses abilities lent by a delve payment")
        }
        LentFrom::RemovedFromDraft(_) => {
            unreachable!("the definition check refuses abilities lent by a draft's cards")
        }
        LentFrom::Carried => {
            unreachable!("the definition check refuses a carried card in a static ability")
        }
        LentFrom::Target(_) => unreachable!("a static ability has no target"),
    };
    let matching = pool.filter(|c| filter.matches(s, t, c, you, words));
    let ordered = s.in_game_order(t, matching).ok()?;
    for &c in ordered.as_slice() {
        let (l_card, l_face) = s.definition(c).record(t);
        for (ability, a) in s.abilities(t, c) {
            let ObjectAbility::Own(i) = ability else {
                continue;
            };
            if is_lent(spec.which, a) {
                out.push(((l_card.index(), l_face.get(), i.get()), a));
            }
        }
    }
    Some(())
}

/// Whether a lending effect of `which` gives `a`.
fn is_lent(which: Lends, a: &Ability) -> bool {
    // A special action of a permanent is no activated ability (see CR 116.2).
    if a.is_special_action_of_a_permanent() {
        return false;
    }
    match which {
        Lends::NonloyaltyAnyColor => {
            matches!(a.kind(), AbilityKind::Activated | AbilityKind::Mana) && !a.is_loyalty()
        }
        Lends::ActivatedNonMana => a.kind() == AbilityKind::Activated,
        Lends::Activated
        | Lends::ActivatedOnceEachTurn
        | Lends::ActivatedColorAsAny(_)
        | Lends::ActivatedAnyColor => {
            matches!(a.kind(), AbilityKind::Activated | AbilityKind::Mana)
        }
        Lends::ActivatedAndTriggered => matches!(
            a.kind(),
            AbilityKind::Activated | AbilityKind::Mana | AbilityKind::Triggered
        ),
        Lends::Triggered => a.kind() == AbilityKind::Triggered,
        Lends::Loyalty => a.kind() == AbilityKind::Activated && a.is_loyalty(),
    }
}

/// Appends each ability that the permanents on the battlefield lend to `from`: the abilities of
/// its own and the granted ones that each has, and those `loans` says it was lent. `None` for a
/// filter that compares anything but the lender or its name, in a list of filters, with another
/// object.
fn lent_by_permanents<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    from: L::Slot,
    words: &Words,
    spec: &Lent,
    loans: &Loans,
    out: &mut Vec<Loan>,
) -> Option<()> {
    const NOT_ITS_NAME: Filter = Filter::Not(&Filter::SameNameAs(&Objects::This));
    const OTHER: Filter = Filter::Not(&Filter::OneOf(&Objects::This));
    let you = s.controller(from);
    let parts = match spec.from {
        LentFrom::Battlefield(Filter::All(parts)) => parts,
        LentFrom::ChosenPermanent => &[],
        LentFrom::ExiledWithThis(_)
        | LentFrom::Graveyards(_)
        | LentFrom::Exile(_)
        | LentFrom::Battlefield(_)
        | LentFrom::LibraryTop(_)
        | LentFrom::DelvePayment
        | LentFrom::RemovedFromDraft(_)
        | LentFrom::Carried
        | LentFrom::Target(_)
        | LentFrom::LastChosen => return None,
    };
    for (&donor, lent) in s.battlefield().iter().zip(loans) {
        if spec.from == LentFrom::ChosenPermanent && !s.chosen_as_entered(from).contains(donor) {
            continue;
        }
        if spec.which == Lends::Loyalty && donor == from {
            continue;
        }
        let accepted = parts.iter().all(|part| {
            if *part == NOT_ITS_NAME {
                (s.compared_name(t, donor))
                    .is_none_or(|name| s.compared_name(t, from) != Some(name))
                    && !s.share_an_added_name(t, donor, from)
            } else if *part == OTHER {
                donor != from
            } else {
                part.matches(s, t, donor, you, words)
            }
        });
        if !accepted {
            continue;
        }
        let (card, face) = s.definition(donor).record(t);
        for (ability, a) in s.abilities(t, donor) {
            if !is_lent(spec.which, a) {
                continue;
            }
            match ability {
                ObjectAbility::Own(i) => out.push(((card.index(), face.get(), i.get()), a)),
                ObjectAbility::Granted(k) => {
                    let grant = s.granted_ability(donor, k)?;
                    let (face, index) = grant.printed(t);
                    let number = vellum_card::FaceAbility::Grant(index).number();
                    out.push(((grant.card.index(), face.get(), number), a));
                }
                ObjectAbility::Merged(..)
                | ObjectAbility::Lent(..)
                | ObjectAbility::CardGrant(_) => {}
            }
        }
        out.extend((lent.iter()).filter(|(_, a)| is_lent(spec.which, a)));
    }
    Some(())
}
