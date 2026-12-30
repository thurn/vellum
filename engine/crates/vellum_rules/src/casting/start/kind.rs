//! The kind of spell an offer lets a card be cast as ([`vellum_card::CastTerms::spell`]):
//! "you may cast a permanent spell from your hand".
//!
//! Implements: none. The start module declares the rules of offers to cast (CR 608.2g).

use vellum_card::{Comparison, Filter, Stat, StatValue, Words};

use crate::bitboard::Bitboard;
use crate::card::{Face, FaceIx, Types};
use crate::continuous::rule_change::accepts;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::{Layout, Queue};
use crate::state::State;
use crate::table::GameTable;

/// What `kind` compares a spell with, read as the offer is made and passed to [`retain_kind`]: the
/// card types of the objects a spell that "shares a card type with it" shares one with, as they
/// are or last were, or the number that a "mana value equal to" names. No mana value equals a
/// number below 0, which becomes a number no spell has.
pub(super) fn compared_with<L: Layout>(run: &Run<'_, '_, L>, kind: &Filter) -> Result<u64, Full> {
    if let Some(amount) = kind.reads_amount() {
        return Ok(u64::try_from(run.scene().value(*amount)?).unwrap_or(u64::MAX));
    }
    Ok((kind.shares_card_type_with())
        .map_or(0, |objects| run.scene().types_among(objects).0.into()))
}

/// Keeps the options of `options` that cast a spell of `kind`, and passing. `x` is what the kind
/// compares the spell with ([`compared_with`]). As
/// [CR 601.3e](https://yawgatog.com/resources/magic-rules/#R6013e) says, "If a rule or effect
/// states that only an alternative set of characteristics or a subset of characteristics are
/// considered to determine if a card or copy of a card is legal to cast, those alternative
/// characteristics replace the object’s characteristics prior to determining whether the
/// player may begin to cast it." So each face is read as the spell it would be, whatever the
/// card is. A land is played, not cast, so no kind of spell covers it.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face an option would cast"
)]
pub(super) fn retain_kind<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: crate::ids::Seat,
    options: &mut L::Queue<Opt<L>, OPTIONS>,
    kind: Filter,
    x: u64,
) {
    options.retain(|option| {
        if let Opt::Cast { slot, how } = *option {
            let face = how.face();
            // See CR 406.3b: "A player may cast such a spell only if they are allowed to
            // look at the face-down card in exile and if the resulting spell has the
            // specified qualities."
            let object = s.object(slot);
            if object.zone() == crate::state::Zone::Exile
                && object.face().is_face_down()
                && !s.may_look_in_exile(player, slot)
            {
                return false;
            }
            s.card_def(t, slot).is_some_and(|def| {
                let printed = def.face(face);
                let settled = super::super::costs::defined_x::settled(s, t, player, slot, printed);
                let printed = settled.as_ref().unwrap_or(printed);
                is_kind(s, t, slot, (face, printed), kind, x)
            })
        } else {
            matches!(option, Opt::Pass)
        }
    });
}

/// Whether the spell of the face at `index` of the card in `slot` passes `kind`, for a term that
/// says something of one kind of spell alone ([`vellum_card::CastTerms::exiled_if`]).
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn casts_kind<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    index: FaceIx,
    kind: Filter,
) -> bool {
    s.card_def(t, slot)
        .is_some_and(|def| is_kind(s, t, slot, (index, def.face(index)), kind, 0))
}

/// Whether the spell that `face` of the card in `slot`, at `index`, would be passes `kind`.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "every other filter the card check admits reads the face alone"
)]
fn is_kind<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (index, face): (FaceIx, &Face),
    kind: Filter,
    x: u64,
) -> bool {
    let is = |kind| is_kind(s, t, slot, (index, face), kind, x);
    match kind {
        Filter::Not(inner) => !is(*inner),
        Filter::All(kinds) => kinds.iter().all(|&kind| is(kind)),
        Filter::AnyOf(kinds) => kinds.iter().any(|&kind| is(kind)),
        // A creature spell also has the creature types its card has wherever it is, as a
        // changeling has every one (see CR 702.73a).
        Filter::SubtypeWord(word) => {
            accepts(kind, face, x)
                || face.types.intersects(Types::CREATURE.union(Types::KINDRED))
                    && s.has_subtype(t, slot, word.read(&Words::NONE))
        }
        // The names the spell would have: one half's of a split card, or both halves' of one cast
        // fused, which are those the card has in a hand (see CR 709.4d).
        Filter::SameNameAsSpellCastThisTurn => {
            let card = s.copiable(slot);
            let fused = index == FaceIx::FUSED;
            let spell = if fused { card } else { card.turned(t, index) };
            s.shares_name_with_cast(t, spell.names(t).into())
        }
        // "Mana value equal to 1 plus ...", of the spell the face would be. X is 0 in a spell cast
        // without paying its mana cost (see CR 107.3b), and in one not yet cast.
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::Equal,
            value: StatValue::Amount(_),
        } => face.cost.mana_value_with_x(0) == x,
        // "With mana value less than or equal to that damage", of the spell the face would be.
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::AtMost,
            value: StatValue::Amount(_),
        } => face.cost.mana_value_with_x(0) <= x,
        _ => accepts(kind, face, x),
    }
}

/// The cards of `cards` "whose mana cost could be paid by some amount of, or all of, the mana
/// you spent on {X}" ([`crate::casting::spent_pays`]), the mana `spent`. Out of line: only an
/// offer limited by it comes here.
#[cold]
#[inline(never)]
pub(super) fn within_spent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    spent: crate::state::ManaAmounts,
) -> Bitboard<L::Slot> {
    let spent = spent.map(u32::from);
    cards.filter(|slot| {
        // A split card's mana cost is both halves' combined (see CR 709.4b).
        s.card_def(t, slot).is_some()
            && crate::casting::spent_pays(s.copiable(slot).mana_cost(t), spent)
    })
}

/// The cards of `cards` that have suspend, which alone may be cast for a suspend cost
/// ([`vellum_card::CastSubstitute::SuspendCost`]).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card could be cast as"
)]
pub(super) fn with_suspend_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    cards.filter(|slot| {
        s.card_def(t, slot)
            .is_some_and(|def| def.faces.iter().any(|face| face.suspend_cost().is_some()))
    })
}
