//! What a permanent's own ability does as it becomes attached
//! ([`Replaced::ThisAttaches`]): "As this Equipment becomes attached to a creature, choose an exiled
//! creature card used to craft this Equipment", or "choose a creature card name and a creature type."
//!
//! Implements: none. Asks for what the parent module's attaching waits for.

use vellum_card::{Objects, Prompt, Purpose, Replaced, Rewrite};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::query::Copiable;

use crate::bitboard::Bitboard;
use crate::decision::{Decision, DecisionKind};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement;

/// What a permanent's controller chooses as it becomes attached.
pub(super) struct Chosen<L: Layout> {
    /// The copiable values of a card ([`Rewrite::ChooseCard`]).
    pub(super) card: Option<Copiable<L>>,
    /// The other values ([`Rewrite::Choose`]), in the order of its abilities.
    pub(super) values: Vec<ChosenValue<L>>,
}

impl<L: Layout> Default for Chosen<L> {
    fn default() -> Self {
        Chosen {
            card: None,
            values: Vec::new(),
        }
    }
}

/// What the controller of the attachment in `attached` chooses as it becomes attached to the
/// permanent in `host`, whoever attaches it.
///
/// Out of line: only a game with a card that says so comes here
/// ([`crate::table::Capability::ActsAsAttached`]).
#[cold]
#[inline(never)]
pub(super) fn chosen<L: Layout>(
    game: &mut Game<'_, L>,
    attached: L::Slot,
    host: L::Slot,
) -> Result<Chosen<L>, Full> {
    Ok(Chosen {
        card: card(game, attached, host)?,
        values: values(game, attached, host)?,
    })
}

/// The values that abilities of the attachment in `attached` have its controller choose as it
/// becomes attached to the permanent in `host` ([`Rewrite::Choose`]), asked before it moves.
fn values<L: Layout>(
    game: &mut Game<'_, L>,
    attached: L::Slot,
    host: L::Slot,
) -> Result<Vec<ChosenValue<L>>, Full> {
    let (s, t) = (&*game.state, game.table);
    let controller = s.controller(attached);
    let mut values = Vec::new();
    for (index, ability, (to, asked)) in replacement::statics(s, t, attached, |_, r| {
        if let (Replaced::ThisAttaches(to), Rewrite::Choose(kind, among)) = (r.replaces, r.rewrite)
        {
            Some((to, (kind, among)))
        } else {
            None
        }
    }) {
        let words = s.ability_words(t, attached, index);
        if to.matches(s, t, host, controller, &words) {
            crate::coverage::hit(ability);
            values.extend(replacement::choose_value(
                s, t, game.sink, attached, controller, asked,
            )?);
        }
    }
    Ok(values)
}

/// The copiable values of the card that the controller of the attachment in `attached` chooses as
/// it becomes attached to the permanent in `host`, if an ability of the attachment has them choose
/// one ([`Rewrite::ChooseCard`]) and there is one to choose. Asked before the attachment moves, while
/// the layer results still hold, so the choice comes before any ability triggers on the attaching
/// and nobody can respond to it.
///
/// The cards are those exiled with the attachment that are still in exile (see [CR 702.167c]):
/// "This refers to cards in exile that were exiled to pay the activation cost of the craft ability
/// that put this permanent onto the battlefield." The same card may be chosen again. The values are
/// what is printed on it.
///
/// [CR 702.167c]: https://yawgatog.com/resources/magic-rules/#R702167c
fn card<L: Layout>(
    game: &mut Game<'_, L>,
    attached: L::Slot,
    host: L::Slot,
) -> Result<Option<Copiable<L>>, Full> {
    let (s, t) = (&*game.state, game.table);
    let controller = s.controller(attached);
    let Some((index, ability, cards)) = replacement::statics(s, t, attached, |_, r| {
        if let (Replaced::ThisAttaches(to), Rewrite::ChooseCard(cards)) = (r.replaces, r.rewrite) {
            Some((to, cards))
        } else {
            None
        }
    })
    .find_map(|(index, ability, (to, cards))| {
        let words = s.ability_words(t, attached, index);
        (to.matches(s, t, host, controller, &words)).then_some((index, ability, cards))
    }) else {
        return Ok(None);
    };
    crate::coverage::hit(ability);
    let exiled = s.only_cards(s.exiled_with(t, s.object_ref(attached)));
    let offered = if let Objects::Matching(_, filter) = cards {
        let words = s.ability_words(t, attached, index);
        filter.select(s, t, exiled, controller, &words)
    } else {
        exiled
    };
    let offered = crate::engine::collapse(s, offered);
    if offered.is_empty() {
        return Ok(None);
    }
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let decision = Decision::objects(controller, DecisionKind::ChooseObject, offered, prompt)
        .about(Bitboard::single(attached));
    let answer = replacement::answer(s, game.sink, &decision)?;
    let card = decision.candidates.object(answer);
    Ok(card.map(|card| s.copiable(card).recorded(t)))
}
