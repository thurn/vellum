//! Optional effects ([`Effect::May`]). The effect determines what the question describes,
//! and the interpreter skips a draw, exile, library, mill, reveal, or sacrifice question when that
//! instruction would do nothing or is impossible. [`yes_no`] records the player's answer.
//!
//! Implements: none. The resolution choice rule belongs to the choices module.

use vellum_card::{
    Amount, ChoiceEffect, CounterChoice, CounterKind, DesignationEffect, Effect, FaceDownEffect,
    KeywordEffect, Modification, Objects, Place, Players, Zone,
};
use vellum_kernel::Number as _;

use crate::actions::{sacrifice, search};
use crate::bitboard::Bitboard;
use crate::card::{Flow, Prompt, Purpose, Stop};
use crate::continuous::{layers, rule_change};
use crate::filter::Filter;
use crate::ids::Seat;
use crate::interpret::scene::Outcome;
use crate::interpret::{Run, choices::yes_no};
use crate::layout::Layout;
use crate::state::RuleKind;

/// The yes or no of an [`Effect::May`], about nothing but the effect.
const MAY: Prompt = Prompt::new(Purpose::May);

/// The yes or no of an [`Effect::May`] whose whole effect is to exile cards: whether to move
/// them there.
const MAY_EXILE: Prompt = Prompt::new(Purpose::Move).places(Place::Exile, Place::None);

/// The yes or no of an [`Effect::May`] whose effect is a search: "you may search your
/// library".
const MAY_SEARCH: Prompt = Prompt::new(Purpose::MaySearch);

/// Whether the question of an [`Effect::May`] over `effect` says nothing of what the effect does: it
/// is several instructions, and not one of the runs that [`instruction`] asks about by their first.
pub(super) const fn asks_plainly(effect: &Effect) -> bool {
    matches!(effect, Effect::Sequence([first, ..]) if !matches!(
        first,
        Effect::Search { .. } | Effect::Mill { .. } | Effect::Modify { .. }
    ))
}

/// Asks `player` the plain question ([`asks_plainly`]), before anything is done.
pub(crate) fn agrees<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat) -> Result<bool, Stop> {
    let (game, resolution) = run.resolving();
    let agreed = yes_no(game, resolution, player, MAY, Bitboard::EMPTY)?;
    if agreed {
        // "Do this only once each turn": the yes is the action taken (see CR 603.2h).
        run.took_optional_action()?;
    }
    Ok(agreed)
}

/// [`Effect::FirstWilling`]: offers an optional action to each player of `players` in turn
/// order (starting with the active player, see [CR 101.4]). The first player who accepts is
/// bound to [`Players::ThatPlayer`] and `accept` runs once for them; if every player declines,
/// `decline` runs once.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
#[cold]
#[inline(never)]
pub(super) fn first_willing<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    accept: &'static Effect,
    decline: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let before = run.registers.outcome;
    let outer = run.registers.that_player;
    let steps = if let Effect::Sequence(steps) = accept {
        steps
    } else {
        std::slice::from_ref(accept)
    };
    if let [
        first @ Effect::Choice(ChoiceEffect::OneOfBy {
            player: Players::ThatPlayer,
            effects,
            villainous: false,
        }),
        rest @ ..,
    ] = steps
    {
        crate::coverage::hit(first);
        return first_choosing(run, players, effects, rest, decline);
    }
    // A move is asked about with the objects it moves, and not at all with none to move.
    let moved = if let Effect::PutIntoGraveyard(objects)
    | Effect::Sequence(&[Effect::PutIntoGraveyard(objects), ..]) = *accept
    {
        Some((objects, Zone::Graveyard, Place::Graveyard))
    } else if let Effect::Sequence(&[Effect::Exile(objects @ Objects::Those), ..]) = *accept {
        Some((objects, Zone::Exile, Place::Exile))
    } else {
        None
    };
    let (mut prompt, mut about) = (MAY, Bitboard::EMPTY);
    if let Some((objects, zone, place)) = moved {
        about = run.elsewhere_than(objects, zone);
        if about.is_empty() {
            run.registers.outcome = before;
            run.carry_out(decline)?;
            return Ok(run.registers.outcome);
        }
        prompt = Prompt::new(Purpose::Move).places(place, Place::None);
    }
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let agreed = yes_no(game, resolution, player, prompt, about)?;
        if agreed {
            run.took_optional_action()?;
            run.registers.that_player = Some(player);
            run.registers.outcome = before;
            run.carry_out(accept)?;
            run.registers.that_player = outer;
            return Ok(run.registers.outcome);
        }
    }
    run.registers.outcome = before;
    run.carry_out(decline)?;
    Ok(run.registers.outcome)
}

/// [`first_willing`] for "any player may [do this] or [do that]": one question offers each player
/// both actions and declining (see [CR 608.2d]): "the player announces these while applying the
/// effect." `rest` runs after the action that the first player to choose one takes.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn first_choosing<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    effects: &'static [Effect],
    rest: &'static [Effect],
    decline: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let before = run.registers.outcome;
    let outer = run.registers.that_player;
    for player in run.in_turn_order(players) {
        run.registers.that_player = Some(player);
        let offer = super::one_of::Offer::OrNone;
        let chosen = super::one_of::choose(run, player, effects, offer)?;
        if let Some(effect) = chosen {
            run.registers.outcome = before;
            run.carry_out(effect)?;
            let outcome = run.registers.outcome;
            let outcome = run.carry_out_sequence_after(outcome, rest)?;
            run.registers.that_player = outer;
            return Ok(outcome);
        }
    }
    run.registers.that_player = outer;
    run.registers.outcome = before;
    run.carry_out(decline)?;
    Ok(run.registers.outcome)
}

/// [`Effect::May`] asks the named player whether to apply the effect (see [CR 608.2d]):
/// "the player announces these while applying the effect." An exile question names the
/// cards to exile ([`Purpose::Move`]), and a search question names what it may find
/// ([`Purpose::MaySearch`]). A draw question says how many cards the player would draw
/// ([`Purpose::MayDraw`]), and is skipped when that is none. A question about damage to one
/// permanent says how much and to which ([`Purpose::MayDamage`]). The result is the chosen effect's outcome, or nothing when
/// no player was named, the question was skipped, or the player declined. An optional choice
/// of a permanent to sacrifice skips its question when no permanent qualifies
/// (see [CR 608.2d]): "The player can’t choose an option that’s illegal or impossible".
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    effect: &'static Effect,
) -> Flow {
    let Some(player) = run.one(player) else {
        return run.carry_out_or_nothing(None);
    };
    // See CR 608.2d: "the player announces these while applying the effect." Where the same
    // player makes both choices, the chooser for the instructions can also take a decline.
    if let Effect::OneOf(effects) = *effect
        && player == run.you()
    {
        crate::coverage::hit(effect);
        return super::one_of::instruction(run, player, effects, super::one_of::Offer::OrNone);
    }
    if let Effect::Draw {
        player: drawers, ..
    } = *effect
        && draws_nothing(run, drawers)
    {
        return run.carry_out_or_nothing(None);
    }
    // Choosing how many counters to move already offers zero as declining (see CR 608.2d), so
    // skip the separate yes/no question.
    if matches!(
        *effect,
        Effect::Choice(ChoiceEffect::Counters(CounterChoice::MoveAnyNumber { .. }))
    ) && run.one(Players::You) == Some(player)
    {
        return run.carry_out(effect);
    }
    // A search's question names what it finds ("Search your library for an artifact card
    // with mana value 1 or less?").
    let mut described = Filter::Any;
    let (prompt, about) = match *effect {
        Effect::DealDamage {
            to: vellum_card::Recipients::Players(who @ Players::ControllerOf(objects)),
            amount: amount @ Amount::Power(vellum_card::Objects::This),
        } if run.one(who) == Some(player) => {
            let damage = run.scene().count_amount(amount)?;
            (
                MAY.places(Place::None, Place::Graveyard)
                    .count(u16::try_from(damage).unwrap_or(u16::MAX)),
                run.scene().objects(objects),
            )
        }
        // With nothing to look at there is no question: "you may look at each face-down creature
        // that's attacking or blocking" with none, or at a hand with no cards (see CR 608.2d:
        // "The player can’t choose an option that’s illegal or impossible").
        Effect::LookAt { cards, .. } => {
            if run.scene().objects(cards).is_empty() {
                return run.carry_out_or_nothing(None);
            }
            (MAY, Bitboard::EMPTY)
        }
        Effect::Exile(cards) | Effect::ExileLinked(cards) => {
            let whole_hand = cards.is_whole_hand();
            let cards = run.to_exile(cards);
            if !cards.is_empty() {
                (MAY_EXILE, cards)
            } else if whole_hand {
                // "You may exile your hand" may be chosen with no card in it, and "if you do"
                // then holds. The question can name no card.
                (MAY, cards)
            } else {
                return run.carry_out_or_nothing(None);
            }
        }
        // So is a run that begins with one: "you may search your library for a Plains card ....
        // If you search your library this way, shuffle." When a rule stops the player who would
        // search, the search can't be chosen (see CR 608.2d, see CR 101.2).
        Effect::Search {
            player: searchers,
            filter,
            ..
        }
        | Effect::Sequence(
            &[
                Effect::Search {
                    player: searchers,
                    filter,
                    ..
                },
                ..,
            ],
        ) => {
            if let Some(searcher) = run.one(searchers)
                && cant_search(run, searcher, searcher)?
            {
                return run.carry_out_or_nothing(None);
            }
            if let Effect::Search { count, .. } = *effect
                && search::instructed(run, searchers, count)?.is_none()
            {
                return run.carry_out_or_nothing(None);
            }
            described = filter;
            (MAY_SEARCH, Bitboard::EMPTY)
        }
        Effect::SearchZones {
            searcher,
            owner,
            zones,
            filter,
            ..
        } => {
            if zones == [Zone::Library]
                && let (Some(searcher), Some(owner)) = (run.one(searcher), run.one(*owner))
                && cant_search(run, searcher, owner)?
            {
                return run.carry_out_or_nothing(None);
            }
            described = filter;
            (MAY_SEARCH, Bitboard::EMPTY)
        }
        // The question counts the cards of the player it asks. A draw by someone else ("you
        // may have target opponent draw three cards") keeps the general question, because
        // "Draw 3 cards?" would read as the asked player's own draw.
        Effect::Draw {
            player: drawers,
            count,
        } => {
            let cards = run.scene().count_amount(count)?;
            if cards == 0 {
                return run.carry_out_or_nothing(None);
            }
            if run.one(drawers) == Some(player) {
                let cards = u16::try_from(cards).unwrap_or(u16::MAX);
                (Prompt::new(Purpose::MayDraw).count(cards), Bitboard::EMPTY)
            } else {
                (MAY, Bitboard::EMPTY)
            }
        }
        // "That creature's controller may have this artifact deal 1 damage to it": the
        // question says how much damage and to which permanent.
        Effect::DealDamage {
            to: vellum_card::Recipients::Permanents(objects),
            amount,
        } => {
            let onto = run.scene().objects(objects);
            if onto.sole().is_some() {
                let damage = run.scene().count_amount(amount)?;
                let damage = u16::try_from(damage).unwrap_or(u16::MAX);
                (Prompt::new(Purpose::MayDamage).count(damage), onto)
            } else {
                (MAY, Bitboard::EMPTY)
            }
        }
        // No question when the library holds too few cards (see CR 701.17b): "If given the
        // choice to do so, they can't choose to take that action." Another player who is to
        // mill mills what they have.
        Effect::Mill {
            player: millers,
            count,
        }
        | Effect::Sequence(
            &[
                Effect::Mill {
                    player: millers,
                    count,
                },
                ..,
            ],
        ) => {
            if run.one(millers) == Some(player) {
                let cards = run.scene().count_amount(count)?;
                let held = run.state().library(player).len();
                if usize::try_from(cards).map_or(true, |cards| cards > held) {
                    return run.carry_out_or_nothing(None);
                }
            }
            (MAY, Bitboard::EMPTY)
        }
        Effect::Shuffle { .. } => (Prompt::new(Purpose::MayShuffle), Bitboard::EMPTY),
        // No question when the totals can't be exchanged, or are equal.
        effect @ (Effect::ExchangeLife { .. } | Effect::ExchangeLifeBetween(_)) => {
            use crate::game::life;
            let pair = life::exchange_pair(run, &effect);
            let you = run.resolution().controller();
            let totals = pair.and_then(|(a, b)| Some((a, life::exchangeable(run, a, b)?)));
            let Some((first, (yours, theirs))) = totals else {
                return run.carry_out_or_nothing(None);
            };
            if first == you {
                let shown = |life: i64| u16::try_from(life.max(0)).unwrap_or(u16::MAX);
                let prompt = Prompt::new(Purpose::MayExchangeLife)
                    .count(shown(yours))
                    .most(shown(theirs));
                (prompt, Bitboard::EMPTY)
            } else {
                // Neither total is the asker's, so the question names none.
                (MAY, Bitboard::EMPTY)
            }
        }
        // "The player can’t choose an option that’s illegal or impossible" (see CR 608.2d): no
        // question about a permanent that can't be turned face up.
        Effect::TurnFaceUp(objects) => {
            let turning = run.permanents(objects).slots();
            let game = run.game();
            let turning = turning.filter(|slot| {
                crate::objects::face_down::can_turn_up(game.state, game.table, slot)
            });
            if turning.is_empty() {
                return run.carry_out_or_nothing(None);
            }
            (MAY, turning)
        }
        // Nor about a permanent that can't transform or has no other face.
        Effect::Transform(objects) | Effect::Keyword(&KeywordEffect::Convert(objects)) => {
            let turning = crate::actions::transform::transformable(run, objects);
            if turning.is_empty() {
                return run.carry_out_or_nothing(None);
            }
            (MAY, turning)
        }
        Effect::TurnFaceDown(objects)
        | Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::TurnFaceDownAs(objects, _))) => {
            let turning = run.permanents(objects).slots();
            let game = run.game();
            let turning = turning.filter(|slot| {
                crate::objects::turn_down::can_turn_down(game.state, game.table, slot)
            });
            if turning.is_empty() {
                return run.carry_out_or_nothing(None);
            }
            (MAY, turning)
        }
        // Nor about doors where there is none to unlock or lock.
        Effect::Doors { rooms, how } => {
            if crate::objects::room::doors(run, rooms, how)?.is_empty() {
                return run.carry_out_or_nothing(None);
            }
            (MAY, run.permanents(rooms).slots())
        }
        Effect::Reveal(cards) => {
            let cards = run.scene().objects(cards);
            if cards.is_empty() {
                return run.carry_out_or_nothing(None);
            }
            (MAY, cards)
        }
        Effect::SacrificeChosen {
            player,
            filter,
            other,
            ..
        } => {
            if run
                .in_turn_order(player)
                .all(|who| sacrifice::candidates(run, who, filter, other).is_empty())
            {
                return run.carry_out_or_nothing(None);
            }
            (MAY, Bitboard::EMPTY)
        }
        // Nor about a permanent that has left the battlefield or that another player controls by
        // now: "you may sacrifice it".
        Effect::Sacrifice(objects) => {
            if sacrifice::impossible(run, objects)? {
                return run.carry_out_or_nothing(None);
            }
            (MAY, Bitboard::EMPTY)
        }
        Effect::Fight(first, second) => {
            // No question when there is no fight to choose: either side names no creature on
            // the battlefield.
            let fighters = run.fighters(first, second);
            if fighters.is_empty() {
                return run.carry_out_or_nothing(None);
            }
            (Prompt::new(Purpose::Fight), fighters)
        }
        // Graft's move asks only when a counter could move, about the permanent that would
        // get it (see CR 122.5).
        Effect::MoveCounter {
            kind: Some(kind),
            from,
            to,
        } => {
            let sources = run.permanents(from).slots();
            let onto = run.permanents(to).slots();
            let (Some(source), Some(one)) = (sources.sole(), onto.sole()) else {
                return run.carry_out_or_nothing(None);
            };
            if source == one
                || run.state().counters_of(source, kind).is_zero()
                || all_barred(run, onto, kind)
            {
                return run.carry_out_or_nothing(None);
            }
            let index = CounterKind::ALL
                .iter()
                .position(|&k| k == kind)
                .unwrap_or(0);
            let prompt = Prompt::new(Purpose::Graft).most(u16::try_from(index).unwrap_or(0));
            (prompt, onto)
        }
        // Nor about counters that none of the permanents or players named can have.
        Effect::AddCounters { objects, kind, .. }
            if let onto = run.permanents(objects).slots()
                && all_barred(run, onto, kind) =>
        {
            return run.carry_out_or_nothing(None);
        }
        Effect::AddPlayerCounters {
            player: getters,
            kind,
            ..
        } if gets_nothing(run, getters, kind)? => {
            return run.carry_out_or_nothing(None);
        }
        // "You may have target opponent gain control of target permanent you control" is no
        // choice once either target is illegal (see CR 608.2d).
        Effect::Modify {
            objects,
            modifications: &[Modification::ControlBy(to)],
            ..
        }
        | Effect::Sequence(
            &[
                Effect::Modify {
                    objects,
                    modifications: &[Modification::ControlBy(to)],
                    ..
                },
                ..,
            ],
        ) => {
            let given = run.permanents(objects).slots();
            if given.is_empty() || run.one(*to).is_none() {
                return run.carry_out_or_nothing(None);
            }
            (MAY, given)
        }
        // Nothing is left to become a copy: "you may have Lazav become a copy of that card" once
        // Lazav has left the battlefield (see CR 608.2d).
        Effect::BecomeCopy { objects, of, .. } => {
            let copies = run.permanents(objects).slots();
            // Nor when no target was chosen to copy.
            if copies.is_empty() || no_target_to_copy(run, of) {
                return run.carry_out_or_nothing(None);
            }
            (MAY, copies)
        }
        // Nor about a token copy of a target when none was chosen (see CR 608.2d).
        Effect::CreateCopies { of, .. } if no_target_to_copy(run, of) => {
            return run.carry_out_or_nothing(None);
        }
        // Nor about a card to put into a library when there is none: "you may put that card on the
        // bottom of your library" after an empty library revealed no card (see CR 608.2d). Nor
        // about returning a card that has left the graveyard in the meantime.
        Effect::PutIntoLibrary { objects, .. }
        | Effect::Choice(ChoiceEffect::ReturnEitherFace(objects))
            if run.scene().objects(objects).is_empty() =>
        {
            return run.carry_out_or_nothing(None);
        }
        // Nor about putting the card that a permanent became onto the battlefield, where a token
        // became none, the card has moved again, or a face-down permanent was an instant or sorcery
        // card. "Do this only once each turn" is then not used up, because its action was not taken
        // (see CR 603.2h).
        Effect::PutOntoBattlefield(&vellum_card::PutOnto {
            objects: objects @ Objects::TriggeredOnIn(_),
            ..
        }) => {
            let t = run.game().table;
            let s = run.state();
            let cards = run.scene().objects(objects);
            if cards.all(|slot| crate::zones::is_instant_or_sorcery(s, t, slot)) {
                return run.carry_out_or_nothing(None);
            }
            (MAY, Bitboard::EMPTY)
        }
        // Nor about putting revealed cards into graveyards when nothing was revealed.
        Effect::PutIntoGraveyard(Objects::Those)
            if run.scene().objects(Objects::Those).is_empty() =>
        {
            return run.carry_out_or_nothing(None);
        }
        // "The player can’t choose an option that’s illegal or impossible" (see CR 608.2d): with
        // nothing to behold there is no question.
        Effect::Keyword(&KeywordEffect::Behold { filter }) => {
            if super::keyword::beholdable(run, *filter).is_empty() {
                return run.carry_out_or_nothing(None);
            }
            described = *filter;
            (MAY, Bitboard::EMPTY)
        }
        // Nor about anting an object that the player doesn't own, or the top card of an empty
        // library.
        Effect::Keyword(&KeywordEffect::Ante(&vellum_card::AnteEffect::Ante(objects))) => {
            let cards = super::keyword::antable(run, objects);
            if cards.is_empty() {
                return run.carry_out_or_nothing(None);
            }
            (MAY, cards)
        }
        // Nor about a creature that can't become suspected, or that isn't: the question is about
        // those whose status would change.
        Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Suspect(objects) | DesignationEffect::Unsuspect(objects),
        )) => {
            let permanents = run.permanents(objects).slots();
            let suspecting = matches!(
                effect,
                Effect::Keyword(KeywordEffect::Designation(DesignationEffect::Suspect(_)))
            );
            let changing = super::keyword::changing_suspicion(run, permanents, suspecting);
            if changing.is_empty() {
                return run.carry_out_or_nothing(None);
            }
            (MAY, changing)
        }
        // Nor about an Aura that would stay where it is.
        Effect::AttachToPlayer { aura, player } => {
            if crate::actions::attach::player_moves(run, aura, player).is_none() {
                return run.carry_out_or_nothing(None);
            }
            (MAY, Bitboard::EMPTY)
        }
        // Nor about an exchange of control that can't be completed.
        Effect::ExchangeControl(first, second) => {
            if !crate::continuous::can_exchange(run, first, second) {
                return run.carry_out_or_nothing(None);
            }
            (MAY, Bitboard::EMPTY)
        }
        Effect::ExchangeRulesText(first, second, _) => {
            if !crate::continuous::rules_text::can_exchange(run, first, second) {
                return run.carry_out_or_nothing(None);
            }
            (MAY, Bitboard::EMPTY)
        }
        Effect::Sequence(_)
        | Effect::RollDie(vellum_card::Roll { .. })
        | Effect::RollAgain
        | Effect::ReverseTurnOrder
        | Effect::If { .. }
        | Effect::May { .. }
        | Effect::Unless { .. }
        | Effect::UnlessAny { .. }
        | Effect::EachMayPay { .. }
        | Effect::ForEachPlayer { .. }
        | Effect::ForEachObject { .. }
        | Effect::ForEachTarget { .. }
        | Effect::ForEachColor(_)
        | Effect::WithSavedCount(..)
        | Effect::OneOf(_)
        | Effect::Repeat { .. }
        | Effect::Choose { .. }
        | Effect::ChooseCards { .. }
        | Effect::Keep(_)
        | Effect::ChooseAtRandom(_)
        | Effect::ChooseRandomUpTo { .. }
        | Effect::ChooseFor(_)
        | Effect::ChooseValue { .. }
        | Effect::Choice(_)
        | Effect::Counter(_)
        | Effect::CounterInto { .. }
        | Effect::CopySpell { .. }
        | Effect::Destroy { .. }
        | Effect::Regenerate(_)
        | Effect::RegenerateThen(_)
        | Effect::RemoveAllDamage(_)
        | Effect::Tap(_)
        | Effect::Untap(_)
        | Effect::SwapTapped(_)
        | Effect::SkipNextUntap(_)
        | Effect::Unattach(_)
        | Effect::ReattachAura { .. }
        | Effect::ReattachEachToChosenOpponent(_)
        | Effect::ExiledInstead { .. }
        | Effect::PhaseOut(_)
        | Effect::PhaseOutUntilThisLeaves { .. }
        | Effect::Goad(_)
        | Effect::SetPrepared { .. }
        | Effect::ExileUntilThisLeaves(_)
        | Effect::ReturnToHand(_)
        | Effect::PutIntoGraveyard(_)
        | Effect::ReturnToBattlefield(_)
        | Effect::PutOntoBattlefield(_)
        | Effect::PutOntoAttached { .. }
        | Effect::PutOntoAttachedToPlayer { .. }
        | Effect::ReturnTransformed { .. }
        | Effect::ReturnTransformedAttached(_)
        | Effect::ReturnFlipped(_)
        | Effect::ReturnWithLandsTapped(_)
        | Effect::Meld(_)
        | Effect::MeldAttacking(_)
        | Effect::Flip(_)
        | Effect::BecomeBlocked(_)
        | Effect::PutIntoLibrary { .. }
        | Effect::PutBack { .. }
        | Effect::PutAnyOnBottom { .. }
        | Effect::ExchangeZones(_)
        | Effect::SacrificeAndReturn { .. }
        | Effect::ShuffleInto { .. }
        | Effect::ShuffleTogether { .. }
        | Effect::Dig { .. }
        | Effect::ExileUntil { .. }
        | Effect::RevealUntil { .. }
        | Effect::RevealUntilCounted { .. }
        | Effect::Fateseal { .. }
        | Effect::Discard { .. }
        | Effect::DiscardCards(_)
        | Effect::DiscardUpTo { .. }
        | Effect::DrawUpTo { .. }
        | Effect::DiscardAtRandom { .. }
        | Effect::DiscardAnyNumberAtRandom { .. }
        | Effect::Scry { .. }
        | Effect::Surveil { .. }
        | Effect::Explore(_)
        | Effect::Discover { .. }
        | Effect::Keyword(_)
        | Effect::ManifestDread(_)
        | Effect::Manifest(_)
        | Effect::Amass { .. }
        | Effect::Subgame
        | Effect::FlipCoin(_)
        | Effect::Throw(_)
        | Effect::DealDamageSplit { .. }
        | Effect::DamageTargetAndCreatures { .. }
        | Effect::DealDamageToPlayerOrPlaneswalker { .. }
        | Effect::DealDamageFromExcess { .. }
        | Effect::DealDamageFrom { .. }
        | Effect::DealDamageToThemselves(_)
        | Effect::DealDamageByEach { .. }
        | Effect::MutualDamage { .. }
        | Effect::DealDamage { .. }
        | Effect::DealDamageToEach { .. }
        | Effect::DealDamageExcess { .. }
        | Effect::DealDamageUnpreventable { .. }
        | Effect::DealDamageUnstoppable { .. }
        | Effect::PreventDamage { .. }
        | Effect::GainLife { .. }
        | Effect::LoseLife { .. }
        | Effect::LoseLifeUnlessEach { .. }
        | Effect::SetLife { .. }
        | Effect::NoteLifeTotal(_)
        | Effect::LinkPlayer(_)
        | Effect::ForLinkedPlayer(_)
        | Effect::OwnersPut(_)
        | Effect::LinkChosen
        | Effect::NoteLifeLost
        | Effect::GainLinkedLife
        | Effect::CreateTokens { .. }
        | Effect::CreateTokensTogether(..)
        | Effect::CreateTokensOfEach { .. }
        | Effect::CreateSizedTokens(_)
        | Effect::CreateTokensWithCounters(_)
        | Effect::CreateTokensBlocking(_)
        | Effect::CreateTokensAttachedToPlayer { .. }
        | Effect::CreateCopies { .. }
        | Effect::Mutate(_)
        | Effect::AddCounters { .. }
        | Effect::AddCounterOfChoice { .. }
        | Effect::AddRandomMissingCounter { .. }
        | Effect::Airbend(_)
        | Effect::PutCountersOf { .. }
        | Effect::AddCountersToBoth { .. }
        | Effect::AddCounterKinds { .. }
        | Effect::PutOneOfEachTriggeredCounterKind(_)
        | Effect::PutTriggeredCounters(_)
        | Effect::AddCountersUpTo { .. }
        | Effect::EntersWithAdditional { .. }
        | Effect::Earthbend { .. }
        | Effect::Assimilate(_)
        | Effect::AddPlayerCounters { .. }
        | Effect::MoveCounter { kind: None, .. }
        | Effect::MoveOneOfEachMissingCounter { .. }
        | Effect::MoveSomeCounters { .. }
        | Effect::DistributeCounters { .. }
        | Effect::DistributeCountersBy { .. }
        | Effect::MayPayAnyLife { .. }
        | Effect::MayPayUpTo { .. }
        | Effect::MayPayAnyTimes { .. }
        | Effect::MayPayBoundedX { .. }
        | Effect::MayPayAnyCounters { .. }
        | Effect::MayPay { .. }
        | Effect::RemoveCounters { .. }
        | Effect::RemovePlayerCounters { .. }
        | Effect::RemoveAllCounters(_)
        | Effect::RemoveAllCountersFrom(_)
        | Effect::DoubleCounters { .. }
        | Effect::DoublePlayerCounters { .. }
        | Effect::Monstrosity(_)
        | Effect::Adapt(_)
        | Effect::MarkAbilityUsed
        | Effect::ItBecomes(_)
        | Effect::ChangeSpeed { .. }
        | Effect::Proliferate
        | Effect::Mana(_)
        | Effect::Modify { .. }
        | Effect::ModifyByChoice(_)
        | Effect::ChangeText { .. }
        | Effect::ExchangeLifeAndPower { .. }
        | Effect::ExchangeLifeAndToughness { .. }
        | Effect::Attach { .. }
        | Effect::EquipPlaneswalker(_)
        | Effect::ChangeRule { .. }
        | Effect::ReplaceDamage { .. }
        | Effect::ReplaceUntil { .. }
        | Effect::ReplaceNextDraw { .. }
        | Effect::ChangeMana { .. }
        | Effect::GainGraveyardCast { .. }
        | Effect::GrantCardAbility(_)
        | Effect::PermitCast { .. }
        | Effect::PermitCastFreeFor { .. }
        | Effect::MayCast { .. }
        | Effect::MayCastUpTo { .. }
        | Effect::UntapUpTo { .. }
        | Effect::Delay { .. }
        | Effect::GrantTrigger { .. }
        | Effect::Reflexive { .. }
        | Effect::GetEmblem { .. }
        | Effect::WinGame(_)
        | Effect::DrawGame
        | Effect::TakeDesignation { .. }
        | Effect::VentureIntoUndercity { .. }
        | Effect::Venture { .. }
        | Effect::RingTempts(_)
        | Effect::LoseGame(_)
        | Effect::FirstWilling(..)
        | Effect::FirstToPay { .. }
        | Effect::ControlPlayer(..)
        | Effect::ControlPlayerBy { .. }
        | Effect::RestartGame { .. }
        | Effect::CumulativeUpkeep
        | Effect::OnStack(_)
        | Effect::EndTurn
        | Effect::AdditionalStep(_)
        | Effect::AdditionalStepPhases(..)
        | Effect::AdditionalPhases { .. }
        | Effect::PhasesAfterSecondMain(_)
        | Effect::ExtraTurn(..)
        | Effect::Wish { .. }
        | Effect::Bring(_) => (MAY, Bitboard::EMPTY),
    };
    let (game, resolution) = run.resolving();
    let agreed = resolution.described_by(described, |resolution| {
        yes_no(game, resolution, player, prompt, about)
    })?;
    if agreed {
        // "Do this only once each turn": the yes is the action taken (see CR 603.2h).
        run.took_optional_action()?;
        run.carry_out(effect)?;
        // The player chose to draw (see [CR 608.2d]: "the player announces these while
        // applying the effect"). That choice satisfies "if you do" even when a replacement
        // effect replaces every draw.
        //
        // [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
        // Accepting damage pays the cost even if all of it is prevented (see CR 118.12): the
        // clause "checks whether the player chose to pay an optional cost or started to pay a
        // mandatory cost, regardless of what events actually occurred." Searching with a stated
        // quality can find nothing (see CR 701.23b). "If you don't" after moving revealed
        // cards asks what was chosen, though a replacement effect stops the moves.
        if matches!(
            effect,
            Effect::Draw { .. }
                | Effect::DealDamage { .. }
                | Effect::DealDamageFrom { .. }
                | Effect::PutIntoGraveyard(Objects::Those)
                | Effect::Search {
                    found: vellum_card::Found::OntoBattlefieldTappedWithoutShuffle,
                    ..
                }
        ) {
            run.count_as_done();
        }
        Ok(())
    } else {
        run.carry_out_or_nothing(None)
    }
}

/// Whether `of` is a target with neither a current object nor saved copiable values.
/// A target that has moved since it was chosen is still copied,
/// as it last existed: "If the effect requires information from a specific object ... the effect
/// uses the current information of that object if it's in the public zone it was expected to be
/// in; if it's no longer in that zone ... the effect uses the object's last known information"
/// (see CR 608.2h).
fn no_target_to_copy<L: Layout>(run: &mut Run<'_, '_, L>, of: Objects) -> bool {
    let scene = run.scene();
    matches!(of, Objects::Target(_))
        && scene.objects(of).is_empty()
        && !scene.moved(of).any(|known| known.copiable.is_some())
}

/// Whether none of `drawers` may draw a card now, as a player who "can't draw more than one
/// card each turn" and has drawn one may not (`rule_change::draws_allowed`). Then a "you may
/// draw" does nothing whichever way it is answered, so it is not asked.
fn draws_nothing<L: Layout>(run: &mut Run<'_, '_, L>, drawers: Players) -> bool {
    let mut players = run.in_turn_order(drawers);
    let game = run.game();
    players.all(|who| {
        use vellum_kernel::Number as _;
        rule_change::draws_allowed(game.state, game.table, who, L::Count::ONE).is_zero()
    })
}

/// Whether `permanents` are some, and none of them can have a counter of `kind` put on it
/// (`rule_change::permanent_cant_get_counters`).
fn all_barred<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Bitboard<L::Slot>,
    kind: CounterKind,
) -> bool {
    let game = run.game();
    let barred =
        |slot| rule_change::permanent_cant_get_counters(game.state, game.table, slot, kind);
    !permanents.is_empty() && permanents.all(barred)
}

/// Whether none of `getters` can get a counter of `kind` (`rule_change::cant_get_counters`).
fn gets_nothing<L: Layout>(
    run: &mut Run<'_, '_, L>,
    getters: Players,
    kind: CounterKind,
) -> Result<bool, Stop> {
    let mut players = run.in_turn_order(getters);
    let game = run.game();
    if game.table.rules_of(RuleKind::CantGetCounters).is_empty() {
        return Ok(false);
    }
    // An instruction before this one may have changed what the layers read.
    layers::refresh(game.state, game.table, game.sink)?;
    Ok(players.all(|who| rule_change::cant_get_counters(game.state, game.table, who, kind)))
}

/// Whether something stops `searcher` from searching `owner`'s library as this resolves.
fn cant_search<L: Layout>(
    run: &mut Run<'_, '_, L>,
    searcher: Seat,
    owner: Seat,
) -> Result<bool, Stop> {
    let you = run.you();
    Ok(rule_change::cant_search(run.game(), searcher, owner, you)?)
}
