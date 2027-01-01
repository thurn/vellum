//! Choices made once for each of several players, in turn, or again for as long as a cost is
//! paid.
//!
//! Implements: none. The rule on choices made on resolution belongs to the choices module.

use vellum_card::{Filter, ManaCost, Objects, Players, Prompt, Purpose, Regeneration};
use vellum_kernel::Number as _;
use vellum_kernel::event::Event;

use super::piles;
use crate::actions::{destroy, tap};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::State;
use crate::state::{Zone, ZoneKey};

/// "Each player separates all nontoken lands they control into two piles. For each player, one of
/// their piles is chosen by one of their opponents of their choice. Destroy all lands in the
/// chosen piles. Tap all lands in the other piles."
///
/// Every player makes their piles first, in turn order (see CR 101.4 and see CR 700.3a), and either
/// may be empty (see CR 700.3d). Then each in turn order picks an opponent, who chooses a pile;
/// with one opponent nothing is asked. A player with no such permanent is asked nothing. The
/// chosen permanents are destroyed at once and then the others tapped, as the instructions are
/// written, so a chosen one that stays is not tapped. The outcome is that of the destruction.
pub(super) fn separate_chosen_by_opponents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let count = |state: &State<L>, slots| {
        u16::try_from(state.each_token(slots).count()).unwrap_or(u16::MAX)
    };
    let mut separated = [None; Seat::ALL.len()];
    // The first piles so far and whose they are, which each later question shows.
    let mut firsts = Bitboard::EMPTY;
    let mut made = 0;
    for (player, piles) in run
        .in_turn_order(Players::EachPlayer)
        .zip(separated.iter_mut())
    {
        if piles::left(run, player, among, Bitboard::EMPTY).is_empty() {
            continue;
        }
        let first = piles::next_pile(run, player, player, among, firsts, piles::UNLABELLED, made)?;
        *piles = Some((player, first, piles::left(run, player, among, first)));
        firsts |= first;
        made |= 1 << player as u8;
    }
    let mut chosen = Bitboard::EMPTY;
    let mut others = Bitboard::EMPTY;
    for (player, first, second) in separated.into_iter().flatten() {
        let opponents = run.state().opponents_of(player);
        let mut them = run.state().players_in_turn_order(opponents);
        let Some(one) = them.next() else {
            continue;
        };
        let chooser = match them.clone().next() {
            None => one,
            Some(_) => choices::ask_opponent_about_piles(run, player, one, them, (firsts, made))?,
        };
        let prompt = Prompt::pile_of_permanents(player, count(run.state(), first | second))
            .after_piles(made);
        let (game, resolution) = run.resolving();
        let takes_first = resolution.described_by(among, |resolution| {
            choices::choose_pile(game, resolution, chooser, firsts, prompt)
        })?;
        game.sink.note(Event::PileChosen {
            player: chooser,
            first: takes_first,
        });
        let (taken, left) = if takes_first {
            (first, second)
        } else {
            (second, first)
        };
        chosen |= taken;
        others |= left;
    }
    let chosen = run.state().permanents_in(chosen);
    let outcome = destroy::destroy_these(run, chosen, Regeneration::Allowed)?;
    let others = run.state().permanents_in(others);
    tap::tap_named(run, others)?;
    Ok(outcome)
}

/// "For each player, [act on] up to one nonbasic land that player controls": the ability's
/// controller makes every choice (see [CR 608.2d]): "the player announces these while applying
/// the effect." One question for each player who controls such a permanent, in turn order from
/// the active player. The outcome is every permanent chosen, for the next instruction to act on
/// at once. With `must`, "for each player, choose a creature that player controls", none may be
/// left out.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn for_each_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
    prompt: Prompt,
    must: bool,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let permanents = run.state().permanents().slots();
    let candidates = run.scene().passing(permanents, among);
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let theirs = candidates.filter(|slot| run.state().controller(slot) == player);
        if theirs.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(among, |resolution| {
            if must {
                choices::pick(game, resolution, you, theirs, prompt).map(Some)
            } else {
                choices::pick_or_end(game, resolution, you, theirs, prompt)
            }
        })?;
        if let Some(slot) = picked {
            chosen.insert(slot);
        }
    }
    if must {
        // One of a stack of identical tokens was chosen, so each slot counts once.
        let (s, t) = (run.state(), run.scene().t);
        let totals = chosen
            .one_per_stack()
            .fold((0i64, 0i64), |(power, toughness), slot| {
                (
                    power.saturating_add(s.power(t, slot).to_i64()),
                    toughness.saturating_add(s.toughness(t, slot).to_i64()),
                )
            });
        run.keep_group_pt(totals);
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "Separate all permanents target player controls into two piles", and the choice of one, for each
/// of `whose` in turn order. The first of `roles` separates and the second chooses: the player whose
/// permanents they are where it names the same players as `whose`.
///
/// The separator picks the permanents of the first pile, and the rest are the second (see
/// CR 700.3a). Either pile may be empty (see CR 700.3d), and the choice is asked even then. With no
/// permanent nothing is asked. A permanent that is attached to another may be in the other pile.
/// The outcome is every permanent of the piles chosen, for the next instruction to act on at once.
pub(super) fn separate_permanents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    roles: (Players, Players),
    whose: Players,
    among: Filter,
    consequence: Option<vellum_card::prompt::PileConsequence>,
) -> Result<Outcome<L>, Stop> {
    let count = |state: &State<L>, slots| {
        u16::try_from(state.each_token(slots).count()).unwrap_or(u16::MAX)
    };
    let mut chosen = Bitboard::EMPTY;
    let mut firsts = Bitboard::EMPTY;
    let mut made = 0;
    for player in run.in_turn_order(whose) {
        let all = piles::left(run, player, among, Bitboard::EMPTY);
        let role = |run: &Run<'_, '_, L>, who| {
            if who == whose {
                Some(player)
            } else {
                run.chooser(who)
            }
        };
        let (Some(separator), Some(chooser)) = (role(run, roles.0), role(run, roles.1)) else {
            continue;
        };
        if all.is_empty() {
            continue;
        }
        let first = piles::next_pile(
            run,
            separator,
            player,
            among,
            firsts,
            piles::UNLABELLED,
            made,
        )?;
        let second = piles::left(run, player, among, first);
        firsts |= first;
        made |= 1 << player as u8;
        let prompt = Prompt::pile_of_permanents(player, count(run.state(), first | second));
        let prompt = consequence.map_or(prompt, |effect| prompt.with_pile_consequence(effect));
        let prompt = prompt.after_piles(made);
        let (game, resolution) = run.resolving();
        let takes_first = resolution.described_by(among, |resolution| {
            choices::choose_pile(game, resolution, chooser, firsts, prompt)
        })?;
        // Announce the choice even for an empty pile (see CR 700.3d), before
        // the next instruction moves any permanents.
        game.sink.note(Event::PileChosen {
            player: chooser,
            first: takes_first,
        });
        chosen |= if takes_first { first } else { second };
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "For each player, choose a creature or planeswalker card in that player's graveyard." The
/// ability's controller makes every choice as the instruction is reached (see [CR 608.2d]), in
/// turn order from the active player. A player with no such card is passed over. The outcome is
/// every card chosen, for the next instruction to move at once.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn in_each_graveyard<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
    prompt: Prompt,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let graveyard = run.state().zone(ZoneKey::Of(player, Zone::Graveyard));
        let theirs = run
            .scene()
            .passing(run.state().only_cards(graveyard), among);
        if theirs.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(among, |resolution| {
            choices::pick(game, resolution, you, theirs, prompt)
        })?;
        chosen.insert(picked);
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "[Chooser] chooses one of `among`. You may pay `cost`. If you do, repeat this process except
/// that they can't choose a card already chosen" (see [CR 608.2d]). Stops when no unchosen card
/// remains or when the ability's controller declines (or cannot pay) `cost`. The outcome is the
/// last card chosen, or nothing if `among` is empty.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn choose_until_unpaid<L: Layout>(
    run: &mut Run<'_, '_, L>,
    chooser: Players,
    among: Objects,
    cost: ManaCost,
) -> Result<Outcome<L>, Stop> {
    let Some(chooser) = run.chooser(chooser) else {
        return Ok(Outcome::NOTHING);
    };
    let you = run.you();
    let mut excluded = Bitboard::EMPTY;
    let mut last = Bitboard::EMPTY;
    let pick_prompt = Prompt::new(Purpose::Choose).most(1);
    let pay_prompt = Prompt::new(Purpose::MayPay);
    loop {
        let remaining = run.scene().objects(among) & !excluded;
        if remaining.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let picked = choices::pick(game, resolution, chooser, remaining, pick_prompt)?;
        excluded.insert(picked);
        last = Bitboard::single(picked);
        // When every card has been chosen, there is no further question and the last card stays
        // the last chosen one.
        let more = run.scene().objects(among) & !excluded;
        if more.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let paid = crate::casting::payment::may_pay(game, resolution, you, cost, pay_prompt, last)?;
        if !paid {
            break;
        }
    }
    Ok(Outcome::acted_on(run.state(), last))
}
