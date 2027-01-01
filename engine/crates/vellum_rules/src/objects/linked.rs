//! Linked abilities (see [CR 607](https://yawgatog.com/resources/magic-rules/#R607)): the cards
//! one ability of an object exiles, which another of its abilities refers to.
//!
//! Implements: CR 106.5, CR 607.2a, CR 607.3, CR 607.5

use vellum_card::{AlsoPays, Objects, Types};

use crate::actions::exile;
use crate::bitboard::Bitboard;
use crate::casting::permit::permit_exiled_later;
use crate::filter::{Evaluate, Filter};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::state::{Memo, ObjectRef, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_kernel::memos::LinkKind;

/// The mana kinds named by the colors of cards exiled with `source` ([CR 607.3]):
/// "If that ability asks for any information about the exiled card, such as a characteristic
/// or mana value, it gets multiple answers." The union is empty if there are no colored cards
/// ([CR 106.5]): "If an ability would produce one or more mana of an undefined type, it
/// produces no mana instead."
///
/// [CR 607.3]: https://yawgatog.com/resources/magic-rules/#R6073
/// [CR 106.5]: https://yawgatog.com/resources/magic-rules/#R1065
#[cold]
#[inline(never)]
pub(crate) fn exiled_colors<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> u8 {
    let linked = s.linked(LinkKind::ExiledWith, source);
    let (card, _) = s.definition(source.slot).record(t);
    s.referred_to(t, card, linked)
        .one_per_stack()
        .fold(0, |colors, slot| colors | s.colors(t, slot).0)
}

/// Exiles a card, linked to `source`, the object whose ability exiles it, so that the
/// source's other abilities can find it among the cards "exiled with" it
/// ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "If an object has an
/// activated or triggered ability printed on it that instructs a player to exile one or
/// more cards and an ability printed on it that refers either to "the exiled cards" or to
/// cards "exiled with [this object]," these abilities are linked."
pub fn exile_linked<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    object: ObjectRef<L>,
    source: ObjectRef<L>,
) -> Result<(), Full> {
    let Some(object) = game.state.current(object) else {
        return Ok(());
    };
    let object = Bitboard::single(object.reference().slot);
    exile::exile(game, player, object)?;
    link_exiled(game, object, source, None)
}

/// Links those of `objects`, which an ability of `source` has just exiled, that are in exile. `by`
/// is the card whose ability it is, if the caller knows it ([`link_by`]).
pub(crate) fn link_exiled<L: Layout>(
    game: &mut Game<'_, L>,
    objects: Bitboard<L::Slot>,
    source: ObjectRef<L>,
    by: Option<L::Card>,
) -> Result<(), Full> {
    let exiled = objects & game.state.in_zone(Zone::Exile);
    if game.table.can(Capability::LorePutBy) {
        game.state.learn_lore_put(exiled, source)?;
    }
    if game.table.can(Capability::ExiledRemembersAttacks) {
        game.state.learn_attacks(exiled, source)?;
    }
    link(game, exiled, source, LinkKind::ExiledWith)?;
    if let Some(by) = by {
        note_exiling_card(game, exiled, by)?;
    }
    if game.table.can(Capability::RemembersMana) && pays_for_last_exiled(game, source) {
        for &card in game.state.in_game_order(game.table, exiled)?.iter() {
            game.state.note_last_exiled(card, source)?;
        }
    }
    permit_exiled_later(game, source)
}

/// Whether the permanent `source` has a mana ability whose mana pays only for the last card exiled
/// with it ([`AlsoPays::LastExiledWithThis`]), which it then has to know from the others. One that
/// has lost the ability may have it again later, so its own card is asked too.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads what the card of the permanent prints, which it may have lost for now"
)]
fn pays_for_last_exiled<L: Layout>(game: &Game<'_, L>, source: ObjectRef<L>) -> bool {
    let (s, t) = (&*game.state, game.table);
    let names_it = |a: &vellum_card::Ability| {
        (a.spend()).is_some_and(|restriction| restriction.also == AlsoPays::LastExiledWithThis)
    };
    if !(t.restrictions().iter()).any(|r| r.also == AlsoPays::LastExiledWithThis)
        || s.permanent(source).is_none()
    {
        return false;
    }
    let (card, face) = s.definition(source.slot).record(t);
    (t.def(card).face(face).abilities.iter()).any(names_it)
        || s.abilities(t, source.slot).any(|(_, a)| names_it(a))
}

/// Has each of `moved`, in game order, remember `source`, whose ability moved them, as `link`
/// says.
///
/// `source` may have left its zone since. Its ability still resolves, and another ability of it
/// that is on the stack, or a later part of this one, refers to these cards too (see
/// [CR 113.7a]): "Once activated or triggered, an ability exists on the stack independently of
/// its source." The link names that object alone, never a new one in its slot (see CR 400.7).
///
/// Only cards are "exiled with" an object. A token stays in exile until state-based actions are
/// next checked, and the rest of this resolution must not count it (see [CR 111.6]): "A token
/// isn't a card". Every card of a merged or melded permanent is (see [CR 713.8c]): "If an effect
/// can find the new object that a melded permanent becomes as it leaves the battlefield, it finds
/// both cards."
///
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
/// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
/// [CR 713.8c]: https://yawgatog.com/resources/magic-rules/#R7138c
pub fn link<L: Layout>(
    game: &mut Game<'_, L>,
    moved: Bitboard<L::Slot>,
    source: ObjectRef<L>,
    link: LinkKind,
) -> Result<(), Full> {
    let mut moved = moved;
    if link == LinkKind::ExiledWith {
        moved = game.state.only_cards(game.state.all_exiled_together(moved));
        // "Until you exile another card with this creature".
        if game.table.can(Capability::UntilAnotherExiled) && !moved.is_empty() {
            game.state.end_until_another_exiled(source, moved);
        }
    }
    let memo = Memo::linked(link, source);
    for &slot in game.state.in_game_order(game.table, moved)?.iter() {
        game.state.remember(slot, memo)?;
    }
    Ok(())
}

/// [`link`] for cards that an ability of the card `by` exiled with `source`, which may have that
/// ability from another card ([CR 607.5]): "If an object acquires a pair of linked abilities as
/// part of the same effect, the abilities will be similarly linked to one another on that object
/// even though they weren't printed on that object. They can't be linked to any other ability,
/// regardless of what other abilities the object may currently have or may have had in the past."
///
/// [CR 607.5]: https://yawgatog.com/resources/magic-rules/#R6075
pub(crate) fn link_by<L: Layout>(
    game: &mut Game<'_, L>,
    exiled: Bitboard<L::Slot>,
    source: ObjectRef<L>,
    by: L::Card,
) -> Result<(), Full> {
    link(game, exiled, source, LinkKind::ExiledWith)?;
    note_exiling_card(game, exiled, by)?;
    permit_exiled_later(game, source)
}

/// Has the cards of `exiled` remember that an ability of the card `by` exiled them, where a
/// permanent can have the abilities of other cards ([`State::note_exiling_card`]).
#[inline]
pub(crate) fn note_exiling_card<L: Layout>(
    game: &mut Game<'_, L>,
    exiled: Bitboard<L::Slot>,
    by: L::Card,
) -> Result<(), Full> {
    if !game.table.can(Capability::LendsAbilities) {
        return Ok(());
    }
    let together = game.state.all_exiled_together(exiled) & game.state.in_zone(Zone::Exile);
    let cards = game.state.only_cards(together);
    game.state.note_exiling_card(game.table, cards, by)
}

/// [`Effect::ExileLinked`](vellum_card::Effect::ExileLinked): "Exile [cards]", linked to the
/// object the ability is on (CR 607.2a). The outcome is the cards that are in exile.
///
/// An ability with no source, such as an emblem's, does nothing here
/// ([`Resolution::needed_source`](crate::resolution::Resolution::needed_source)).
pub(crate) fn exile_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let cards = run.to_exile(cards);
    exile_objects(run, cards, source)
}

/// Exiles `cards`, none of which is in exile, linked to `source`, whose ability is resolving
/// (CR 607.2a). The outcome is the cards that are in exile.
pub(crate) fn exile_objects<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Bitboard<L::Slot>,
    source: ObjectRef<L>,
) -> Result<Outcome<L>, Full> {
    run.remember(cards)?;
    let found = run.with_piles(cards);
    let taker = run.taker();
    let permanents = run.permanents_to_exile(cards)?;
    let before = run.tokens_in(found);
    exile::exile(run.game(), taker, cards)?;
    let by = run.resolution().text().0;
    link_exiled(run.game(), found, source, Some(by))?;
    // "Cards they exiled with this artifact this turn".
    if run.game().table.can(Capability::ReadsExiledThisTurn) {
        run.game().state.note_exiled_this_turn(found, taker)?;
    }
    let exiled = run.now_exiled(found)?;
    let mut exiled = run.moved_from(exiled, found, before);
    exiled.exiled_nontokens = run.keep_exiled_permanents(&permanents);
    run.keep_exiled(exiled.objects);
    Ok(exiled)
}

/// The creatures on the battlefield that convoked `source` (see
/// [CR 702.51a](https://yawgatog.com/resources/magic-rules/#R70251a)).
pub(crate) fn convoked<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    you: Seat,
) -> Bitboard<L::Slot> {
    let convokers = s.linked(LinkKind::Convoked, source);
    if convokers.is_empty() {
        return Bitboard::EMPTY;
    }
    let on_board: Bitboard<_> = s.battlefield().iter().copied().collect();
    Filter::Types(Types::CREATURE).select(
        s,
        t,
        convokers & on_board,
        you,
        &vellum_card::Words::NONE,
    )
}
