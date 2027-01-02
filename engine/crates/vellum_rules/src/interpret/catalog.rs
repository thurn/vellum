//! Asking a player for a value of a catalog: a color, a creature type, a card name, a basic
//! land type or a card type ([`ChosenValue`]), in the catalog prompt shape
//! ([`vellum_card::prompt::Shape::Catalog`]). A player is no catalog: it is asked as one pick
//! among players ([`player_decision`]).
//!
//! The question offers one [`Opt::Number`] per value, numbered as [`ChosenValue::candidates`]
//! numbers them, so a recorded answer names the same value in every run that asks it. A
//! permanent asks it as it enters ([`crate::replacement`]); a resolving spell or ability asks it
//! through [`crate::interpret::choices::catalog`].
//!
//! A decision has at most [`OPTIONS`] options, and a game of two large decks has more card
//! names than that. A long catalog is asked in pages ([`page`]), by a resolution and by a
//! permanent as it enters ([`entering_page`]) alike: the first
//! [`PAGE`] values, then "another card" ([`ANOTHER`]), which opens the next page, until the last
//! page, whose "another card" is the value that stands for names no card of the game has. A
//! catalog that fits one decision is one page, asked as it always was.
//!
//! Implements: none. Builds and decodes catalog decisions.

use vellum_card::prompt::Purpose;
use vellum_card::{ChosenKind, Colors, Filter, Types, Words};
use vellum_kernel::chosen::{ANOTHER, BASIC_LAND_TYPES, CARD_TYPES, ChosenValue};

use crate::bitboard::Bitboard;
use crate::card::Prompt;
use crate::decision::{CatalogPage, Decision, DecisionKind, LaterNames as _, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::State;
use crate::table::GameTable;

/// The page from the `start`th value on of the question that asks `player` for the value of
/// `kind` the permanent in `slot` chooses as it enters ([`vellum_card::Rewrite::Choose`]), and
/// whether a later page follows it ([`page`]). With `among`, only the colors that filter
/// leaves are offered, as "choose a color other than red" says, or the card types it
/// accepts, as "choose a card type other than creature" says, or the names of cards
/// it accepts, as "choose a nonland card name" says
/// ([`crate::interpret::named::card_kind_passes`]), with the purpose a resolution's choice of
/// such a name has. Of creature types, only those it lists are offered, as "choose Elf or Goblin"
/// says ([`is_listed_type`]), and so of basic land types ([`is_listed_land_type`]). `words` are
/// the text changes on the object that enters ([`State::words_of`] of `slot`), so a text change
/// on a spell changes what it offers as it enters (see [CR 400.7a], see [CR 612.1]).
///
/// [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
pub(crate) fn entering_page<L: Layout>(
    t: &GameTable,
    player: Seat,
    (kind, among): (ChosenKind, Option<&'static Filter>),
    slot: L::Slot,
    start: usize,
    words: &Words,
) -> Result<(Decision<L>, bool), Full> {
    let about = Bitboard::single(slot);
    match among {
        None => page(
            t,
            player,
            kind,
            (Prompt::new(kind.purpose()), about),
            &|_| true,
            start,
        ),
        Some(&filter) if kind == ChosenKind::CardType => {
            let prompt = Prompt::new(kind.purpose());
            let keep = |n| card_type_passes(filter, CARD_TYPES[usize::from(n)].0);
            page(t, player, kind, (prompt, about), &keep, start)
        }
        Some(&filter) if kind == ChosenKind::Color => {
            let prompt = Prompt::new(kind.purpose());
            let keep = |n| color_passes(filter, Colors::EACH[usize::from(n)], words);
            page(t, player, kind, (prompt, about), &keep, start)
        }
        Some(filter) if kind == ChosenKind::CreatureType => {
            let prompt = Prompt::new(kind.purpose());
            let keep = of_bytes(|n| is_listed_type(t, filter, n, words));
            page(t, player, kind, (prompt, about), &keep, start)
        }
        Some(filter) if kind == ChosenKind::BasicLandType => {
            let prompt = Prompt::new(kind.purpose());
            let keep = of_bytes(|n| is_listed_land_type(filter, n, words));
            page(t, player, kind, (prompt, about), &keep, start)
        }
        Some(&filter) => {
            let prompt = Prompt::new(Purpose::CardNameOfKind);
            let keep = |n| crate::interpret::named::card_kind_passes(t, filter, n, player);
            page(t, player, kind, (prompt, about), &keep, start)
        }
    }
}

/// Whether a choice of a color among some offers `color`: "choose a color other than red" offers
/// the four others, and "choose black or red" those two, read through the object's text changes
/// (`read`, see [CR 612.1]). The card table accepts only these filters for a color
/// (`vellum_kernel`'s `replacement::check`).
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
fn color_passes(filter: Filter, color: Colors, read: &Words) -> bool {
    if let Filter::Not(&Filter::ColorWords(words)) = filter {
        !words.read(read).intersects(color)
    } else if let Filter::ColorWords(words) = filter {
        words.read(read).intersects(color)
    } else {
        unreachable!("a choice of a color among printed ones or the others")
    }
}

/// Whether the basic land type numbered `n` is one that `types` lists: "choose Island or Swamp",
/// read through the object's text changes (`read`, see [CR 612.1]).
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
fn is_listed_land_type(types: &Filter, n: u8, read: &Words) -> bool {
    let Filter::AnyOf(words) = types else {
        unreachable!("a choice of a basic land type among a list of them")
    };
    let name = BASIC_LAND_TYPES[usize::from(n)];
    words
        .iter()
        .any(|word| matches!(word, Filter::SubtypeWord(word) if word.read(read).name() == name))
}

/// Whether the creature type numbered `n` is one that `types` lists: "choose Elemental, Elf, or
/// Goblin", read through the object's text changes (`read`, see [CR 612.1]). [`ANOTHER`] stands
/// for types the list does not name, so it is never offered.
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
fn is_listed_type(t: &GameTable, types: &Filter, n: u8, read: &Words) -> bool {
    let Filter::AnyOf(words) = types else {
        unreachable!("a choice of a creature type among a list of them")
    };
    n != ANOTHER
        && words.iter().any(|word| {
            matches!(word, Filter::SubtypeWord(word)
                if t.subtypes().subtype(n) == Some(word.read(read)))
        })
}

/// Whether a choice of a card type among those `filter` accepts offers `card_type`, as "choose a
/// card type other than creature" offers every other one. The card table accepts only a filter
/// of card types here (`vellum_kernel`'s `replacement::check` for a permanent's choice, and the
/// definition check for a resolution's).
pub(crate) fn card_type_passes(filter: Filter, card_type: Types) -> bool {
    if let Filter::Not(&Filter::Types(types)) = filter {
        !types.intersects(card_type)
    } else if let Filter::Types(types) = filter {
        types.intersects(card_type)
    } else {
        unreachable!("a choice of a card type among card types")
    }
}

/// `keep`, a test of the values of a catalog that has no card names, for a question to ask of any
/// candidate number: a byte holds every number but a card name's
/// ([`vellum_kernel::chosen::ChosenValue::number`]).
pub(crate) fn of_bytes(keep: impl Fn(u8) -> bool) -> impl Fn(u16) -> bool {
    move |n| u8::try_from(n).is_ok_and(&keep)
}

/// Hands `take` the number of each value of `kind` in the game of `t` that `keep` accepts
/// ([`vellum_kernel::chosen::numbers`]), in the order a question lists them. [`ANOTHER`] is the
/// last of a catalog that has it. The iterator that lists a catalog is compiled here alone, once
/// for both layouts.
#[inline(never)]
fn each_kept(
    t: &GameTable,
    kind: ChosenKind,
    keep: &dyn Fn(u16) -> bool,
    take: &mut dyn FnMut(u16) -> Result<(), Full>,
) -> Result<(), Full> {
    vellum_kernel::chosen::numbers(t, kind)
        .filter(|&n| keep(n))
        .try_for_each(take)
}

/// The question that asks `player` for one of the values of `kind` that `keep` takes, by
/// number, with `prompt`, about the objects `about`.
#[inline]
pub(crate) fn decision_among<L: Layout>(
    t: &GameTable,
    player: Seat,
    kind: ChosenKind,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
    keep: impl Fn(u16) -> bool,
) -> Result<Decision<L>, Full> {
    decision_among_dyn(t, player, kind, prompt, about, &keep)
}

#[cold]
#[inline(never)]
fn decision_among_dyn<L: Layout>(
    t: &GameTable,
    player: Seat,
    kind: ChosenKind,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
    keep: &dyn Fn(u16) -> bool,
) -> Result<Decision<L>, Full> {
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    each_kept(t, kind, keep, &mut |n| options.push(Opt::numbered(n)))?;
    let decision_kind = if matches!(kind, ChosenKind::Number { .. }) {
        DecisionKind::Mode
    } else {
        DecisionKind::ChooseObject
    };
    Ok(Decision::options(player, decision_kind, options, prompt).about(about))
}

/// The values a page of a long catalog offers before its "another card" ([`page`]).
pub(crate) const PAGE: usize = OPTIONS - 1;

/// The page of the question that asks `player` for one of the values of `kind` that `keep`
/// takes, with `prompt`, about the objects `about`, that offers the values from the `start`th
/// on, and whether a later page follows it. Each page but the last offers [`PAGE`] values and
/// then [`ANOTHER`], which opens the next; the last offers the rest, with [`ANOTHER`] last where
/// the kind has it. A catalog without [`ANOTHER`] (a color, a word) is never long enough to
/// need a second page, and one that would be is [`Full`].
///
/// Out of line: a long catalog is a card name in a game of large decks.
#[inline(never)]
pub(crate) fn page<L: Layout>(
    t: &GameTable,
    player: Seat,
    kind: ChosenKind,
    (prompt, about): (Prompt, Bitboard<L::Slot>),
    keep: &dyn Fn(u16) -> bool,
    start: usize,
) -> Result<(Decision<L>, bool), Full> {
    // The page's own values, and one more where there is one.
    let mut left = [0; OPTIONS];
    let mut later = L::LaterNames::default();
    let (mut count, mut another) = (0, false);
    each_kept(t, kind, keep, &mut |n| {
        if n == u16::from(ANOTHER) {
            another = true;
            return Ok(());
        }
        let place = count;
        count += 1;
        if place < start {
            return Ok(());
        }
        if let Some(room) = left.get_mut(place - start) {
            *room = n;
        }
        if kind == ChosenKind::CardName && place - start >= PAGE {
            later.insert(n);
        }
        Ok(())
    })?;
    let remaining = count.saturating_sub(start);
    let more = another && remaining + 1 > OPTIONS;
    if more && kind == ChosenKind::CardName {
        let offered = left.first_chunk().expect("a full catalog page");
        let page = CatalogPage::new(*offered, later);
        return Ok((
            Decision::catalog_page(player, prompt, page).about(about),
            true,
        ));
    }
    if !another && remaining > OPTIONS {
        return Err(Full::here());
    }
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &n in &left[..if more { PAGE } else { remaining }] {
        options.push(Opt::numbered(n))?;
    }
    if another {
        options.push(Opt::Number(L::Count::from(ANOTHER)))?;
    }
    let decision_kind = if matches!(kind, ChosenKind::Number { .. }) {
        DecisionKind::Mode
    } else {
        DecisionKind::ChooseObject
    };
    let d = Decision::options(player, decision_kind, options, prompt).about(about);
    Ok((d, more))
}

/// The question that asks `chooser` for a player of `kind`, a player or an opponent
/// ([`ChosenKind::Player`], [`ChosenKind::Opponent`]), about the objects `about`: one pick
/// ([`Purpose::ChoosePlayer`]) among the players [`ChosenValue::players`] offers, in turn
/// order from the chooser. `None` where no player can be chosen. A single player is answered
/// without asking, as every decision with one option is.
pub(crate) fn player_decision<L: Layout>(
    s: &State<L>,
    chooser: Seat,
    kind: ChosenKind,
    about: Bitboard<L::Slot>,
) -> Result<Option<Decision<L>>, Full> {
    player_decision_among(s, chooser, (kind, s.players()), about)
}

/// [`player_decision`] that offers only those of `among`.
pub(crate) fn player_decision_among<L: Layout>(
    s: &State<L>,
    chooser: Seat,
    (kind, among): (ChosenKind, crate::PlayerSet),
    about: Bitboard<L::Slot>,
) -> Result<Option<Decision<L>>, Full> {
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for seat in ChosenValue::<L>::players(s, chooser, kind).filter(|&seat| among.contains(seat)) {
        options.push(Opt::Player(seat))?;
    }
    if options.is_empty() {
        return Ok(None);
    }
    let prompt = Prompt::new(Purpose::ChoosePlayer);
    let d = Decision::options(chooser, DecisionKind::ChooseObject, options, prompt).about(about);
    Ok(Some(d))
}

/// The player the answer `opt` to a [`player_decision`] names.
pub(crate) fn player_value<L: Layout>(opt: Option<Opt<L>>) -> ChosenValue<L> {
    let Some(Opt::Player(seat)) = opt else {
        unreachable!("an answer among the players offered")
    };
    ChosenValue::Player(seat)
}

/// The value of `kind` that the answer `opt` to a [`decision`] of that kind names.
pub(crate) fn value<L: Layout>(kind: ChosenKind, opt: Option<Opt<L>>) -> ChosenValue<L> {
    match opt {
        Some(Opt::Number(n)) => {
            ChosenValue::of_number(kind, vellum_kernel::UnsignedNumber::to_u16_saturating(n))
        }
        _ => None,
    }
    .expect("an answer among a catalog's numbers")
}
