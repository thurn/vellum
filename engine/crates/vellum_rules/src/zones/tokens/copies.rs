//! Token copies of objects ([`create_copies_instruction`]), including copy exceptions that halve
//! last-known power and toughness ([`CopyChange::HalfLastPowerToughnessUp`]) or take the totals of
//! a chosen group ([`CopyChange::GroupPowerToughness`]).
//!
//! Implements: none. Token creation is declared by the parent module.

use vellum_card::{
    Amount, Arrival, CopyChange, CostAction, ExceptIx, Objects, Players, TriggerEvent, Words,
};
use vellum_kernel::Number as _;
use vellum_kernel::memos::Inherited;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::together::{Kinds, add_kind, create_for, host_left};
use crate::additions::{Addition, DefinedStat};
use crate::card::{FaceAbility, FaceIx, Stop};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::query::Copiable;
use crate::state::{LastKnown, Zone};
use crate::table::GameTable;

/// Whether `addition` reads the copied object's last known power and toughness.
#[inline]
fn uses_last_pt<C: crate::ids::CardId>(addition: Option<Addition<C>>, table: &GameTable) -> bool {
    addition.is_some_and(|addition| {
        addition
            .changes(table)
            .contains(&CopyChange::HalfLastPowerToughnessUp)
    })
}

/// The last known power and toughness recorded in `row`.
#[inline]
fn row_pt<L: Layout>(row: &LastKnown<L>) -> (L::Pt, L::Pt) {
    (row.derived.power, row.derived.toughness)
}

/// The last known power and toughness of the resolving ability's departed source, if recorded.
#[inline]
fn source_pt<L: Layout>(run: &Run<'_, '_, L>) -> Option<(L::Pt, L::Pt)> {
    let source = run.scene().subject.of.source?;
    Some(row_pt(run.state().last_known(source)?))
}

/// Applies `addition` to the copied values `what`, resolving
/// [`CopyChange::HalfLastPowerToughnessUp`] against `last_pt` as copiable base power and
/// toughness (see CR 707.9b, see CR 608.2h). Each value is halved and rounded up separately.
/// [`CopyChange::GroupPowerToughness`] is resolved against `group_pt` in the same way.
fn apply_exception<L: Layout>(
    what: Copiable<L>,
    addition: Option<Addition<L::Card>>,
    table: &GameTable,
    words: &Words,
    (last_pt, group_pt): (LastPt<L>, Option<(i64, i64)>),
) -> Result<Copiable<L>, Full> {
    let Some(addition) = addition else {
        return Ok(what);
    };
    let changes = addition.changes(table);
    let half_last_pt = changes.contains(&CopyChange::HalfLastPowerToughnessUp);
    let what = if changes == [CopyChange::HalfLastPowerToughnessUp] {
        what
    } else {
        what.with_addition_read(addition, table, words)?
    };
    let half = |value: L::Pt| {
        let n = value.to_i64();
        n.div_euclid(2) + n.rem_euclid(2)
    };
    let defined = if half_last_pt {
        last_pt.map(|(power, toughness)| (half(power), half(toughness)))
    } else {
        group_pt.filter(|_| changes.contains(&CopyChange::GroupPowerToughness))
    };
    if let Some((power, toughness)) = defined {
        return what
            .with_addition(Addition::defined(DefinedStat::Power, power)?)?
            .with_addition(Addition::defined(DefinedStat::Toughness, toughness)?);
    }
    Ok(what)
}

/// The card a resolving ability copies as "this card" where its source was no permanent, as embalm
/// copies the card its cost exiled (see [CR 702.128a]): the card with the ability, which is another
/// than the one that lists the ability where an effect granted it.
///
/// [CR 702.128a]: https://yawgatog.com/resources/magic-rules/#R702128a
pub(super) fn this_card<L: Layout>(run: &Run<'_, '_, L>) -> Copiable<L> {
    let entry = &run.resolution().entry;
    match (entry.ability(), entry.source()) {
        (Some(FaceAbility::Grant(_)), Some(source)) => run.state().printed_card(source.slot),
        _ => Copiable::of_card(entry.card()),
    }
}

/// [`Effect::CreateCopies`](vellum_card::Effect::CreateCopies): "[Player] creates [count] tokens
/// that are copies of [object]" (see [CR 707.2]): "the copy acquires the copiable values of the
/// original object's characteristics". Once the ability's source or what it triggered on leaves,
/// or the effect moves a target, the copy uses last-known information (see CR 608.2h). An exiled
/// token has ceased to exist (see [CR 111.7]) and is copied all the same. A card that an
/// instruction before put into a public zone is copied there (see [CR 400.7j]): "If an effect
/// causes an object to move to a public zone, other parts of that effect can find that object."
/// The outcome is the tokens, which all enter as one event.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
/// [CR 111.7]: https://yawgatog.com/resources/magic-rules/#R1117
/// [CR 400.7j]: https://yawgatog.com/resources/magic-rules/#R4007j
pub(crate) fn create_copies_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    of: Objects,
    count: Amount,
    except: Option<ExceptIx>,
    arrival: Arrival,
) -> Result<Outcome<L>, Stop> {
    // See CR 707.9b: "The final set of values for that characteristic becomes part of the
    // copiable values of the copy." The exception is one the ability's own face lists, and
    // the copy takes it after those of what it copies (see CR 707.9b).
    let table = run.game().table;
    let entry = &run.resolution().entry;
    let addition = except.map(|ix| Addition::listed(table, entry.card(), entry.face(), ix));
    // Its color words read through the text changes of the spell or ability (see CR 612.1).
    let words = run.state().entry_words(entry);
    let count = run.scene().amount(count)?;
    if count.is_zero() {
        return Ok(Outcome::NOTHING);
    }
    let who = run.scene().players(players);
    let mut kinds = Kinds::<L>::default();
    // The permanent they would be attached to has left. An Aura token has nothing to be attached
    // to, so it isn't created (see CR 303.4i). An Equipment enters unattached.
    let without_host = host_left(run, arrival);
    // One copy for each of a group that has nobody in it, whatever the copy is.
    if without_host && arrival.one_for_each_host() {
        return Ok(Outcome::NOTHING);
    }
    let aura = table.subtypes().has(vellum_card::Subtype::Aura);
    let group_pt = run.group_pt();
    let mut copy = |what: Copiable<L>,
                    copies: L::Count,
                    kept: Inherited<L>,
                    last_pt: Option<(L::Pt, L::Pt)>|
     -> Result<(), Full> {
        let kept = inherited(table, what, kept);
        let pt = (last_pt, group_pt);
        let what = apply_exception(as_copied(table, what), addition, table, &words, pt)?;
        if without_host && aura.of(what.subtypes(table)) {
            return Ok(());
        }
        add_kind(&mut kinds, what, copies, kept)
    };
    let mut originals = run.permanents(of);
    if originals.is_empty() {
        collect_departed_source(run, table, of, count, &mut copy)?;
    }
    // A copy with the totals of a group is of one creature chosen from it, never of a whole stack.
    let one_of_group = addition.is_some_and(|addition| {
        (addition.changes(table)).contains(&CopyChange::GroupPowerToughness)
    });
    // "A copy of that token" is of one token, where each token of the stack triggered for itself.
    let one_of_stack = L::Multiplicity::SUPPORTED
        && of == Objects::TriggeredOn
        && crate::stack::batch::each_token_triggers(run.resolution().ability);
    let scale_by_stack =
        !one_of_group && !one_of_stack && !matches!(of, Objects::This | Objects::AttachedTo);
    while let Some(object) = run.state().next_permanent(&mut originals) {
        let what = run.state().copiable_to_copy(object.slot());
        let copies = if scale_by_stack {
            of_each(count, run.state().multiplicity(object.slot()))?
        } else {
            count
        };
        let pt = uses_last_pt(addition, table).then(|| {
            (
                run.state().power(table, object.slot()),
                run.state().toughness(table, object.slot()),
            )
        });
        copy(
            what,
            copies,
            run.state().inherited(table, object.slot()),
            pt,
        )?;
    }
    collect_non_battlefield_and_moved(run, of, count, &mut copy)?;
    let created = create_for(run, who, kinds.as_slice(), arrival)?;
    let outcome = super::created(run, created)?;
    run.keep_created(outcome.objects);
    Ok(outcome)
}

/// A copied object's last known power and toughness, when available.
type LastPt<L> = Option<(<L as Layout>::Pt, <L as Layout>::Pt)>;

/// Callback recording one batch of token copies to create.
type CopyCollector<'a, L> = &'a mut dyn FnMut(
    Copiable<L>,
    <L as Layout>::Count,
    Inherited<L>,
    LastPt<L>,
) -> Result<(), Full>;

/// Collects copies of a source, triggered-on object, or Aura host that left the battlefield
/// before resolution (see CR 608.2h).
fn collect_departed_source<L: Layout>(
    run: &Run<'_, '_, L>,
    table: &GameTable,
    of: Objects,
    count: L::Count,
    copy: CopyCollector<'_, L>,
) -> Result<(), Full> {
    if matches!(of, Objects::This) {
        let (what, kept) = (run.scene().departed_source_row()).map_or_else(
            || (this_card(run), Inherited::NOTHING),
            |row| (row.copiable, row.inherited),
        );
        copy(what, count, kept, source_pt(run))?;
    }
    if matches!(of, Objects::TriggeredOn | Objects::TriggeringSpellTarget) {
        if let Some(row) = run.scene().departed_triggered_on_row() {
            copy(row.copiable, count, row.inherited, Some(row_pt(row)))?;
        } else if of == Objects::TriggeredOn
            && let Some(what) = discarded_triggered_on(run, table)
        {
            copy(what, count, Inherited::NOTHING, None)?;
        }
    }
    // If an Aura and its host left together, the Aura was still attached as it left.
    // An Aura that left later for being unattached has no such host.
    if of == Objects::AttachedTo
        && let Some(source) = run.scene().subject.of.source
        && !run.state().is_present(source)
        && let Some(host) = run.state().departed_host(source)
    {
        copy(host.copiable, count, host.inherited, Some(row_pt(host)))?;
    }
    Ok(())
}

/// Collects copies of non-battlefield cards, targets this effect moved, and departed entrants.
fn collect_non_battlefield_and_moved<L: Layout>(
    run: &Run<'_, '_, L>,
    of: Objects,
    count: L::Count,
    copy: CopyCollector<'_, L>,
) -> Result<(), Full> {
    // "The exiled card", which the ability's cost took and which has left exile since, or "the
    // sacrificed creature", which left the battlefield as the cost was paid, as it last was there
    // (see CR 608.2h). A card in exile that was chosen as X was announced may have left too.
    if matches!(
        of,
        Objects::Paid(CostAction::Exile | CostAction::Sacrifice | CostAction::Choose)
    ) && let Some(paid) = run.scene().paid_object()
        && !run.state().is_present(paid)
        && let Some(row) = run.state().last_known(paid)
    {
        copy(row.copiable, count, row.inherited, None)?;
    }
    // The cards an instruction before moved (see CR 400.7j), cards exiled with this object
    // (see CR 607.2a), cards exiled by the ability's cost (see CR 608.2k), matching cards in
    // exile, and targeted cards in a graveyard or in exile (see CR 707.2): "When copying an
    // object, the copy acquires the copiable values of the original object’s characteristics".
    if matches!(
        of,
        Objects::Those
            | Objects::Matching(&Objects::Those, _)
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::Paid(CostAction::Exile | CostAction::Choose)
            | Objects::Target(_)
            | Objects::All {
                zone: Zone::Exile,
                ..
            }
    ) {
        let cards = (run.scene().objects(of)).filter(|slot| {
            let zone = run.state().object(slot).zone();
            if matches!(of, Objects::Target(_)) {
                matches!(zone, Zone::Exile | Zone::Graveyard)
            } else {
                zone != Zone::Battlefield
            }
        });
        for card in run.state().unstacked(cards).sorted(|card| card) {
            let what = run.state().copiable(card);
            copy(what, count, Inherited::NOTHING, None)?;
        }
    }
    // The targets this effect has moved, in the order they were chosen.
    for known in run.scene().moved(of) {
        if let Some(what) = known.copiable {
            copy(
                what,
                count,
                known.inherited,
                Some((known.power, known.toughness)),
            )?;
        }
    }
    // The permanents that entered together and have left since, as they last existed.
    if matches!(of, Objects::Carried) {
        for (what, x, n) in run.scene().departed_entrants() {
            copy(what, of_each(count, n)?, Inherited::x(x), None)?;
        }
    }
    Ok(())
}

/// Copiable values of the card a discard trigger is about, read from its card values even if it
/// left the graveyard before resolution, without picking up battlefield copy effects
/// (see CR 707.2; see CR 608.2h).
fn discarded_triggered_on<L: Layout>(
    run: &Run<'_, '_, L>,
    table: &GameTable,
) -> Option<Copiable<L>> {
    let is_discard = run
        .resolution()
        .entry
        .ability_in(table)
        .is_some_and(|ability| {
            matches!(
                ability.trigger().map(|trigger| trigger.event),
                Some(TriggerEvent::Discards | TriggerEvent::DiscardedByOpponent)
            )
        });
    if !is_discard {
        return None;
    }
    let object = run.scene().subject.info.object?;
    Some(run.state().copiable_of_card(object.slot))
}

/// `count` for each of `n` identical tokens.
pub(super) fn of_each<C: vellum_kernel::UnsignedNumber>(count: C, n: u64) -> Result<C, Full> {
    if n == 1 {
        return Ok(count);
    }
    let total = (count.to_u64().saturating_mul(n)).min(vellum_kernel::stacks::MAX_MULTIPLICITY);
    C::try_from_u64(total).ok_or(Full::here())
}

/// The values a copy takes of an object whose copiable values are `what`: not its flipped
/// status, nor that it is bestowed, nor the text of a graveyard's top card that a permanent had as it
/// left ([`Copiable::without_full_text`]). Being bestowed is an effect on the permanent and not a
/// copiable value (see [CR 702.103b]): "it becomes an Aura enchantment and gains enchant
/// creature. ... These effects last until the spell or the permanent it becomes ceases to be
/// bestowed". So a token that copies a bestowed Aura is the enchantment creature its card is.
///
/// [CR 702.103b]: https://yawgatog.com/resources/magic-rules/#R702103b
#[allow(
    clippy::disallowed_methods,
    reason = "whether the face is a bestowed one is asked of the values copied"
)]
pub(crate) fn as_copied<L: Layout>(t: &GameTable, what: Copiable<L>) -> Copiable<L> {
    let what = (what.without_full_text(t)).with_flipped_status(t, false);
    if what.face(t).is_bestowed() {
        what.turned(t, FaceIx::FRONT)
    } else {
        what
    }
}

/// What a copy of a permanent takes of `remembered`, what the permanent remembers, where the
/// permanent's copiable values are `what`. It takes the X of an X/X token
/// (`Ability::sized_by_x`), whose size its creator defined as a copiable value (see [CR 707.2]):
/// "When copying an object, the copy acquires the copiable values of the original object's
/// characteristics", or that of a planeswalker whose starting loyalty a copy effect set
/// ([`Copiable::starts_with_loyalty_x`]). Any other permanent's X is its spell's, which a copy does
/// not have. It takes the creator of a token whose ability names it (see [CR 201.5a]): "This is
/// also true if the second ability is copied onto a new object." It takes the exiled cards of a
/// token created with their abilities, which are among the token's copiable values, but not those
/// that a card's own ability exiled.
///
/// [CR 201.5a]: https://yawgatog.com/resources/magic-rules/#R2015a
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[allow(
    clippy::disallowed_methods,
    reason = "whether the copiable values read what the permanent remembers is printed on their face"
)]
pub(crate) fn inherited<L: Layout>(
    t: &GameTable,
    what: Copiable<L>,
    remembered: Inherited<L>,
) -> Inherited<L> {
    let face = what.face(t);
    let sized = (face.abilities.iter()).any(vellum_card::Ability::is_sized_by_x);
    let x = if sized || what.starts_with_loyalty_x(t) {
        remembered.x
    } else {
        L::Count::ZERO
    };
    let creator = (remembered.creator).filter(|_| face.names_creator());
    let exiled = (remembered.exiled).filter(|_| t.is_handed_exiled(what.record(t).0));
    Inherited { x, creator, exiled }
}
