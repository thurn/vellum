//! What cards on the battlefield do with each card as it is drawn: a player who reveals each card
//! they draw ([`PlayerRules::DRAWS_REVEALED`]), and the abilities that trigger when the chosen player
//! draws a card with the chosen name ([`TriggerEvent::DrawsChosenName`]).
//!
//! Implements: none. Reads each draw that its caller makes (see CR 121.2).

use vellum_card::{ChosenKind, Governed, PlayerRules, TriggerEvent};
use vellum_kernel::Number as _;

use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::stack::trigger::enqueue_drawn;
use crate::state::{AbilityRef, PendingTrigger, RuleKind, TriggerInfo};

/// Reveals the card in `slot`, which `player` has just drawn, if they reveal each card they draw, and
/// queues the abilities that trigger on its name. It comes before the next card of the same
/// instruction is drawn (see [CR 121.2]): "If a player is instructed to draw multiple cards, that
/// player performs that many individual card draws." An ability that triggers goes on the stack
/// once the instruction that drew the card has finished (see CR 603.3).
///
/// Out of line: only a game with such a card comes here.
///
/// [CR 121.2]: https://yawgatog.com/resources/magic-rules/#R1212
#[cold]
#[inline(never)]
pub(super) fn as_drawn<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    let t = game.table;
    layers::refresh(game.state, t, game.sink)?;
    let rules = (game.state.rules_for(player)).common(t.rules_of(RuleKind::Player));
    let reveals = rules.iter().any(|id| {
        matches!(t.rule(id).what, Governed::Player(changes)
            if changes.contains(PlayerRules::DRAWS_REVEALED))
    });
    if reveals {
        game.state.reveal(game.sink, player, slot);
    }
    let s = &*game.state;
    let mut found: L::Queue<(PendingTrigger<L>, vellum_card::Words), 16> = Default::default();
    for &source in s.battlefield() {
        if s.chosen_player(source) != Some(player) {
            continue;
        }
        let named = (s.chosen_of(source, ChosenKind::CardName))
            .and_then(|value| value.card_name(t))
            .is_some_and(|name| s.has_name(t, slot, name));
        if !named {
            continue;
        }
        for (index, ability) in s.abilities(t, source) {
            if !(ability.trigger()).is_some_and(|tr| tr.event == TriggerEvent::DrawsChosenName) {
                continue;
            }
            let Some((definition, origin)) = crate::casting::ability_origin(s, t, source, index)
            else {
                continue;
            };
            let (card, face) = definition.record(t);
            let pending = PendingTrigger {
                of: AbilityRef {
                    source: Some(s.object_ref(source)),
                    card,
                    face,
                    ability: origin.into(),
                    controller: s.derived(source).controller.into(),
                },
                info: TriggerInfo::new(Some(s.object_ref(slot)), player, L::Count::ZERO),
                words: None,
                batch: Default::default(),
            };
            found.push((pending, s.ability_words(t, source, index)))?;
        }
    }
    for &(mut pending, words) in found.iter() {
        if !words.is_none() {
            pending.words = Some(game.state.capture_ability_words(words)?);
        }
        enqueue_drawn(game.state, t, pending)?;
    }
    Ok(())
}
