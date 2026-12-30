//! Learn ([CR 701.48]).
//!
//! [CR 701.48]: https://yawgatog.com/resources/magic-rules/#R70148

use vellum_card::{Filter, Players, Prompt, Purpose, Replaced, Rewrite, Subtype};

use crate::actions::discard;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::answer;
use crate::replacement::event::Reason;
use crate::state::{Zone, ZoneKey};
use crate::zones::{self, drawing, outside};

/// What learn may bring in from outside the game: a Lesson card.
const LESSON: Filter = Filter::Subtype(Subtype::Lesson);

/// [`KeywordEffect::Learn`](vellum_card::KeywordEffect::Learn) ([CR 701.48a]): "“Learn” means
/// “You may discard a card. If you do, draw a card. If you didn't discard a card, you may
/// reveal a Lesson card you own from outside the game and put it into your hand.”"
///
/// Each player learns in turn order, with one [`Purpose::Learn`] choice among the actions they
/// can take: the Lesson only while they own a Lesson card outside the game, which in a match
/// is their sideboard (see [CR 400.11b]: "Some effects bring cards into a game from outside the
/// game."), the discard only
/// while they have a card in hand, and doing nothing always. A player who can take neither
/// action is not asked. The Lesson is then chosen as a wish chooses its card, and may still be
/// declined. The outcome is the cards drawn or brought into the hand.
///
/// [CR 701.48a]: https://yawgatog.com/resources/magic-rules/#R70148a
/// [CR 400.11b]: https://yawgatog.com/resources/magic-rules/#R40011b
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let mut gained = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        // A card that returns instead means the player doesn't learn.
        if returned_instead(run.resolving().0, player)? {
            continue;
        }
        let lesson = outside::owns_outside(run, player, LESSON);
        let hand = run
            .state()
            .only_cards(run.state().zone(ZoneKey::Of(player, Zone::Hand)));
        if !lesson && hand.is_empty() {
            continue;
        }
        let options = [
            lesson.then_some(Purpose::LEARN_LESSON),
            (!hand.is_empty()).then_some(Purpose::LEARN_REDRAW),
            Some(Purpose::LEARN_NOTHING),
        ];
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::Learn);
        let chosen = choices::number_among(
            game,
            resolution,
            player,
            options.into_iter().flatten(),
            prompt,
        )?;
        match chosen {
            Purpose::LEARN_LESSON => gained |= outside::wish_for(run, player, LESSON)?.objects,
            Purpose::LEARN_REDRAW => {
                let (game, resolution) = run.resolving();
                // "If you do" makes the discard a cost (see CR 118.12).
                let discarded = discard::as_cost(game, hand, |game| {
                    discard::discard_cards(game, resolution, player, 1)
                })?;
                if !discarded.is_empty() {
                    let before = game.state.zone(ZoneKey::Of(player, Zone::Hand));
                    drawing::draw(game, player, 1.into())?;
                    gained |= game.state.zone(ZoneKey::Of(player, Zone::Hand)) & !before;
                }
            }
            _ => {}
        }
    }
    Ok(Outcome::acted_on(run.state(), gained))
}

/// Offers `player` the cards in their graveyard that may return to the battlefield instead of
/// this learn ([`Replaced::Learn`]; see [CR 614.1a]), and returns the one they choose. Whether
/// one returned. The card must be in the graveyard as the player is told to learn, and one
/// learn is replaced at most once.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
fn returned_instead<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<bool, Full> {
    let (s, t) = (&*game.state, game.table);
    let cards = s
        .only_cards(s.zone(ZoneKey::Of(player, Zone::Graveyard)))
        .filter(|slot| {
            s.abilities(t, slot).any(|(_, a)| {
                a.zones().contains(Zone::Graveyard)
                    && a.replacement().is_some_and(|r| {
                        matches!(r.replaces, Replaced::Learn)
                            && matches!(r.rewrite, Rewrite::ReturnToBattlefield)
                    })
            })
        });
    if cards.is_empty() {
        return Ok(false);
    }
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Done)?;
    Candidates::<L>::extend_options(&mut options, cards, |out, slot| out.push(Opt::Object(slot)))?;
    let d = Decision::options(
        player,
        DecisionKind::ChooseUpTo,
        options,
        Prompt::new(Purpose::Replace),
    );
    let Some(Opt::Object(card)) = d.candidates.option(answer(game.state, game.sink, &d)?) else {
        return Ok(false);
    };
    let card = Bitboard::single(card);
    zones::move_all_by(game, player, card, Zone::Battlefield, Reason::Effect)?;
    Ok(true)
}
