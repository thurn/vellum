//! Moves, taps or otherwise uses the objects that a player chose for one part of a cost, all of them
//! at once.
//!
//! Implements: none. The rules for these parts are implemented in their own modules.

use vellum_card::{Act, Part, Place as PromptPlace};
use vellum_kernel::reference::{Graveyard, Hand, Library};

use crate::bitboard::Bitboard;
use crate::card::{CostAction, CostPart, Prompt, Purpose};
use crate::decision::{Candidates, Decision, DecisionKind};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{EventKind, Reason, Sink};
use crate::state::{CastStep, Casting, Pending, State, Zone};
use crate::table::{Capability, GameTable};

use super::Chosen;
use super::attacked::remember_attacked;

/// Has `player` discard `cards` of their hand at once, to pay a cost. See CR 701.9a: "To discard a
/// card, move it from its owner's hand to that player's graveyard."
fn discard_together<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    crate::zones::move_all_by(game, player, cards, Zone::Graveyard, Reason::Discard)?;
    let heard = game.table.listens_anywhere();
    if heard.hears(crate::replacement::event::EventKind::DiscardBatch) {
        let by = game.sink.moved_by;
        crate::stack::trigger::discard_batch(game.state, game.table, player, by, cards)?;
    }
    Ok(())
}

/// Does the part's action to all the objects chosen for it, at once.
pub(crate) fn pay_with_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    chosen: &Chosen,
    player: Seat,
    objects: Bitboard<L::Slot>,
) -> Result<(), Full> {
    // A card revealed as a cost stays in its owner's hand, shown to every player.
    if matches!(action, CostAction::Choose | CostAction::Reveal) {
        super::choose::reveal_chosen(s, sink, player, objects);
        return Ok(());
    }
    if action == CostAction::PutExiledWithThis {
        return super::process::pay_exiled_with(s, t, sink, player, objects);
    }
    // Every way of collecting evidence ends here, so this is where "whenever you collect
    // evidence" sees it (see CR 701.59a), once however many cards, an empty set included.
    let collects = CostPart::Chosen(action, *chosen).evidence().is_some();
    if (action, chosen.zone) == (CostAction::Tap, Zone::Battlefield) {
        // Station's "Tap another untapped creature you control" (see CR 702.184a).
        let mut permanents = s.permanents_in(objects);
        while let Some(permanent) = s.next_permanent(&mut permanents) {
            crate::replacement::event::tap_together(s, t, sink, permanent)?;
        }
        return Ok(());
    }
    // "Untap two tapped creatures you control" (see CR 701.26b), through the untap that every other
    // untap takes, so what triggers when a permanent becomes untapped sees it.
    if (action, chosen.zone) == (CostAction::Untap, Zone::Battlefield) {
        let mut permanents = s.permanents_in(objects);
        while let Some(permanent) = s.next_permanent(&mut permanents) {
            crate::replacement::event::untap(s, t, sink, permanent)?;
        }
        return Ok(());
    }
    let mut game = Game::new(s, t, sink);
    match (action, chosen.zone) {
        (CostAction::Sacrifice, Zone::Battlefield) => {
            let permanents = game.state().permanents_in(objects);
            crate::actions::sacrifice::sacrifice_all(&mut game, permanents)
        }
        (CostAction::ReturnToHand | CostAction::BeamUp { .. }, Zone::Battlefield) => {
            // Only the cost of casting or activating has a spell or ability to remember it
            // for: an effect that offers the same payment as it resolves, and a cost of
            // attacking or of turning face up, put nothing onto the battlefield attacking.
            if t.can_either(Capability::Ninjutsu, Capability::SneakWindow)
                && matches!(game.state.pending(), Pending::Casting(_))
            {
                remember_attacked(game.state, t, objects)?;
            }
            // See CR 400.3: "it goes to its owner's corresponding zone."
            crate::zones::move_all(&mut game, objects, Zone::Hand, Reason::Effect)
        }
        (CostAction::Discard, Zone::Hand) => discard_together(&mut game, player, objects),
        // "Put three cards from your graveyard on the bottom of your library".
        (CostAction::Bottom, Zone::Graveyard) => {
            let cards = game.state().cards_in(player, Graveyard).intersect(objects);
            assert_eq!(cards.slots(), objects, "every pick is a graveyard card");
            // One move, so "one or more cards leave your graveyard" sees it once.
            let entry = crate::replacement::event::Entry::default();
            let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
            let (to, place) = (Zone::Library, crate::zone::Place::Bottom);
            crate::replacement::event::move_batch_to_by(
                s,
                t,
                sink,
                player,
                objects,
                to,
                place,
                Reason::Effect,
                entry,
            )
        }
        (CostAction::PutOnTop, Zone::Hand) => {
            let Some(slot) = game.state().unstacked(objects).sole() else {
                return Ok(());
            };
            let object = game.state().object_ref(slot);
            crate::zones::library::put_into(&mut game, player, object, crate::zone::Place::Top)
        }
        // "Exile a creature you control" (see CR 118.1): the permanents its payer chose.
        (CostAction::Exile, Zone::Battlefield) => {
            crate::zones::move_all_by(&mut game, player, objects, Zone::Exile, Reason::Exile)
        }
        (CostAction::Exile, Zone::Graveyard) => {
            let cards = game.state().cards_in(player, Graveyard).intersect(objects);
            assert_eq!(
                cards.slots(),
                objects,
                "every exile pick is a graveyard card"
            );
            crate::zones::exile_cards_for_cost(&mut game, player, cards)?;
            if collects && t.listens_anywhere().hears(EventKind::Acted) {
                let waiting = s.triggers().len();
                crate::stack::trigger::player_acted(s, t, player, Act::CollectsEvidence)?;
                if matches!(s.pending(), crate::state::Pending::Casting(_)) {
                    s.mark_cast_triggers(waiting);
                }
            }
            Ok(())
        }
        // "Exile an instant or sorcery spell you control": it leaves the stack without
        // resolving, which is not countering it (see CR 701.13a).
        (CostAction::Exile, Zone::Stack) => {
            crate::actions::exile::exile(&mut game, player, objects)
        }
        (CostAction::Exile, Zone::Hand) => {
            let cards = game.state().cards_in(player, Hand).intersect(objects);
            assert_eq!(cards.slots(), objects, "every exile pick is a card in hand");
            crate::zones::exile_cards_for_cost(&mut game, player, cards)
        }
        (CostAction::ExileAny | CostAction::ExileFromOneGraveyard, Zone::Graveyard) => {
            let cards = game.state().in_zone(Zone::Graveyard) & objects;
            assert_eq!(cards, objects, "every exile pick is a graveyard card");
            crate::zones::move_all_by(&mut game, player, objects, Zone::Exile, Reason::Exile)
        }
        (CostAction::Process, Zone::Exile) => super::process::pay(&mut game, player, objects),
        // Blight (see CR 701.68a): every counter on the one creature chosen. A cost puts
        // them, not an effect, and the replacements of counters put still apply.
        (CostAction::PutCounters(kind, n), Zone::Battlefield) => {
            let creature = objects
                .one_per_stack()
                .sole()
                .and_then(|slot| game.state().permanent_at(slot));
            match creature {
                Some(creature) => {
                    let by = crate::zones::counters::Putter::other(player);
                    crate::zones::counters::add(&mut game, creature, kind, n.into(), by)
                }
                None => Ok(()),
            }
        }
        _ => unreachable!("the card table refuses a cost the engine cannot pay"),
    }
}

/// Asks `c.player` to order the cards of `objects` that landed on the bottom of their library,
/// when two or more of them are not interchangeable (see [CR 401.4]): "If an effect puts two or
/// more cards in a specific position in a library at the same time, the owner of those cards may
/// arrange them in any order. That library's owner doesn't reveal the order in which the cards go
/// into the library." Returns `true` if a question was asked.
///
/// [CR 401.4]: https://yawgatog.com/resources/magic-rules/#R4014
pub(super) fn arrange_bottom<L: Layout>(
    s: &mut State<L>,
    c: &mut Casting<L>,
    part: u8,
    objects: Bitboard<L::Slot>,
) -> bool {
    let placed =
        objects.filter(|slot| s.object(slot).zone() == Zone::Library && !s.object(slot).is_token());
    if crate::engine::collapse(s, placed).one_per_stack().count() < 2 {
        return false;
    }
    s.hide_library_order(c.player, placed);
    c.step = CastStep::ArrangeBottom {
        part,
        cards: placed,
    };
    s.ask(Pending::Casting(*c));
    true
}

/// Builds the decision asking `c.player` to pick the next card of `cards` to put on the bottom
/// of their library, from the top down (see [CR 401.4]).
///
/// [CR 401.4]: https://yawgatog.com/resources/magic-rules/#R4014
pub(in crate::casting) fn arrange_bottom_decision<L: Layout>(
    s: &State<L>,
    c: &Casting<L>,
    cards: Bitboard<L::Slot>,
) -> Decision<L> {
    let count = u16::try_from(s.unstacked(cards).count()).unwrap_or(u16::MAX);
    let prompt = Prompt::new(Purpose::Arrange)
        .places(PromptPlace::Bottom, PromptPlace::Bottom)
        .count(count)
        .part(Part::Second);
    Decision {
        player: c.player,
        decider: c.player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(crate::engine::collapse(s, cards)),
        prompt,
        about: Bitboard::EMPTY,
        filter: None,
    }
}

/// Places the picked card on the bottom of `c.player`'s library under any earlier picks, and
/// asks for the next while the cards left to order are not all alike (see [CR 401.4]). Once
/// all remaining cards are alike, places them on the bottom in game order and moves on to the
/// next part of the cost.
///
/// [CR 401.4]: https://yawgatog.com/resources/magic-rules/#R4014
pub(in crate::casting) fn perform_arrange_bottom<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    part: u8,
    mut cards: Bitboard<L::Slot>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let slot = object.expect("a card to put on the bottom");
    if let Some(card) = s.card_in(s.object_ref(slot), Library) {
        s.reorder_library(card, crate::zone::Place::Bottom)?;
    }
    cards.remove(slot);
    if crate::engine::collapse(s, cards).one_per_stack().count() < 2 {
        for &rest in s.in_game_order(t, cards)?.iter() {
            if let Some(card) = s.card_in(s.object_ref(rest), Library) {
                s.reorder_library(card, crate::zone::Place::Bottom)?;
            }
        }
        return super::object_picks::after_part(s, t, sink, c, part);
    }
    c.step = CastStep::ArrangeBottom { part, cards };
    s.ask(Pending::Casting(c));
    Ok(())
}
