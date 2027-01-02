//! [`JointChoice`]: every player concerned chooses, in turn order, and only then is anything
//! done with the choices (see CR 101.4 and see CR 608.2d). A question that can't be answered more
//! than one way is not asked.
//!
//! Implements: none. APNAP choice order, drawing and life belong to their owning modules.

use super::{
    balance, counters_on_chosen, distinct_players, keep_color, multi_player, no_stronger,
    tap_for_each,
};
use vellum_card::{
    AbilityIx, Amount, Effect, JointChoice, Objects, Players, Prompt, Purpose, Span, Tally,
};
use vellum_kernel::format::SimultaneousDraws;

use crate::PlayerSet;
use crate::actions::choose_cards::from_shared_graveyard;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::event::ReplacementKind;
use crate::stack::delayed_triggers;
use crate::zones::{drawing, tokens};

#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    choice: JointChoice,
) -> Result<Outcome<L>, Stop> {
    let outer = run.registers.that_player;
    let outcome = match choice {
        JointChoice::OfferEach {
            players,
            action,
            per_acceptance,
        } => offer_each(run, players, action, per_acceptance),
        JointChoice::CollectEach {
            first,
            among,
            prompt,
            controllers_may,
        } => collect_each(run, first, *among, prompt, controllers_may),
        JointChoice::DrawThenGain {
            players,
            max,
            drawn,
            short,
        } => draw_then_gain(run, players, max, (drawn, short)),
        JointChoice::DrawThenOffer { players, then } => draw_then_offer(run, players, then),
        JointChoice::ShuffleSearchers => shuffle_searchers(run),
        JointChoice::KeepColorByController => keep_color::instruction(run),
        JointChoice::DistinctPlayers(effects) => distinct_players::instruction(run, effects),
        JointChoice::NoStrongerThanYours(among) => no_stronger::instruction(run, among),
        JointChoice::OwnThenOwn { first, then, among } => {
            multi_player::each_chooses_own(run, &[first, then], among)
        }
        JointChoice::CountersOnChosen {
            players,
            among,
            prompt,
            own,
            kind,
            count,
        } => counters_on_chosen::instruction(run, players, (among, prompt, own), (kind, count)),
        JointChoice::BalanceDiscardingFirst => balance::balance_to_fewest(run, true),
        JointChoice::TapOneForEach {
            players,
            among,
            then,
        } => tap_for_each::instruction(run, players, among, then),
    };
    run.registers.that_player = outer;
    outcome
}

/// "Each opponent may [action]. For each opponent who does, [reward]." Everyone answers,
/// starting with the next player after the controller, before anyone acts. A player who can't
/// search is not offered a search (see CR 101.2: "the “can’t” effect takes precedence"), and
/// every search that is accepted counts, whatever it finds. Any other acceptance counts only
/// if the action did something: a player whose card can't enter the battlefield did not
/// return it. A player who has no objects to put counters on still accepted, because "each
/// creature they control" asks for none of them ([`counters_on_none`]).
///
/// Tokens that an offered action ends in creating are created for everyone who accepted in one
/// event, as are the ones the controller then creates for each of them (see CR 608.2f).
fn offer_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    action: &'static Effect,
    per_acceptance: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let offered = run.scene().players(players);
    let first = run.state().next_player(run.you());
    let mut accepted = PlayerSet::NOBODY;
    for player in run.state().players_in_turn_order_from(first, offered) {
        if matches!(action, Effect::Search { .. }) && !may_search(run, player)? {
            continue;
        }
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::May);
        if choices::yes_no(game, resolution, player, prompt, Bitboard::EMPTY)? {
            accepted.insert(player);
        }
    }
    let searches = matches!(action, Effect::Search { .. });
    let (own, tokens) = ending_in_tokens(action, Players::ThatPlayer);
    let mut done = PlayerSet::NOBODY;
    let before = run.registers.outcome;
    let outer = run.registers.that_player;
    for player in run.state().players_in_turn_order_from(first, accepted) {
        run.registers.that_player = Some(player);
        run.registers.outcome = before;
        let none = counters_on_none(run, own);
        for step in own {
            run.carry_out(step)?;
        }
        if searches || none || (!own.is_empty() && run.registers.outcome.did) {
            done.insert(player);
        }
    }
    run.registers.that_player = outer;
    // Read by what is done for all who accepted, and by [`JointChoice::ShuffleSearchers`].
    run.registers.unpaid = accepted;
    if let Some(tokens) = tokens
        && !accepted.is_empty()
    {
        run.registers.outcome = before;
        create_at_once(run, tokens, Players::Unpaid, 1)?;
        if run.registers.outcome.did {
            done = accepted;
        }
    }
    let (each, tokens) = ending_in_tokens(per_acceptance, Players::You);
    for _ in 0..done.count() {
        run.registers.outcome = before;
        for step in each {
            run.carry_out(step)?;
        }
    }
    if let Some(tokens) = tokens
        && !done.is_empty()
    {
        run.registers.outcome = before;
        create_at_once(run, tokens, Players::You, done.count())?;
    }
    let mut outcome = Outcome::NOTHING;
    outcome.number = L::Count::from(u8::try_from(done.count()).expect("few players"));
    outcome.did = !done.is_empty();
    Ok(outcome)
}

/// Whether `steps` is only "put counters on each [object]" and there is no such object. A player
/// who agrees to that has done it (see CR 118.12): the clause "checks whether the player chose to
/// pay an optional cost or started to pay a mandatory cost, regardless of what events actually
/// occurred."
fn counters_on_none<L: Layout>(run: &mut Run<'_, '_, L>, steps: &[Effect]) -> bool {
    let [Effect::AddCounters { objects, .. }] = *steps else {
        return false;
    };
    matches!(objects, Objects::All { .. } | Objects::InZoneOf { .. })
        && run.scene().objects(objects).is_empty()
}

/// The instructions of `effect`, split before a last one that has `by` create a fixed number of
/// tokens, which can be carried out once for several players or times ([`create_at_once`]).
fn ending_in_tokens(
    effect: &'static Effect,
    by: Players,
) -> (&'static [Effect], Option<&'static Effect>) {
    let steps = if let Effect::Sequence(steps) = *effect {
        steps
    } else {
        std::slice::from_ref(effect)
    };
    match steps.split_last() {
        Some((last, rest)) if matches!(*last, Effect::CreateTokens { player, count: Amount::Fixed(_), .. } | Effect::CreateCopies { player, count: Amount::Fixed(_), .. } if player == by) => {
            (rest, Some(last))
        }
        _ => (steps, None),
    }
}

/// Carries out the token creation `effect` ([`ending_in_tokens`]) with `players` creating
/// `times` as many tokens, all in one event.
fn create_at_once<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    players: Players,
    times: u32,
) -> Result<(), Stop> {
    let scaled = |count: Amount| {
        if let Amount::Fixed(each) = count {
            Amount::Fixed(each.saturating_mul(times.try_into().expect("few players")))
        } else {
            count
        }
    };
    run.carry_out_made(effect, |run| {
        if let Effect::CreateTokens {
            token,
            count,
            arrival,
            ..
        } = *effect
        {
            tokens::create_instruction(run, players, token, scaled(count), arrival)
        } else if let Effect::CreateCopies {
            of,
            count,
            except,
            arrival,
            ..
        } = *effect
        {
            let count = scaled(count);
            tokens::create_copies_instruction(run, players, of, count, except, *arrival)
        } else {
            unreachable!("only token creations are split off")
        }
    })
}

fn may_search<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat) -> Result<bool, Stop> {
    let you = run.you();
    Ok(!rule_change::cant_search(run.game(), player, player, you)?)
}

/// "Each player who searched a library this way shuffles": the controller, who searched first,
/// and then those who accepted, who are the players the offer recorded.
fn shuffle_searchers<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let mut searchers = run.registers.unpaid;
    let you = run.you();
    if may_search(run, you)? {
        searchers.insert(you);
    }
    for player in run.state().players_in_turn_order_from(run.you(), searchers) {
        crate::actions::shuffle::shuffle(run.game(), player)?;
    }
    Ok(Outcome::NOTHING)
}

/// "Each player chooses a [object]": the picks of every player, for one simultaneous action.
fn collect_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    first: Players,
    among: Objects,
    prompt: Prompt,
    controllers_may: bool,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let start = if first == Players::EachPlayer {
        run.state().turn().active()
    } else if first == Players::You {
        run.you()
    } else {
        run.state().next_player(run.you())
    };
    let everyone = run.state().players();
    let prompt = prompt.most(1);
    // Players who share a graveyard pick from the same cards in turn, and a card picked to
    // move can't be picked again (see CR 608.2e). Whoever picked it claims it.
    let shared = !controllers_may && from_shared_graveyard(run, among);
    let mut chosen = Bitboard::EMPTY;
    for player in run.state().players_in_turn_order_from(start, everyone) {
        run.registers.that_player = Some(player);
        if controllers_may {
            // "Its controller may": a yes or no about each, a token of a stack as one.
            let theirs = run.scene().objects(among);
            for &slot in run.in_game_order(theirs)?.iter() {
                if run.state().controller(slot) != player {
                    continue;
                }
                let mut about = Bitboard::EMPTY;
                about.insert(slot);
                let (game, resolution) = run.resolving();
                let may = Prompt::new(Purpose::May);
                if choices::yes_no(game, resolution, player, may, about)? {
                    chosen.insert(slot);
                }
            }
            continue;
        }
        let mut candidates = run.scene().objects(among);
        if shared {
            candidates &= !chosen;
        }
        if candidates.is_empty() {
            continue;
        }
        // One picked already and one like it that was not are different picks: the second
        // player to choose may destroy either.
        let state = &*run.game().state;
        let candidates = crate::engine::collapse(state, candidates & chosen)
            | crate::engine::collapse(state, candidates & !chosen);
        let (game, resolution) = run.resolving();
        let about = Bitboard::EMPTY;
        let picked = choices::pick_prepared(game, resolution, player, candidates, prompt, about)?;
        chosen.insert(picked);
        if shared {
            let mut theirs = Bitboard::EMPTY;
            theirs.insert(picked);
            run.shared_picks().push((player, theirs));
        }
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "Each player may draw up to `max` cards", then the life each gains for what they drew. A
/// draw a replacement turned into other draws drew those cards, so what each player drew is
/// read from their count of cards drawn this turn.
fn draw_then_gain<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    max: u8,
    (per_drawn, per_short): (u8, u8),
) -> Result<Outcome<L>, Stop> {
    let said = offer_draws(run, players, max)?;
    // See CR 104.1: "A game ends immediately when a player wins".
    if run.state().outcome().is_some() {
        return Ok(Outcome::NOTHING);
    }
    for (player, _, before) in said {
        let drawn = drawn_this_turn(run, player)?.saturating_sub(before);
        let drawn = u8::try_from(drawn).unwrap_or(u8::MAX).min(max);
        let life = drawn
            .saturating_mul(per_drawn)
            .saturating_add((max - drawn).saturating_mul(per_short));
        if life > 0 {
            run.registers.that_player = Some(player);
            let gained =
                crate::game::life::gain_instruction(run, Players::ThatPlayer, Amount::Fixed(life))?;
            run.set_outcome(gained);
        }
    }
    Ok(Outcome::NOTHING)
}

/// "Draw a card, then each other player may draw a card. Whenever a card is drawn this way,
/// ...": the controller has drawn before anyone answers, and the answers come before the draws
/// they lead to (see CR 101.4). The reflexive ability at `then` triggers once for each card drawn,
/// whoever drew it, read from the counts of cards drawn this turn (see [CR 603.12a]): "the reflexive
/// triggered ability will trigger once for each of those times." The outcome is how many.
///
/// [CR 603.12a]: https://yawgatog.com/resources/magic-rules/#R60312a
fn draw_then_offer<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    then: AbilityIx,
) -> Result<Outcome<L>, Stop> {
    let before = drawn_by_everyone(run)?;
    let you = run.you();
    drawing::draw(run.game(), you, L::Count::from(1))?;
    if run.state().outcome().is_some() {
        return Ok(Outcome::NOTHING);
    }
    offer_draws(run, players, 1)?;
    if run.state().outcome().is_some() {
        return Ok(Outcome::NOTHING);
    }
    let drawn = drawn_by_everyone(run)?.saturating_sub(before);
    for _ in 0..drawn {
        delayed_triggers::reflexive(run, None, then, None, None)?;
    }
    Ok(Outcome::of(Bitboard::EMPTY, drawn)?)
}

/// The cards that all players together have drawn this turn.
fn drawn_by_everyone<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<u32, Stop> {
    let mut drawn = 0u32;
    for player in run.in_turn_order(Players::EachPlayer) {
        drawn = drawn.saturating_add(drawn_this_turn(run, player)?);
    }
    Ok(drawn)
}

/// Asks each of `players` in turn order how many cards up to `max` they draw, and then has them
/// draw. Returns the number each said, with how many cards they had drawn this turn before it.
/// The game may be over once it returns.
fn offer_draws<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    max: u8,
) -> Result<Vec<(Seat, u8, u32)>, Stop> {
    let mut said = Vec::new();
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        // A player who can't draw can't choose to (see CR 121.3), so there is nothing to ask.
        let allowed =
            rule_change::draws_allowed(game.state, game.table, player, L::Count::from(max));
        let max = vellum_kernel::UnsignedNumber::to_u8_saturating(allowed);
        let number = if max == 0 {
            0
        } else if max == 1 {
            let prompt = Prompt::new(Purpose::May);
            u8::from(choices::yes_no(
                game,
                resolution,
                player,
                prompt,
                Bitboard::EMPTY,
            )?)
        } else {
            let numbers = (0..=max).rev().map(L::Count::from);
            let prompt = Prompt::new(Purpose::ChooseNumber);
            let number = choices::number(game, resolution, player, numbers, prompt)?;
            vellum_kernel::UnsignedNumber::to_u8_saturating(number)
        };
        said.push((player, number, drawn_this_turn(run, player)?));
    }
    // Players who share a library are dealt one card at a time in turn (see CR 121.2c).
    let dealt = run.game().table.format().simultaneous_draws() != SimultaneousDraws::Together;
    // An effect that replaces a whole instruction reads the number each player said (see CR
    // 121.2a), not the one card of a round.
    let replaced = (run.game().table.replaces_any()).replaces(ReplacementKind::DrawCount);
    if replaced {
        let drawers: Vec<_> = (said.iter())
            .map(|&(player, number, _)| (player, L::Count::from(number)))
            .collect();
        drawing::replaced_count::draw_each(run.game(), &drawers, None, None)?;
        if run.state().outcome().is_some() {
            return Ok(said);
        }
    }
    let rounds = match (replaced, dealt) {
        (true, _) => 0,
        (false, true) => max,
        (false, false) => 1,
    };
    for round in 0..rounds {
        for &(player, number, _) in &said {
            let cards = if dealt {
                u8::from(round < number)
            } else {
                number
            };
            drawing::draw(run.game(), player, L::Count::from(cards))?;
            // See CR 104.1: "A game ends immediately when a player wins".
            if run.state().outcome().is_some() {
                return Ok(said);
            }
        }
    }
    Ok(said)
}

fn drawn_this_turn<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat) -> Result<u32, Stop> {
    let drawn = Amount::Tally(Players::ThatPlayer, Tally::CardsDrawn, Span::ThisTurn);
    Ok(run.count_for(player, drawn)?)
}
