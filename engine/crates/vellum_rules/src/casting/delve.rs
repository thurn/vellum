//! Delve ([CR 702.66a]): "For each generic mana in this spell's total cost, you may exile a
//! card from your graveyard rather than pay that mana." The part of a spell's cost that delve
//! adds, and how many cards it may take; `parts` pays it.
//!
//! Implements: CR 702.66a, CR 702.66c, CR 607.2q
//!
//! [CR 702.66a]: https://yawgatog.com/resources/magic-rules/#R70266a

use crate::bitboard::Bitboard;
use crate::card::{Castings, Chosen, CostAction, CostPart, Face, FaceIx, Keywords, Measure};
use crate::filter::Filter;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{self, Funds};
use crate::objects::linked::link_by;
use crate::replacement::event::Sink;
use crate::state::{Casting, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_card::Types;
use vellum_card::mana::HybridCounts as _;
use vellum_kernel::layout::PaymentCost;

use super::convoke;
use super::for_objects::ForObjects;
use super::mana_payment::PermanentCost;
use super::parts::candidates;
use super::parts::graveyard::{self, Share};
use super::payment_keywords;
use super::waterbend;

mod shared;
pub(super) use shared::Split;

/// What delve has its spell's caster do rather than pay generic mana
/// ([CR 702.66a]): "For each generic mana in this spell's total cost, you may exile a card
/// from your graveyard rather than pay that mana." A part of no cost printed on a card, which
/// the casting steps name by [`DELVE_PART`].
///
/// [CR 702.66a]: https://yawgatog.com/resources/magic-rules/#R70266a
pub(super) static DELVE: CostPart = CostPart::Chosen(
    CostAction::Exile,
    Chosen {
        zone: Zone::Graveyard,
        filter: Filter::Any,
        other: false,
        measure: Measure::ForGeneric(u8::MAX),
    },
);

/// The index the casting steps give [`DELVE`] among a spell's parts, past any it prints.
pub(super) const DELVE_PART: u8 = u8::MAX;

/// Whether a spell of `face` that `player` casts has delve, of its own or by a rule
/// ([`payment_keywords::of`]). Delve functions only while its spell is on the stack
/// ([CR 702.66a]). A second instance does nothing more ([CR 702.66c]): "Multiple instances of
/// delve on the same spell are redundant."
///
/// [CR 702.66a]: https://yawgatog.com/resources/magic-rules/#R70266a
/// [CR 702.66c]: https://yawgatog.com/resources/magic-rules/#R70266c
pub(super) fn delves<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
) -> bool {
    payment_keywords::of(s, t, player, spell, face).contains(Keywords::DELVE)
}

/// Whether `player` can pay `cost` for casting the card in `slot` as its face `face`, a spell
/// with delve, cast with the options `costs`, exiling cards from their graveyard for its
/// generic mana (CR 702.66a). The rest may be paid with restricted mana the spell accepts,
/// such as mana that may be spent only on creature spells of a chosen type
/// ([`mana::Paying`]). Delve may take only the cards the spell's other parts leave
/// ([`delve_most`]), and a card that could make mana pays in one way or the other ([`Split`]). The
/// permanents in `kept`, which another part of the cost taps, pay for none of
/// it, and the mana leaves the other parts in `rest` payable.
#[allow(clippy::too_many_arguments)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn delve_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    costs: Castings,
    cost: ForObjects<L>,
    paying: mana::Paying<L>,
    kept: Bitboard<L::Slot>,
    rest: convoke::Rest<'_, L>,
) -> bool {
    let cards = delve_candidates(s, t, player, slot);
    let face_ref = s.copiable(slot).turned(t, face).face(t);
    let most = delve_most(s, t, player, slot, face_ref, costs, cards);
    let part = convoke::part_of(s, t, player, slot, face_ref);
    Split::before_picks(cards, most).pays(s, t, player, &|most, gone| {
        let held = rest.held | gone;
        if let Some(part) = part {
            let left = cost.left(after_delving::<L>(cost.cost, most));
            let rest = convoke::Rest { held, ..rest };
            return convoke::convoke_pays(s, t, funds, player, part, left, paying, kept, rest);
        }
        let exclude = kept | held;
        cost.pays_with_substitutes(s, t, funds, most, cards, exclude, paying)
            && rest.other.is_none_or(|other| {
                let left = cost.left(after_delving::<L>(cost.cost, most));
                mana_leaves(s, t, other, left, exclude, paying)
            })
    })
}

/// Whether mana alone can pay `cost`, what delve leaves of the mana of a spell, so that its `other`
/// parts stay payable.
fn mana_leaves<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    other: &PermanentCost<L>,
    cost: ForObjects<L>,
    exclude: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
) -> bool {
    let cost = cost.by_mana(s, t, other.player(), || paying);
    (other.payable(s, t, cost, exclude, paying)).unwrap_or_else(|_| mana::assumed_payable())
}

/// The rest of a locked-in cost after exiling up to `cards` for delve (CR 702.66a).
pub(super) fn after_delving<L: Layout>(mut cost: PaymentCost<L>, cards: u8) -> PaymentCost<L> {
    if cost.hybrid.has_monocolored() {
        return mana::paying_generic(cost, cards.into());
    }
    cost.generic -= cost.generic.min(L::Mana::from(cards));
    cost
}

/// Whether the spell can pay without spending mana, including a free cost. Delve can only
/// discharge generic mana (CR 702.66a). The rest may be paid by convoke or improvise.
#[cold]
#[inline(never)]
pub(super) fn pays_without_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    mut cost: PaymentCost<L>,
) -> bool {
    if cost.is_zero() {
        return true;
    }
    if delves(s, t, player, slot, face) && mana::most_generic(cost) != 0 {
        let cards = delve_candidates(s, t, player, slot);
        let most = delve_most(s, t, player, slot, face, costs, cards);
        cost = after_delving::<L>(cost, most);
    }
    cost.is_zero()
        || convoke::part_of(s, t, player, slot, face)
            .is_some_and(|part| convoke::objects_pay(s, player, part, cost))
}

/// Tests the announced cost while selecting X or a Phyrexian payment. The mana leaves what `rest`
/// says.
pub(super) fn entry_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    face_ref: &Face,
    cost: ForObjects<L>,
    rest: convoke::Rest<'_, L>,
) -> Result<bool, Full> {
    let StackItem::Spell {
        object,
        face,
        costs,
        ..
    } = entry.item
    else {
        return Ok(false);
    };
    if super::parts::forbids_mana(t, entry) {
        return Ok(pays_without_mana(
            s,
            t,
            c.player,
            object.slot,
            face_ref,
            costs,
            cost.cost,
        ));
    }
    let funds = Funds::of(s, t, c.player)?;
    Ok(delve_pays(
        s,
        t,
        &funds,
        c.player,
        object.slot,
        face,
        costs,
        cost,
        mana::Paying::of_cast(s, t, entry, c),
        super::parts::kept::reserved_by(s, t, entry),
        rest,
    ))
}

/// Whether the cost remaining after delve is payable, with waterbending if the permission it is
/// cast by says so and with convoke if the spell has it, so that the other parts of the spell that
/// `c` casts stay payable. No mana ability may take any of `gone`, the cards that delve exiles and
/// that are still in the graveyard.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn after_delve_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    funds: Option<&Funds<L>>,
    cost: ForObjects<L>,
    gone: Bitboard<L::Slot>,
) -> bool {
    if cost.cost.is_zero() {
        return true;
    }
    let StackItem::Spell {
        object, card, face, ..
    } = entry.item
    else {
        unreachable!("delve is a spell ability");
    };
    let player = entry.controller();
    let paying = mana::Paying::entry(s, t, entry, c.free());
    let kept = super::parts::kept::reserved_by(s, t, entry);
    let bends = waterbend::most(s, t, entry);
    if bends > 0 {
        let (face, used) = (t.def(card).face(face), kept | gone);
        return waterbend::pays(
            s,
            t,
            funds,
            player,
            object.slot,
            face,
            cost,
            bends,
            used,
            paying,
        );
    }
    let part = convoke::part_of(s, t, player, object.slot, t.def(card).face(face));
    let Some(funds) = funds else {
        return part.is_some_and(|part| convoke::objects_pay(s, player, part, cost.cost));
    };
    let held = super::costs::spent_by_entry(s, t, entry) | gone;
    let exclude = kept | held;
    let Ok(other) = PermanentCost::contested(s, t, c, entry, exclude, paying) else {
        return mana::assumed_payable();
    };
    let other = other.as_ref();
    if let Some(part) = part {
        let rest = convoke::Rest { held, other };
        return convoke::convoke_pays(s, t, funds, player, part, cost, paying, kept, rest);
    }
    let by_mana = cost.by_mana(s, t, player, || paying);
    funds.pays_for(s, t, by_mana, exclude, paying)
        && other.is_none_or(|other| mana_leaves(s, t, other, cost, exclude, paying))
}

/// [`after_delve_pays`] while the player picks the cards of `split` that delve exiles: whether
/// `cost`, what the cards picked so far leave, can be paid with some more of them.
#[allow(clippy::too_many_arguments)]
pub(super) fn picks_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    funds: Option<&Funds<L>>,
    cost: ForObjects<L>,
    split: Split<L>,
) -> bool {
    split.pays(s, t, c.player, &|most, gone| {
        let left = cost.left(after_delving::<L>(cost.cost, most));
        after_delve_pays(s, t, c, entry, funds, left, gone)
    })
}

/// The most cards that delve may exile for the spell `entry` that `c` casts, if it has delve: those
/// its other parts, with the squad payments announced, do not need ([`delve_most`]).
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn entry_most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> Option<u8> {
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = entry.item
    else {
        return None;
    };
    let (slot, face) = (object.slot, t.def(card).face(face));
    if !delves(s, t, c.player, slot, face) {
        return None;
    }
    let cards = delve_candidates(s, t, c.player, slot);
    let most = delve_most(s, t, c.player, slot, face, costs, cards);
    Some(most.saturating_sub(super::parts::squad::graveyard_held(t, entry, c)))
}

/// The cards in `player`'s graveyard that delve could exile for the spell whose card is in
/// `slot`.
pub(super) fn delve_candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Bitboard<L::Slot> {
    let CostPart::Chosen(action, chosen) = DELVE else {
        unreachable!("delve exiles chosen cards");
    };
    candidates(s, t, player, slot, action, &chosen)
}

/// The most of `cards`, those delve could exile, it may exile for a spell of `face` cast with
/// the options `costs`: as many as leave enough for the spell's parts that also take cards
/// from the graveyard, such as escape's "exile three other cards from your graveyard". Delve
/// exiles its cards as the mana is paid, before those parts ([`super::parts::pay`] says why), and
/// [CR 601.2h] says "The player pays the total cost", so delve may not take the cards a later
/// part needs. Every such part in the card table that takes a number of cards takes any card
/// ([`ESCAPE_EXILES`]), as delve does, so a count is enough. For evidence, it may exile as many
/// cards as leave enough mana value whichever they are.
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
/// [`ESCAPE_EXILES`]: crate::card::ESCAPE_EXILES
pub(super) fn delve_most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    cards: Bitboard<L::Slot>,
) -> u8 {
    let held: u32 = super::splice::cost_parts(s, t, slot, face, costs)
        .map(|part| match part {
            CostPart::Chosen(
                _,
                Chosen {
                    zone: Zone::Graveyard,
                    measure: Measure::Count(n),
                    ..
                },
            ) => u32::from(*n),
            CostPart::ExileTopOfGraveyard { count, .. } => u32::from(*count),
            CostPart::This(_)
            | CostPart::Chosen(..)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::ManaForEach(..)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::StickerKicker
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::RollDie(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. }
            | CostPart::SpendOnlyOnXColors(_)
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::OpponentGainsLife(_)
            | CostPart::EachOtherPlayerGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::ManaCostOf(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_) => 0,
        })
        .sum();
    // Graveyard cards available for delve after reserving held cards; floors at 0.
    let most = u8::try_from(s.unstacked(cards).count().saturating_sub(held)).unwrap_or(u8::MAX);
    if super::splice::no_cost_parts(s, t, slot, face, costs) {
        return most;
    }
    beside_evidence(s, t, player, slot, face, costs, most)
}

/// The most cards, up to `most`, that delve may exile whichever they are and still leave the
/// evidence that the spell's other parts collect ([`Share`]).
#[cold]
#[inline(never)]
fn beside_evidence<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    most: u8,
) -> u8 {
    if !super::splice::cost_parts(s, t, slot, face, costs).any(graveyard::collects) {
        return most;
    }
    let x = graveyard::targets_evidence(s, slot);
    let share = Share::of_spell(s, t, player, slot, face, costs, x);
    if !share.collects_evidence() {
        return most;
    }
    let mut left = graveyard::cards(s, player, slot);
    let greatest = s
        .unstacked(left)
        .sorted(|slot| (std::cmp::Reverse(s.mana_value(t, slot)), slot));
    let fits = greatest.into_iter().take_while(|&(_, card)| {
        left.remove(card);
        share.fits(s, t, left)
    });
    u8::try_from(fits.count()).unwrap_or(u8::MAX).min(most)
}

/// Links `cards`, which delve or a cost to exile objects has just exiled for the spell on top of
/// the stack, to that spell, so that the spell, and the permanent it becomes, can read them as the cards
/// "exiled with" it ([`Objects::ExiledWithThis`]), as Murktide Regent's "enters with a +1/+1
/// counter on it for each instant and sorcery card exiled with it" does
/// ([CR 607.2q](https://yawgatog.com/resources/magic-rules/#R6072q)): "If a permanent spell has
/// an ability printed on it that allows one or more cards to be exiled while paying a cost to
/// cast it and the permanent that spell becomes has an ability that refers to cards 'exiled
/// with [this object],' those abilities are linked." The link moves to the permanent as the
/// spell resolves (`stack::resolve`).
///
/// A spell whose face never reads the cards exiled with it writes nothing, so Treasure
/// Cruise's cards take no room in the memo store.
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn link_exiled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let entry = super::steps::top(s);
    let Some(spell) = entry.spell() else {
        return super::parts::link_activation(s, t, sink, cards);
    };
    let face = t.def(entry.card()).face(entry.face());
    if !t.can(Capability::PaysWithObjects) || !face.reads_exiled_with() {
        return Ok(());
    }
    let exiled = cards & s.in_zone(Zone::Exile);
    let by = entry.card();
    link_by(&mut Game::new(s, t, sink), exiled, spell, by)
}

/// Links `cards`, which delve has just exiled for the spell on top of the stack, to that spell
/// ([`link_exiled`]) if delve is printed on it. Delve that another object gives the spell ("Spells
/// you cast have delve") links nothing, because CR 607.2q speaks of "an ability printed on it that
/// allows one or more cards to be exiled while paying a cost".
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn link_delved<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let entry = super::steps::top(s);
    let face = t.def(entry.card()).face(entry.face());
    if face.keywords.contains(Keywords::DELVE) {
        link_exiled(s, t, sink, cards)?;
    }
    Ok(())
}

/// Has the spell on top of the stack record the keywords of the creature cards among `cards`,
/// which its delve has just exiled ([`vellum_card::LentFrom::DelvePayment`]), for the permanent it
/// becomes to have (see [CR 400.7d](https://yawgatog.com/resources/magic-rules/#R4007d)): "An
/// ability of a permanent can reference information about the spell that became that permanent as it
/// resolved, including what costs were paid to cast that spell or what mana was spent to pay those
/// costs." The keywords are those each card prints, and not those one of its abilities would give
/// it on the battlefield. They are read now because a card may leave exile before the spell
/// resolves or while the permanent is on the battlefield. A card that something put elsewhere
/// than in exile was not exiled, so it adds nothing.
///
/// A spell whose face does not ask for them records nothing.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "the face being cast, and the front face of each card in exile"
)]
pub(super) fn remember_keywords<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let entry = super::steps::top(s);
    let Some(spell) = entry.spell() else {
        return Ok(());
    };
    if !(t.def(entry.card()).face(entry.face())).reads_delved_keywords() {
        return Ok(());
    }
    let exiled = cards & s.in_zone(Zone::Exile);
    let keywords = s.unstacked(exiled).fold(Keywords::NONE, |found, slot| {
        match s.card_def(t, slot).map(|def| def.face(FaceIx::FRONT)) {
            Some(face) if face.types.intersects(Types::CREATURE) => found.union(face.keywords),
            _ => found,
        }
    });
    s.remember_delved(spell.slot, keywords)
}

/// Whether `player` can pay `cost` for casting the card in `slot`, in their hand, as its face
/// `face`, exiling cards for its delve ([`delve_pays`]): `None` for a face without it. The payment
/// reference checks this against every set of cards it could exile.
#[allow(
    clippy::disallowed_methods,
    reason = "the face a reference cast pays for"
)]
pub(crate) fn card_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    cost: crate::card::ManaCost,
) -> Result<Option<bool>, Full> {
    let def = s.card_def(t, slot).expect("a card").face(face);
    if !delves(s, t, player, slot, def) {
        return Ok(None);
    }
    let funds = Funds::of(s, t, player)?;
    let cost = cost
        .map_generic(L::Mana::from)
        .try_map_symbols()
        .expect("printed symbols fit");
    Ok(Some(delve_pays(
        s,
        t,
        &funds,
        player,
        slot,
        face,
        Castings::NONE,
        ForObjects::as_printed(cost),
        mana::Paying::casting(s, t, slot, face).cast_by(s, t, player),
        Bitboard::EMPTY,
        convoke::Rest::NOTHING,
    )))
}
