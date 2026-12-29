//! Miracle ([CR 702.94]): a card cast as it is drawn.
//!
//! [CR 702.94]: https://yawgatog.com/resources/magic-rules/#R70294
//!
//! A card with miracle lists its cost as [`CastingOption::Miracle`] and its linked triggered
//! ability as [`Ability::miracle`]. As its owner draws it, if it is the first card they drew
//! this turn, they are asked whether to reveal it ([`as_drawn`]); a yes reveals it and makes
//! the ability trigger. The ability's cast is offered for the miracle cost alone
//! (`casting::costs::miracle_sets`), and only while the card is still the object that was
//! revealed.
//!
//! Implements: CR 702.94
//!
//! [`CastingOption::Miracle`]: vellum_card::CastingOption::Miracle
//! [`Ability::miracle`]: vellum_card::Ability::miracle

use vellum_card::{AbilityIx, Prompt, Purpose, TriggerEvent};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::{CardId, Seat};
use crate::layout::{Layout, Queue};
use crate::replacement;
use crate::resolution::Resolution;
use crate::state::{
    AbilityRef, Count, PendingTrigger, StackItem, State, TriggerInfo, TriggeredAbility,
};
use crate::table::Capability;
use crate::table::GameTable;
use vellum_kernel::query::zone_characteristics::{ELSEWHERE, Reach};

/// Offers `player`, who has just drawn the card in `slot`, to reveal it for its miracle cost
/// ([CR 702.94a]): "'Miracle [cost]' means 'You may reveal this card from your hand as you
/// draw it if it's the first card you've drawn this turn. When you reveal this card this way,
/// you may cast it by paying [cost] rather than its mana cost.'"
///
/// The question comes as the card is drawn, before the next card of the same instruction is,
/// since an instruction to draw several cards draws them one at a time (see CR 121.2). A card
/// drawn before the first turn, in an opening hand, is drawn in no turn. A card put into the
/// hand other than by a draw never comes here.
///
/// A yes reveals the card to every player and makes the linked ability trigger. It waits with
/// the other triggered abilities, so it goes on the stack the next time a player would receive
/// priority, after the instruction that drew the card has finished (see CR 603.3). The player
/// then plays with the card revealed ([CR 702.94b]): "they play with that card revealed until
/// that card leaves their hand, that ability resolves, or that ability otherwise leaves the
/// stack." Every player knows a revealed card until it is hidden anew, so the reveal itself is
/// all that rule needs here.
///
/// The question is answered as a replacement effect's choice is ([`replacement::answer`]): a
/// game with miracle runs its draws where they may pause ([`replacement::may_ask`]). Out of
/// line: only a game with a card with miracle comes here.
///
/// [CR 702.94a]: https://yawgatog.com/resources/magic-rules/#R70294a
/// [CR 702.94b]: https://yawgatog.com/resources/magic-rules/#R70294b
#[cold]
#[inline(never)]
pub(crate) fn as_drawn<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    let s = &*game.state;
    if s.turn().number() == 0
        || s.counted(
            game.table,
            Count::CardsDrawn,
            vellum_card::Span::ThisTurn,
            player,
        ) != L::Count::ONE
    {
        return Ok(());
    }
    if game.table.can(Capability::RevealFirstDraw) {
        reveal_for_permanents(game, player, slot)?;
    }
    let printed = miracle_ability(game.state, game.table, slot);
    let printed_cost = printed.and_then(|_| printed_miracle_cost(game.state, game.table, slot));
    let mut given_costs: L::Queue<(u8, Option<vellum_card::ManaCost>), ELSEWHERE> =
        Default::default();
    if is_given(game.table) {
        // The instruction that drew the card may have changed which effects there are.
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        let face_cost = drawn_face_cost(game.state, game.table, slot);
        for (reach, number) in given(game.state, game.table, slot) {
            hit_giver(game.state, game.table, reach);
            if let Some(grant) = game.table.keyed_grants().get(number) {
                let cost = if grant.keyword == vellum_card::GrantedKeyword::Miracle {
                    Some(grant.cost)
                } else if let vellum_card::GrantedKeyword::MiracleReduced(less) = grant.keyword {
                    face_cost.map(|printed| vellum_card::reduced_mana_cost(printed, less))
                } else {
                    None
                };
                given_costs.push((number, cost))?;
            }
        }
    }
    let has_other_cost = |cost: vellum_card::ManaCost| {
        printed_cost.is_some_and(|c| c != cost)
            || given_costs
                .iter()
                .any(|&(_, c)| c.is_some_and(|c| c != cost))
    };
    if let Some(ability) = printed {
        let cost = printed_cost.filter(|&c| has_other_cost(c));
        let ability = TriggeredAbility::own(ability);
        offer(game, player, slot, ability, TriggerInfo::default(), cost)?;
    }
    for &(number, given_cost) in given_costs.iter() {
        let cost = given_cost.filter(|&c| has_other_cost(c));
        let info = TriggerInfo::new(None, player, L::Count::from(number));
        offer(
            game,
            player,
            slot,
            TriggeredAbility::given_miracle(),
            info,
            cost,
        )?;
    }
    Ok(())
}

/// The printed mana cost of the card in `slot`, or `None` if it has no mana cost (see CR 118.6).
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a hand has the mana cost of its printed face"
)]
fn drawn_face_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<vellum_card::ManaCost> {
    let face = s.copiable(slot).face(t);
    face.has_mana_cost.then_some(face.cost)
}

/// Notes that the static ability at `reach` applied, for the coverage of card definitions.
#[allow(
    clippy::disallowed_methods,
    reason = "names the granting ability by its place on the granting permanent's face"
)]
fn hit_giver<L: Layout>(s: &State<L>, t: &GameTable, reach: Reach<L>) {
    let face = s.definition(reach.source).face(t);
    crate::coverage::hit(&face.abilities[usize::from(reach.ability)]);
}

/// Whether a card of the game gives cards in a hand miracle.
#[inline]
fn is_given(t: &GameTable) -> bool {
    t.keyed_grants().miracle_grants().next().is_some()
}

/// Each miracle that an effect gives the card in `slot` in a hand, with the number of its cost among
/// the game's grants.
pub(crate) fn given<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> impl Iterator<Item = (Reach<L>, u8)> {
    s.miracles_given(t, slot).filter_map(|(reach, grant)| {
        let mut grants = t.keyed_grants().miracle_grants();
        grants.find_map(|(number, given)| (given == grant).then_some((reach, number)))
    })
}

/// The number among the game's grants of the cost that the resolving miracle ability lets its card be
/// cast for, if an effect gave the card that miracle ([`as_drawn`]) and its face does not list it.
#[cold]
#[inline(never)]
pub(crate) fn given_cost<L: Layout>(resolution: &Resolution<'_, L>) -> Option<u8> {
    let StackItem::Triggered { of, info } = resolution.entry.item else {
        return None;
    };
    (of.ability.is_given_miracle())
        .then(|| u8::try_from(info.amount.to_i64()).expect("the number of a grant"))
}

/// Asks `player` whether to reveal the card in `slot` for its miracle `ability`, and has the ability
/// trigger if they do. `cost` is set when the card has more than one miracle cost, so the player
/// can tell the reveals apart.
fn offer<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    slot: L::Slot,
    ability: TriggeredAbility,
    info: TriggerInfo<L>,
    cost: Option<vellum_card::ManaCost>,
) -> Result<(), Full> {
    if !reveal(game, player, slot, Purpose::Miracle, cost)? {
        return Ok(());
    }
    let s = &mut *game.state;
    let (card, face) = s.definition(slot).record(game.table);
    let trigger = PendingTrigger {
        of: AbilityRef {
            source: Some(s.object_ref(slot)),
            card,
            face,
            ability,
            controller: player.into(),
        },
        info,
        words: None,
        batch: Default::default(),
    };
    s.queue_trigger(trigger)
}

/// Whether `player`'s next draw may ask whether to reveal a card with miracle ([`as_drawn`]):
/// they have drawn no card this turn and the top card of their library, the card a draw takes
/// (see CR 121.1: "A player draws a card by putting the top card of their library into their
/// hand."), has miracle.
///
/// This reads which card is on top, which no player knows. The answer only chooses whether a
/// run is made on a copy of the state, and a run that meets no question does the same on
/// either, so nothing a player could not know changes what happens. In a game with a card that gives
/// cards in a hand miracle, any card may ask. It holds only while that
/// card stays the one drawn: the caller makes sure nothing replaces the draw and no replay of
/// a save binds another card to the slot as it is drawn ([`crate::chance::replaying`]).
pub(crate) fn may_ask_on_next_draw<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    s.counted(t, Count::CardsDrawn, vellum_card::Span::ThisTurn, player)
        .to_i64()
        == 0
        && (t.can(Capability::RevealFirstDraw)
            || is_given(t)
            || s.library_cards_from_top(player)
                .next()
                .is_some_and(|slot| miracle_ability(s, t, slot).is_some()))
}

/// The index of the miracle triggered ability of the card in `slot`, if its face has one
/// ([`vellum_card::Ability::miracle`]). A card in a hand has its printed characteristics.
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a hand has the abilities of its printed face"
)]
fn miracle_ability<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<AbilityIx> {
    let abilities = s.copiable(slot).face(t).abilities;
    let index = abilities.iter().position(|ability| {
        ability
            .trigger()
            .is_some_and(|trigger| trigger.event == TriggerEvent::Miracle)
    })?;
    Some(AbilityIx::new(u8::try_from(index).ok()?))
}

/// The miracle cost of the card in `slot`, if its printed face has one
/// ([`vellum_card::CastingOption::Miracle`]). A card in a hand has its printed characteristics.
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a hand has the abilities of its printed face"
)]
fn printed_miracle_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<vellum_card::ManaCost> {
    s.copiable(slot).face(t).casting.iter().find_map(|option| {
        if let vellum_card::CastingOption::Miracle(cost) = option {
            Some(*cost)
        } else {
            None
        }
    })
}

/// Each ability offers its own reveal, even if another one already revealed this card.
/// See CR 121.2: "If a player is instructed to draw multiple cards, that player performs
/// that many individual card draws."
fn reveal<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    slot: L::Slot,
    purpose: Purpose,
    cost: Option<vellum_card::ManaCost>,
) -> Result<bool, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let prompt = match cost {
        // `count` marks that the card has more than one miracle cost, since `{0}` is `ManaCost::NONE`.
        Some(cost) => Prompt::new(purpose).count(1).cost(cost),
        None => Prompt::new(purpose),
    };
    let d = Decision::options(player, DecisionKind::YesNo, options, prompt)
        .about(Bitboard::single(slot));
    let answer = replacement::answer(game.state, game.sink, &d)?;
    if d.candidates.option(answer) != Some(Opt::Yes) {
        return Ok(false);
    }
    game.state.reveal(game.sink, player, slot);
    Ok(true)
}

/// Handles permanents controlled by `player` that reveal the first card drawn in a turn:
///
/// - Compulsory on the controller's own turn (`TriggerEvent::RevealFirstDrawOnYourTurn`,
///   see CR 121.1, see CR 603.2, see CR 701.20a): grouped by source so a permanent with
///   several branches (such as land and nonland) reveals the card once publicly and queues
///   only the matching branch.
/// - Compulsory on every turn (`TriggerEvent::RevealFirstDrawEachTurn`), in the same groups.
///   Each permanent that reveals the card names the one card revealed.
/// - Optional on each turn (`TriggerEvent::RevealFirstDraw`): offers each reveal even for
///   a card that cannot trigger the ability, checks the filter after the choice, and queues
///   one trigger for every matching reveal (see CR 603.2: "Whenever a game event or game
///   state matches a triggered ability's trigger event, that ability automatically triggers.").
///
/// The trigger names both the permanent and the drawn card so each can leave independently.
fn reveal_for_permanents<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    let t = game.table;
    crate::continuous::layers::refresh(game.state, t, game.sink)?;
    let s = &*game.state;
    let on_your_turn = s.turn().active() == player;
    let mut compulsory: L::Queue<(PendingTrigger<L>, vellum_card::Words, bool), 16> =
        Default::default();
    let mut offers: L::Queue<(PendingTrigger<L>, vellum_card::Words), 16> = Default::default();
    for &source in s.battlefield() {
        if s.derived(source).controller != player {
            continue;
        }
        let mut first_compulsory_for_source = true;
        for (index, ability) in s.abilities(t, source) {
            let Some(trigger) = ability.trigger() else {
                continue;
            };
            let is_compulsory = trigger.event == TriggerEvent::RevealFirstDrawEachTurn
                || (on_your_turn && trigger.event == TriggerEvent::RevealFirstDrawOnYourTurn);
            if !is_compulsory && trigger.event != TriggerEvent::RevealFirstDraw {
                continue;
            }
            let Some((definition, origin)) = crate::casting::ability_origin(s, t, source, index)
            else {
                continue;
            };
            // A hidden slot can be dealt a different card after a shuffle. Keep the
            // revealed card's game index in the trigger's amount (see CR 608.2h).
            let revealed = s.printed_card(slot).record(t).0;
            let number = L::Count::saturating_from_usize(revealed.index());
            let (card, face) = definition.record(t);
            let pending = PendingTrigger {
                of: AbilityRef {
                    source: Some(s.object_ref(source)),
                    card,
                    face,
                    ability: origin.into(),
                    controller: player.into(),
                },
                info: TriggerInfo::new(Some(s.object_ref(slot)), player, number),
                words: None,
                batch: Default::default(),
            };
            let words = s.ability_words(t, source, index);
            if is_compulsory {
                compulsory.push((pending, words, first_compulsory_for_source))?;
                first_compulsory_for_source = false;
            } else {
                offers.push((pending, words))?;
            }
        }
    }
    for &(mut pending, words, first_for_source) in compulsory.iter() {
        if first_for_source {
            game.state.reveal(game.sink, player, slot);
        }
        enqueue_if_revealed_matches(game, t, player, slot, &mut pending, words)?;
    }
    for &(mut pending, words) in offers.iter() {
        if !reveal(game, player, slot, Purpose::RevealFirstDraw, None)? {
            continue;
        }
        enqueue_if_revealed_matches(game, t, player, slot, &mut pending, words)?;
    }
    Ok(())
}

/// Enqueues `pending` when `slot` matches its trigger's subject filter.
fn enqueue_if_revealed_matches<L: Layout>(
    game: &mut Game<'_, L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    pending: &mut PendingTrigger<L>,
    words: vellum_card::Words,
) -> Result<(), Full> {
    let ability = crate::stack::trigger::ability(t, &pending.of);
    if let Some(vellum_card::Subject::A(filter)) = ability.trigger().map(|tr| tr.subject)
        && filter.matches(game.state, t, slot, player, &words)
    {
        if !words.is_none() {
            pending.words = Some(game.state.capture_ability_words(words)?);
        }
        crate::stack::trigger::enqueue(game.state, t, *pending)?;
    }
    Ok(())
}
