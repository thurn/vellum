//! The keywords and protections that a resolving effect borrows from permanents: "Creatures you
//! control gain flying until end of turn if a creature you control has flying. The same is true for
//! ... landwalk, protection, trample, and vigilance." Keywords alone may instead be borrowed from
//! cards in graveyards: "... if a creature card in your graveyard has flying."
//!
//! Implements: none. A static ability's are borrowed as the layers apply (`layers::apply`).

use vellum_card::{
    BlockedBy, Filter, Governed, Keywords, LentFrom, Modification, Objects, RuleChange, Types,
    Words, Zone,
};
use vellum_kernel::reference::Permanents;

use super::combat_rules::any_rule_in_force;
use super::{change_rule_about, layers, start_on_set};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::replacement::protection;
use crate::state::{Duration, LayerChange, RuleKind};

/// What an effect borrows, found as it begins.
pub(super) struct Borrowed<L: Layout> {
    /// The keywords, and each protection.
    changes: Vec<LayerChange<L>>,
    /// The landwalks that no keyword names ([`BlockedBy::DefendingPlayerControls`] of a land), each
    /// once, though several permanents have it.
    landwalks: Vec<&'static RuleChange>,
}

/// What `modifications` borrow from the permanents they name ([`Modification::BorrowKeywords`],
/// [`Modification::BorrowProtection`]), if a part of them borrows. It is found once, before any part
/// of the effect begins (see [CR 608.2h]): "If an effect requires information from the game (such as
/// the number of creatures on the battlefield), the answer is determined only once, when the effect
/// is applied." So the effect keeps it when the permanent that had it leaves.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[inline]
pub(super) fn find<L: Layout>(
    run: &mut Run<'_, '_, L>,
    modifications: &[Modification],
) -> Option<Borrowed<L>> {
    let borrows = modifications.iter().any(|part| {
        matches!(
            part,
            Modification::BorrowKeywords { .. } | Modification::BorrowProtection(_)
        )
    });
    borrows.then(|| find_each(run, modifications))
}

#[cold]
#[inline(never)]
fn find_each<L: Layout>(run: &mut Run<'_, '_, L>, modifications: &[Modification]) -> Borrowed<L> {
    let mut found = Borrowed {
        changes: Vec::new(),
        landwalks: Vec::new(),
    };
    for part in modifications {
        if let Modification::BorrowKeywords { keywords, from } = *part {
            let lenders = lenders(run, from);
            let game = run.game();
            let (s, t) = (&*game.state, game.table);
            // A permanent has what the layers gave it, a card in a graveyard what it prints.
            let of_cards = matches!(from, LentFrom::Graveyards(_));
            let had = lenders.one_per_stack().fold(Keywords::NONE, |had, slot| {
                let lends = if of_cards {
                    layers::printed_keywords(s, t, slot)
                } else {
                    s.keywords(t, slot)
                };
                had.union(layers::asked_of(keywords, lends))
            });
            if !had.is_empty() {
                found.changes.push(LayerChange::AddKeywords(had));
            }
            if keywords.contains(Keywords::ANY_LANDWALK) {
                landwalks(run, lenders, &mut found.landwalks);
            }
        } else if let Modification::BorrowProtection(from) = *part {
            let lenders = lenders(run, from);
            let game = run.game();
            (found.changes).extend(protection::lent_by(game.state, game.table, lenders));
        }
    }
    found
}

/// The permanents, or the cards in graveyards, that `from` names, read for the effect's controller.
fn lenders<L: Layout>(run: &mut Run<'_, '_, L>, from: &LentFrom) -> Bitboard<L::Slot> {
    match *from {
        LentFrom::Battlefield(filter) => {
            let zone = Zone::Battlefield;
            run.permanents(Objects::All { zone, filter }).slots()
        }
        LentFrom::Graveyards(filter) => {
            let zone = Zone::Graveyard;
            run.scene().objects(Objects::All { zone, filter })
        }
        LentFrom::ExiledWithThis(_)
        | LentFrom::Exile(_)
        | LentFrom::LastChosen
        | LentFrom::LibraryTop(_)
        | LentFrom::ChosenPermanent
        | LentFrom::DelvePayment
        | LentFrom::RemovedFromDraft(_)
        | LentFrom::Carried
        | LentFrom::Target(_) => {
            unreachable!("the definition check refuses another lender to a resolving effect")
        }
    }
}

/// Adds the landwalks of `lenders` that are no keyword to `found`, those that say the same once (see
/// [CR 702.14c]): "A creature with landwalk can’t be blocked as long as the defending player
/// controls at least one land ... with the specified type or supertype (as in “artifact landwalk”),
/// without the specified type or supertype (as in “nonbasic landwalk”), or with both the specified
/// type or supertype and the specified subtype (as in “snow swampwalk”)."
///
/// [CR 702.14c]: https://yawgatog.com/resources/magic-rules/#R70214c
fn landwalks<L: Layout>(
    run: &mut Run<'_, '_, L>,
    lenders: Bitboard<L::Slot>,
    found: &mut Vec<&'static RuleChange>,
) {
    let game = run.game();
    let (s, t) = (&*game.state, game.table);
    let of_kind = t.rules_of(RuleKind::BlockedBy);
    if of_kind.is_empty() {
        return;
    }
    for lender in lenders.one_per_stack().sorted(|slot| slot) {
        any_rule_in_force(s, t, lender, of_kind, &mut |id, _, _| {
            let rule = t.rule(id);
            if let Some(land) = landwalk(rule)
                && !found.iter().any(|&other| landwalk(other) == Some(land))
            {
                found.push(rule);
            }
            // Each is visited.
            false
        });
    }
}

/// The land that the defending player controls, where `rule` is a landwalk.
fn landwalk(rule: &RuleChange) -> Option<&'static Filter> {
    if let Governed::BlockedBy {
        by: BlockedBy::DefendingPlayerControls(filter),
        ..
    } = rule.what
        && is_land(filter)
    {
        Some(filter)
    } else {
        None
    }
}

/// Whether `filter` accepts only lands, by the card type or by a land type.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "a landwalk names a land by its card type or its land type"
)]
fn is_land(filter: &Filter) -> bool {
    match filter {
        Filter::Types(types) => *types == Types::LAND,
        Filter::SubtypeWord(word) => word.read(&Words::NONE).card_type() == Types::LAND,
        Filter::All(filters) => filters.iter().any(is_land),
        _ => false,
    }
}

/// Starts what an effect borrowed on `permanents`, the set it locked in, for `duration`.
#[cold]
#[inline(never)]
pub(super) fn start<L: Layout>(
    run: &mut Run<'_, '_, L>,
    borrowed: &Borrowed<L>,
    permanents: Permanents<L>,
    duration: Duration,
) -> Result<(), Full> {
    if !borrowed.changes.is_empty() {
        let (game, resolution) = run.resolving();
        start_on_set(game, resolution, permanents, &borrowed.changes, duration)?;
    }
    for rule in &borrowed.landwalks {
        let mut remaining = permanents;
        while let Some(permanent) = run.state().next_permanent(&mut remaining) {
            let (game, resolution) = run.resolving();
            change_rule_about(game, resolution, rule, permanent, duration)?;
        }
    }
    Ok(())
}
