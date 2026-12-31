//! The facts recorded when a spell becomes cast.
//!
//! Implements: none. Updates cast counts for the rules that read them.

use vellum_kernel::Number as _;
use vellum_kernel::memos::Memo;
use vellum_kernel::trackers::AskedAsCast;

use crate::PlayerSet;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Count, StackItem, State, TurnFlag, Zone};
use crate::table::{Capability, GameTable};

use super::top;

/// Updates the facts as the spell, cast from the zone `from`, becomes cast (see
/// [CR 601.2i](https://yawgatog.com/resources/magic-rules/#R6012i)).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the announced spell face from its stack entry"
)]
pub(super) fn count_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    from: Zone,
) -> Result<(), Full> {
    let StackItem::Spell {
        controller,
        card,
        face,
        object,
        costs,
        ..
    } = top(s).item
    else {
        return Ok(());
    };
    if t.can(Capability::NoncreatureSpellsCast)
        && !t
            .def(card)
            .face(face)
            .types
            .intersects(vellum_card::Types::CREATURE)
    {
        s.flag_turn(t, TurnFlag::NoncreatureSpellCast, controller);
    }
    // See CR 702.185c: "a spell was cast for its warp cost this turn." A warped card that is cast
    // again from exile for its mana cost pays no warp cost then.
    if t.can(Capability::SpellsWarped)
        && costs
            .kinds(t.def(card).face(face), t.keyed_grants())
            .contains(vellum_card::CastingKind::Warp)
    {
        s.flag_turn(t, TurnFlag::SpellWarped, controller);
    }
    if !t.rules_counting_spells().is_empty() {
        let x = vellum_kernel::UnsignedNumber::to_u64(top(s).x);
        let face = t.def(card).face(face);
        crate::continuous::spell_cost::count_matching_casts(
            s,
            t,
            controller,
            object.slot,
            face,
            costs,
            x,
        )?;
    }
    s.count(t, Count::SpellsCast, controller)?;
    s.record_spell_cast_game(t, controller)?;
    if t.can(Capability::RemembersCastOrdinal) {
        let nth = cast_before(s, t)?.checked_add(L::Count::from(1_u8));
        // Counted above, so its caster's count is its number among theirs.
        let by_caster = s.counted(
            t,
            Count::SpellsCast,
            vellum_card::Span::ThisTurn,
            controller,
        );
        s.remember(
            object.slot,
            Memo::CastOrdinal(nth.ok_or(Full::here())?, by_caster),
        )?;
    }
    if t.can(Capability::SpellColorsCast) {
        s.note_colors_cast(t, controller, s.colors(t, object.slot));
    }
    if (t.tally_place(Count::LastSpellColors, vellum_card::Span::ThisTurn)).is_some() {
        s.note_last_spell_colors(t, controller, s.colors(t, object.slot))?;
    }
    let (first, second) = s.note_spell_kinds(t, controller, object.slot)?;
    // The spell remembers what it was the first and second of, for "if it's the first instant
    // spell ... you've cast this turn".
    if t.tallies().asks_first_casts() && !(first.is_zero() && second.is_zero()) {
        s.remember(object.slot, Memo::CastRank(first, second))?;
    }
    // The counts above may have left the layer results stale, which a filter reads for an
    // effect that gives types or colors to cards off the battlefield.
    layers::refresh(s, t, sink)?;
    if t.can(Capability::NoncreatureSpellTypesCast) {
        let types = s.types(t, object.slot);
        if !types.intersects(vellum_card::Types::CREATURE) {
            s.note_noncreature_types_cast(t, controller, types);
        }
    }
    s.count_cast_filters(t, controller, object.slot)?;
    if t.can(Capability::NamedCastsThisGame) {
        s.note_named_cast(t, controller, object.slot)?;
    }
    if t.can(Capability::NotesSpellsCast) {
        s.note_cast_as(t, controller, object.slot)?;
    }
    if t.can(Capability::TracksSpellNamesCastThisTurn) {
        s.note_spell_names(t, controller, object.slot)?;
    }
    count_asked_tallies(s, t, controller, object.slot, card, face, from)?;
    s.note_greatest_cast(t, controller, object.slot)?;
    s.note_paid_from(t, controller, object.slot)?;
    // A static ability may read a count of the turn, and what follows reads permanents.
    layers::refresh(s, t, sink)?;
    if t.can(Capability::HeldAsCast) {
        remember_held(s, t, controller, object.slot, card, face)?;
    }
    Ok(())
}

/// The turn's counts of the spell in `slot`, becoming cast (see
/// [CR 601.2i](https://yawgatog.com/resources/magic-rules/#R6012i)), that only some games ask for:
/// whether it was cast from a hand, what kind of spell it is and its mana value.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the announced spell face from its stack entry"
)]
fn count_asked_tallies<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    controller: Seat,
    slot: L::Slot,
    card: L::Card,
    face: vellum_card::FaceIx,
    from: Zone,
) -> Result<(), Full> {
    if (t.tally_place(Count::SpellsCastFromHand, vellum_card::Span::ThisTurn)).is_some()
        && !from_elsewhere(s, controller, slot, from)
    {
        s.count(t, Count::SpellsCastFromHand, controller)?;
    }
    if (t.tally_place(Count::InstantsAndSorceriesCast, vellum_card::Span::ThisTurn)).is_some()
        && t.def(card).face(face).is_instant_or_sorcery()
    {
        s.count(t, Count::InstantsAndSorceriesCast, controller)?;
    }
    if (t.tally_place(Count::SpellTypesCast, vellum_card::Span::ThisTurn)).is_some() {
        s.note_spell_types(t, controller, s.types(t, slot))?;
    }
    if (t.tally_place(Count::SpellsCastManaValue, vellum_card::Span::ThisTurn)).is_some() {
        let value = i64::try_from(s.mana_value(t, slot)).ok();
        let value = value.and_then(L::Count::try_from_i64).ok_or(Full::here())?;
        s.count_by(t, Count::SpellsCastManaValue, controller, value)?;
    }
    Ok(())
}

/// Has the spell in `slot`, just cast as `face` of `card`, remember which of the conditions that
/// face asks "as you cast this spell" hold now, and how much the amounts it asks for are (see
/// [CR 601.2i]): "the spell becomes cast." Its costs have been paid, so a permanent sacrificed for one is gone.
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
#[cold]
#[inline(never)]
fn remember_held<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    caster: Seat,
    slot: L::Slot,
    card: L::Card,
    face: vellum_card::FaceIx,
) -> Result<(), Full> {
    let mut held = 0;
    for (bit, question) in t.asked_as_cast::<L>(card, face) {
        match question {
            AskedAsCast::Held(condition) => {
                if crate::interpret::holds_for(s, t, slot, caster, condition) {
                    held |= bit;
                }
            }
            AskedAsCast::Amount(amount) => {
                let amount = crate::interpret::amount_for(s, t, slot, caster, *amount)?;
                let amount = L::Count::try_from_u64(amount.into()).ok_or(Full::here())?;
                s.remember_amount_as_cast(slot, bit, amount)?;
            }
        }
    }
    s.remember_held_as_cast(slot, held)
}

/// Notes that `player` plays the card in `slot`, as a land or a spell, from the zone `from`,
/// for "if you've played a land or cast a spell this turn from anywhere other than your hand"
/// ([`TurnFlag::PlayedFromElsewhere`]) and "if you played a card from exile this turn"
/// ([`TurnFlag::PlayedFromExile`]). Kept only in a game with a card that asks. A static ability may
/// read what is noted, so the layer results are refreshed for what the play does next.
#[cold]
#[inline(never)]
pub(crate) fn note_played<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    from: Zone,
) -> Result<(), Full> {
    // A copy of a card, cast from exile, is a token off the stack, and "a token isn't a card"
    // (see CR 111.6).
    if from == Zone::Exile && !s.object(slot).is_token() {
        s.flag_turn(t, TurnFlag::PlayedFromExile, player);
    }
    if from_elsewhere(s, player, slot, from) {
        s.flag_turn(t, TurnFlag::PlayedFromElsewhere, player);
    }
    layers::rederive(s, t)
}

/// Whether `from`, the zone the object in `slot` was played from, is "anywhere other than your
/// hand" for `player`: another zone, or the hand of another player, who owns the card (see
/// [CR 402.1]): "The hand is where a player holds cards that have been drawn."
///
/// [CR 402.1]: https://yawgatog.com/resources/magic-rules/#R4021
pub(crate) fn from_elsewhere<L: Layout>(
    s: &State<L>,
    player: Seat,
    slot: L::Slot,
    from: Zone,
) -> bool {
    from != Zone::Hand || s.object(slot).owner().is_some_and(|owner| owner != player)
}

/// The number of other spells cast before the spell just cast this turn, by every player, which
/// a "when you cast" ability keeps as it triggers, for storm (see [CR 702.40a]): "copy it for each
/// other spell that was cast before it this turn." The spell itself was counted as it became
/// cast, before its Cast event. Zero in a game that keeps no count of spells cast.
///
/// [CR 702.40a]: https://yawgatog.com/resources/magic-rules/#R70240a
pub(crate) fn cast_before<L: Layout>(s: &State<L>, t: &GameTable) -> Result<L::Count, Full> {
    use vellum_kernel::Number as _;
    let mut total = 0_i64;
    // Those who have left the game cast theirs all the same.
    for p in s.seated().in_seat_order() {
        total += s
            .counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, p)
            .to_i64();
    }
    L::Count::try_from_i64((total - 1).max(0)).ok_or(Full::here())
}

/// The number of instant and sorcery spells `players` cast this turn before `spell`, which has just
/// become cast and was counted with them if it is one of theirs, for "copy it for each other
/// instant and sorcery spell you've cast before it this turn"
/// ([`vellum_card::Amount::YourInstantsAndSorceriesCastBefore`]) and "the number of instant and
/// sorcery spells cast before that spell this turn"
/// ([`vellum_card::Amount::InstantsAndSorceriesCastBefore`]). A copy is never counted (see
/// [CR 707.10]): "a copy of a spell isn’t cast". Out of line: only a game with a card that counts
/// them comes here.
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the spell was cast as, which is what was counted"
)]
pub(crate) fn instants_and_sorceries_before<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    players: PlayerSet,
    spell: crate::state::ObjectRef<L>,
) -> Result<L::Count, Full> {
    let cast: i64 = (players.in_seat_order())
        .map(|player| {
            let span = vellum_card::Span::ThisTurn;
            (s.counted(t, Count::InstantsAndSorceriesCast, span, player)).to_i64()
        })
        .sum();
    let its = s
        .stack()
        .iter()
        .find(|entry| (entry.spell()).is_some_and(|on_stack| s.object_ref(on_stack.slot) == spell));
    let counted = its.is_some_and(|entry| {
        players.contains(entry.controller())
            && t.def(entry.card())
                .face(entry.face())
                .is_instant_or_sorcery()
    });
    L::Count::try_from_i64((cast - i64::from(counted)).max(0)).ok_or(Full::here())
}
