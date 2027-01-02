//! The questions answered with a number, a mode, a share, a player or a value of a catalog, and not
//! with an object.
//!
//! Implements: none. Part of `super` (see CR 608.2d).

use vellum_card::{ChosenKind, CounterKind};
use vellum_kernel::chosen::{ANOTHER, ChosenValue};

use super::{option, option_list};
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Shape, Stop};
use crate::decision::{Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Number};
use crate::resolution::Resolution;

/// Asks `player` to take one of `numbers`, the options of a [`Shape::Mode`] whose purpose
/// says what each number names (a room among its dungeon's rooms, for [`Purpose::Room`]).
pub(crate) fn number_among<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    numbers: impl IntoIterator<Item = u8>,
    prompt: Prompt,
) -> Result<u8, Stop> {
    debug_assert_eq!(prompt.purpose.shape(), Shape::Mode);
    mode_about(game, resolution, player, numbers, prompt, Bitboard::EMPTY)
}

/// The number an option names `kind` by: its index into [`CounterKind::ALL`]. A `Small` count
/// holds one byte, so a later kind is [`Full`] there and the game goes on in `Large`.
pub(crate) fn kind_number<L: Layout>(kind: CounterKind) -> Result<L::Count, Full> {
    L::Count::try_from_u64(kind as u64).ok_or_else(Full::here)
}

/// [`number_among`] for one of `kinds` of counter, each named by its [`kind_number`].
pub(crate) fn kind_among<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    kinds: impl IntoIterator<Item = CounterKind>,
    prompt: Prompt,
) -> Result<CounterKind, Stop> {
    debug_assert_eq!(prompt.purpose.shape(), Shape::Mode);
    let numbers = kinds.into_iter().map(kind_number::<L>);
    let list = numbers.map(|n| n.map(Opt::Number));
    let list = list.collect::<Result<Vec<_>, _>>()?;
    let kind = DecisionKind::Mode;
    let chosen = option(
        game,
        resolution,
        player,
        kind,
        list,
        prompt,
        Bitboard::EMPTY,
    )?;
    let Opt::Number(number) = chosen else {
        unreachable!("a mode is answered with one of its numbers")
    };
    Ok(CounterKind::ALL[vellum_kernel::UnsignedNumber::to_usize(number)])
}

/// The aim can be the first question a person sees when the mat holds
/// a single card. Keep the mat on this question too.
pub(crate) fn throw_aim<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    mat: Bitboard<L::Slot>,
) -> Result<vellum_card::throw::Aim, Stop> {
    use vellum_card::throw::AIMS;
    let prompt = Prompt::new(Purpose::Throw).part(Part::Aim);
    let count = u8::try_from(AIMS.len()).expect("the aims fit a mode");
    let aim = mode_about(game, resolution, player, 0..count, prompt, mat)?;
    Ok(AIMS[usize::from(aim)])
}

/// [`number_among`] for a question about the objects `about`.
pub(crate) fn mode_about<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    numbers: impl IntoIterator<Item = u8>,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
) -> Result<u8, Stop> {
    let opts = numbers.into_iter().map(|n| Opt::Number(L::Count::from(n)));
    let chosen = option(
        game,
        resolution,
        player,
        DecisionKind::Mode,
        opts,
        prompt,
        about,
    )?;
    let Opt::Number(number) = chosen else {
        unreachable!("a mode is answered with one of its numbers")
    };
    Ok(vellum_kernel::UnsignedNumber::to_u8_saturating(number))
}

/// Asks `player` which of `doors`, each an [`Opt::Unlock`] or an [`Opt::Lock`], an effect is to
/// unlock or lock ([`Purpose::Door`]). The question is about the Rooms, `about`.
pub(crate) fn door<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    doors: Vec<Opt<L>>,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
) -> Result<Opt<L>, Stop> {
    debug_assert_eq!(prompt.purpose.shape(), Shape::Mode);
    let kind = DecisionKind::Mode;
    option(game, resolution, player, kind, doors, prompt, about)
}

/// Asks `player` for one of `numbers`, the values a [`Shape::Number`] prompt offers, as how
/// many counters to pay for [`Purpose::PayAnyCounters`]. It is asked as the decision a
/// Phyrexian cost's number is ([`DecisionKind::Mode`] with [`Opt::Number`] options), or for
/// [`Purpose::X`] as the X of a spell is ([`DecisionKind::X`]), and a list too long for
/// `Small` moves the game to `Large`.
pub(crate) fn number<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    numbers: impl IntoIterator<Item = L::Count>,
    prompt: Prompt,
) -> Result<L::Count, Stop> {
    number_about(game, resolution, player, numbers, prompt, Bitboard::EMPTY)
}

/// [`number`], of a question about the objects `about`, which the interface points out.
pub(crate) fn number_about<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    numbers: impl IntoIterator<Item = L::Count>,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
) -> Result<L::Count, Stop> {
    debug_assert_eq!(prompt.purpose.shape(), Shape::Number);
    let list = option_list::<L>(numbers.into_iter().map(Opt::Number))?;
    let kind = if prompt.purpose == Purpose::X {
        DecisionKind::X
    } else {
        DecisionKind::Mode
    };
    let d = Decision {
        about,
        ..Decision::options(player, kind, list, prompt)
    };
    let c = resolution.answer_with_ability(game, &d)?;
    let Some(Opt::Number(number)) = d.candidates.option(c) else {
        unreachable!("a number is answered with one of its numbers")
    };
    Ok(number)
}

/// Asks `player` for the share, from none to all of `left`, that the first of `recipients` by
/// battlefield position (then slot) gets of what is being divided among them: one question of a
/// [`Shape::Divide`] (see [CR 608.2d]): "If an effect divides or distributes something, such as
/// damage or counters, as a player chooses among any number of untargeted players and/or objects,
/// the player chooses the amount and division".
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(crate) fn share<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    left: u8,
    recipients: Bitboard<L::Slot>,
    prompt: Prompt,
) -> Result<u8, Stop> {
    debug_assert_eq!(prompt.purpose.shape(), Shape::Divide);
    let shares = (0..=left).map(|n| Opt::Number(L::Count::from(n)));
    let kind = DecisionKind::ChooseObject;
    let Opt::Number(share) = option(game, resolution, player, kind, shares, prompt, recipients)?
    else {
        unreachable!("a share is answered with a number")
    };
    Ok(vellum_kernel::UnsignedNumber::to_u8_saturating(share))
}

/// Asks `player` for a value of `kind`: a color, a creature type or a card name, one entry of
/// the catalog [`crate::interpret::catalog`] numbers, about the objects `about`. The whole of a
/// [`Shape::Catalog`].
pub fn catalog<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    kind: ChosenKind,
    about: Bitboard<L::Slot>,
) -> Result<ChosenValue<L>, Stop> {
    let prompt = Prompt::new(kind.purpose());
    catalog_among(game, resolution, player, kind, prompt, about, |_| true)
}

/// Asks `player` for a player of `kind`, a player or an opponent, who is one of `among`, about
/// the objects `about`: one pick among the players offered ([`crate::interpret::catalog::player_decision`]), never
/// a catalog. `None` where no player can be chosen.
pub(crate) fn player<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    (kind, among): (ChosenKind, crate::PlayerSet),
    about: Bitboard<L::Slot>,
) -> Result<Option<ChosenValue<L>>, Stop> {
    use crate::interpret::catalog::{player_decision_among, player_value};
    let Some(d) = player_decision_among(game.state, player, (kind, among), about)? else {
        return Ok(None);
    };
    let c = resolution.answer(game, &d)?;
    Ok(Some(player_value(d.candidates.option(c))))
}

/// Asks `player` for one of the values of `kind` that `keep` takes, by number, as `prompt`
/// says: a [`Shape::Catalog`] narrowed by an answer before it, as a text change's new word
/// is one of the kind of the word it replaces. A catalog longer than one decision holds is
/// asked a page at a time ([`crate::interpret::catalog::page`]), each page a question of its
/// own.
#[inline]
pub fn catalog_among<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    kind: ChosenKind,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
    keep: impl Fn(u16) -> bool,
) -> Result<ChosenValue<L>, Stop> {
    catalog_among_dyn(game, resolution, player, kind, prompt, about, &keep)
}

fn catalog_among_dyn<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    kind: ChosenKind,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
    keep: &dyn Fn(u16) -> bool,
) -> Result<ChosenValue<L>, Stop> {
    use crate::interpret::catalog::{PAGE, page, value};
    debug_assert!(prompt.shape() == Shape::Catalog, "{prompt:?} is no catalog");
    let mut start = 0;
    loop {
        let (d, more) = page(game.table, player, kind, (prompt, about), keep, start)?;
        let c = resolution.answer(game, &d)?;
        let chosen = d.candidates.option(c);
        if more && chosen == Some(Opt::Number(L::Count::from(ANOTHER))) {
            start += PAGE;
            continue;
        }
        return Ok(value(kind, chosen));
    }
}

/// Asks for a mana color among `colors` or lets the player decline in the same catalog.
pub(crate) fn optional_mana_color<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
    colors: vellum_card::Colors,
) -> Result<Option<ChosenValue<L>>, Stop> {
    let kind = ChosenKind::Color;
    let options = ChosenValue::<L>::candidates(game.table, kind)
        .filter(|number| colors.0 & (1 << number) != 0)
        .map(Opt::numbered)
        .chain([Opt::Done]);
    let answer = option(
        game,
        resolution,
        player,
        DecisionKind::ChooseUpTo,
        options,
        prompt,
        about,
    )?;
    Ok((answer != Opt::Done).then(|| crate::interpret::catalog::value(kind, Some(answer))))
}
