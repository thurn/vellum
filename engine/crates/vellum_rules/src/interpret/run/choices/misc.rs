//! Individual resolution choices moved from [`super`] to keep that module compact: token/copy
//! creation, one-of modification, face-up/down returns, counter toggles, and card guesses.
//!
//! Implements: none. The rules on choices made on resolution belong to the parent module.

use vellum_card::{
    Amount, Arrival, CardDef, CounterKind, Duration, Filter, ModeIx, ModePicks, Modification,
    Objects, Players, Prompt, Purpose, Types,
};
use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;
use vellum_kernel::reference::Permanent;

use crate::actions::reveal::reveal;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::Zone;
use crate::zones::{
    counters::{self, Putter},
    tokens,
};

/// "Create your choice of a Blood token, a Clue token, or a Food token." The ability's controller
/// chooses as the instruction is reached (see [CR 608.2d]): "the player announces these while
/// applying the effect." Each option is the token's number in the game table. The token is then
/// created as any other is, so a replacement of what is created applies to it.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn create_one_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    offered: &'static [&'static CardDef],
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let (game, resolution) = run.resolving();
    let t = game.table;
    let numbers = (offered.iter()).map(|&token| {
        t.token_choice_number(token)
            .expect("the table numbers each token its cards offer")
    });
    let prompt = Prompt::new(Purpose::CreateTokenKind);
    let chosen = choices::number_among(game, resolution, you, numbers, prompt)?;
    let (_, token) = (t.token_choice::<L::Card>(chosen)).expect("a number that was offered");
    tokens::create_instruction(run, Players::You, token, Amount::Fixed(1), Arrival::NONE)
}

/// "Target permanent becomes your choice of a blue Frog creature or a blue Octopus creature."
/// The ability's controller chooses as the instruction is reached (see [CR 608.2d]), and each
/// option is its place among those written. The chosen modifications then begin as any
/// resolving continuous effect does. With nothing left to modify, nothing is asked.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn modify_one_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    duration: Duration,
    options: &'static [&'static [Modification]],
) -> Result<Outcome<L>, Stop> {
    if run.permanents(objects).is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let (game, resolution) = run.resolving();
    let places = (0..).take(options.len());
    let place = choices::number_among(game, resolution, you, places, Prompt::new(Purpose::OneOf))?;
    let chosen = options[usize::from(place)];
    continuous::instruction(run, objects, chosen, duration)
}

/// "Return this card from your graveyard to the battlefield face up or face down." The ability's
/// controller chooses as the instruction is reached (see [CR 608.2d]), face up as option 0 and
/// face down as option 1, and the cards return that way. A card that has left the zone it was in
/// is another object (see CR 400.7), so with none left nothing is asked.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn return_either_face<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
) -> Result<Outcome<L>, Stop> {
    if run.elsewhere_than(cards, Zone::Battlefield).is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let (game, resolution) = run.resolving();
    let place = choices::number_among(game, resolution, you, 0..2, Prompt::new(Purpose::OneOf))?;
    if place == 0 {
        Ok(crate::zones::return_instruction(run, cards)?)
    } else {
        crate::actions::return_face_down::instruction(run, cards)
    }
}

/// "Put a lore counter on target Saga you control or remove one from it." The ability's
/// controller chooses as the instruction is reached (see [CR 608.2d]): "the player announces
/// these while applying the effect." The same text says they "can't choose an option that's
/// illegal or impossible", so a permanent with no such counter just gets one, unasked. A yes
/// puts it and a no removes one. A permanent that has left the battlefield gets neither. The
/// outcome is the permanent.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn put_or_remove<L: Layout>(
    run: &mut Run<'_, '_, L>,
    on: Objects,
    kind: CounterKind,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let mut named = run.permanents(on);
    let Some(permanent) = run.state().next_permanent(&mut named) else {
        return Ok(Outcome::NOTHING);
    };
    let about = Bitboard::single(permanent.slot());
    put_or_remove_one(run, you, permanent, kind)?;
    Ok(Outcome::acted_on(run.state(), about))
}

/// "For each kind of counter on target permanent, put another counter of that kind on it or
/// remove one from it." The kinds are those it has as this applies, each asked about apart
/// (see [CR 608.2d]; see [CR 122.1]).
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn adjust_each_kind<L: Layout>(
    run: &mut Run<'_, '_, L>,
    on: Objects,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let mut named = run.permanents(on);
    let Some(permanent) = run.state().next_permanent(&mut named) else {
        return Ok(Outcome::NOTHING);
    };
    let kinds: Vec<CounterKind> = (CounterKind::ALL.iter().copied())
        .filter(|&kind| !run.state().counters_of(permanent.slot(), kind).is_zero())
        .collect();
    if kinds.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    for kind in kinds {
        put_or_remove_one(run, you, permanent, kind)?;
    }
    Ok(Outcome::acted_on(
        run.state(),
        Bitboard::single(permanent.slot()),
    ))
}

/// Asks `you` whether to put a counter of `kind` on `permanent` or remove one, and does it.
fn put_or_remove_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    you: Seat,
    permanent: Permanent<L>,
    kind: CounterKind,
) -> Result<(), Stop> {
    let about = Bitboard::single(permanent.slot());
    let has = !run.state().counters_of(permanent.slot(), kind).is_zero();
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::PutOrRemoveCounter).most(kind as u16);
    if !has || choices::yes_no(game, resolution, you, prompt, about)? {
        counters::add(game, permanent, kind, L::Count::ONE, Putter::effect(you))?;
    } else {
        counters::remove(game, permanent, kind, L::Count::ONE, Some(you))?;
    }
    Ok(())
}

/// "Choose land or nonland. An opponent guesses whether the top card of your library is the
/// chosen kind. Reveal that card." The controller chooses the kind, then which opponent guesses
/// where there are several (see [CR 608.2d]): "the player announces these while applying the
/// effect." The opponent answers without seeing the card, which is then revealed whatever the
/// answer (see CR 701.20a). The guess is right when "yes" meets a card of the kind or "no" one
/// that is not; an empty library has no card, so no guess about it is right. The outcome did
/// something when the guess was right.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn land_guess<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    // About no object: a card in the question would cover the battlefield with its tray.
    let about = Bitboard::EMPTY;
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::ChooseLandOrNonland);
    let land = choices::yes_no(game, resolution, you, prompt, about)?;
    let Some(opponent) = choices::choose_opponent(run, you, Players::EachOpponent)? else {
        return Ok(Outcome::NOTHING);
    };
    crate::interpret::note_guess_or_pile(run)?;
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::GuessTopCardKind).most(u16::from(land));
    let yes = choices::yes_no(game, resolution, opponent, prompt, about)?;
    let Some(card) = run.state().library(you).last().copied() else {
        return Ok(Outcome::NOTHING);
    };
    reveal(run.game(), you, card);
    let lands = (run.scene()).passing(Bitboard::single(card), Filter::Types(Types::LAND));
    let of_kind = lands.is_empty() != land;
    if yes == of_kind {
        Ok(Outcome::of(Bitboard::EMPTY, 1)?)
    } else {
        Ok(Outcome::NOTHING)
    }
}

/// "[Player] guesses whether the card's mana value is greater than `over`": `player` guesses
/// whether the card privately chosen by the preceding instruction has mana value greater than
/// `over` (see CR 608.2d, see CR 202.3d, see CR 202.3e, see CR 709.4b). The card stays
/// unrevealed. When the guess is wrong, the outcome carries that hidden card so a following
/// `Condition::Did` branch can offer to cast it without revealing a right guess or a declined
/// cast.
pub(super) fn guess_mv<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    over: u8,
) -> Result<Outcome<L>, Stop> {
    let Some(card) = run.scene().objects(Objects::Those).sole() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(guesser) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    crate::interpret::note_guess_or_pile(run)?;
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::GuessManaValue).count(u16::from(over));
    // Option 0 is "Greater than `over`" and option 1 is "`over` or less".
    let guess = choices::number_among(game, resolution, guesser, [0, 1], prompt)?;
    let guessed_over = guess == 0;
    let actually_over = game.state.mana_value(game.table, card) > u64::from(over);
    if guessed_over == actually_over {
        Ok(Outcome::NOTHING)
    } else {
        Ok(Outcome {
            hidden: true,
            ..Outcome::acted_on(game.state, Bitboard::single(card))
        })
    }
}

/// "Choose a card name that hasn't been chosen from among [names]. Create a copy of the card with
/// the chosen name. You may cast the copy." The controller chooses as the instruction is reached
/// (see [CR 608.2d]): "the player announces these while applying the effect." The source remembers
/// each name chosen, by its place in `names`, as it remembers a mode
/// ([`vellum_kernel::State::modes_chosen_before`]), whether or not the copy is cast. With none left
/// there is nothing to do (see CR 609.3).
///
/// The copy is outside the game (see [CR 707.13]): the player "creates the copy outside of the
/// game." It is cast from there while the ability is still resolving (see CR 608.2g), and one that is
/// not cast ceases to exist (see [CR 704.5e]): "If a copy of a card is in any zone other than the
/// stack or the battlefield, it ceases to exist." The outcome is the spell cast, if any.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
/// [CR 704.5e]: https://yawgatog.com/resources/magic-rules/#R7045e
/// [CR 707.13]: https://yawgatog.com/resources/magic-rules/#R70713
pub(super) fn copy_unchosen_card<L: Layout>(
    run: &mut Run<'_, '_, L>,
    names: &'static [&'static str],
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let of = run.scene().subject.of;
    let before = run.state().modes_chosen_before(&of, false);
    let (game, resolution) = run.resolving();
    let t = game.table;
    // The place of each name left in the list, and its card's number in the game table.
    let left: Vec<(u8, u8)> = (0..)
        .zip(names)
        .filter(|&(place, _)| before & (1 << place) == 0)
        .filter_map(|(place, name)| Some((place, t.copied_card_number(name)?)))
        .collect();
    if left.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let numbers = left.iter().map(|&(_, number)| number);
    let prompt = Prompt::new(Purpose::CardToCopy);
    let chosen = choices::number_among(game, resolution, you, numbers, prompt)?;
    let &(place, _) =
        (left.iter().find(|&&(_, number)| number == chosen)).expect("a number that was offered");
    let (card, _) = (t.token_choice::<L::Card>(chosen)).expect("a number that was offered");
    let picked = ModePicks::default().with(ModeIx::new(place));
    game.state.remember_modes_chosen(&of, picked, false)?;
    let value = ChosenValue::Name(Some(card));
    game.sink.note(Event::ValueChosen { player: you, value });
    let copy = game.state.make_named_card_copy(t, card, you)?;
    let offered = Bitboard::single(copy);
    if crate::casting::start::offer(game, resolution, offered, you, false)?.is_none() {
        game.state.cease_to_exist(copy)?;
        return Ok(Outcome::of(Bitboard::EMPTY, 1)?);
    }
    Ok(Outcome::acted_on(run.state(), offered))
}
