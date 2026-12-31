//! A player a permanent chooses as it enters ([`vellum_card::Rewrite::Choose`] of
//! [`ChosenKind::Player`] or [`ChosenKind::Opponent`]), as Stuffy Doll's "As this creature
//! enters, choose a player." and Nyxathid's "choose an opponent." The choice is one pick among
//! the players offered ([`catalog::player_decision`]), made before the permanent enters (see
//! CR 614.12a). In a two-player game an opponent is the one player offered, so nobody is asked.
//! Looking at an opponent's hand as the permanent enters ([`vellum_card::Rewrite::LookAtHand`])
//! chooses the opponent the same way.
//! A card name chosen among the hands opponents reveal ([`vellum_card::Rewrite::NameFromHands`]) is
//! one pick among the revealed cards ([`name_from_hands`]).
//! A permanent another chooses as it enters ([`vellum_card::Rewrite::ChoosePermanent`]) is one pick
//! among those on the battlefield, and remembers which chose it. One of its controller's own that it
//! puts a counter on ([`vellum_card::Rewrite::PutCounterOnControlled`]) is chosen the same way, and
//! so is the one an attachment enters attached to ([`vellum_card::Rewrite::EntersAttachedToChosen`]).
//! An anchor word of the entering face ([`ChosenKind::Anchor`]) is one option of a mode, and so is
//! the word that each player chooses ([`ChosenKind::WordOfEach`]).
//!
//! Implements: none. Asks the choice the parent module's rule makes.

use vellum_card::{ChosenKind, Colors, Face, Filter, Keywords, Prompt, Purpose, Rewrite, Words};
use vellum_kernel::chosen::{ANOTHER, CARD_TYPES, ChosenValue};
use vellum_kernel::memos::{LinkKind, Memo};
use vellum_kernel::query::Copiable;

use super::super::answer;
use super::super::enchant::may_enter_attached_as;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::decision::{Candidates, Choice, Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::{Layout, Queue as _};
use crate::profile::Stops;
use crate::replacement::event::{Entry, Event, Sink};
use crate::state::{State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};
use crate::zones::counters::{self, Putter};

/// Records the value of `kind` the permanent in `slot` chooses as it enters under `player`'s
/// control ([`choose_value`]), if it chooses one.
pub(super) fn choose<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    chosen: (ChosenKind, Option<&'static Filter>),
) -> Result<(), Full> {
    if chosen.0 == ChosenKind::SecondBasicLandType {
        return two_basic_land_types(s, t, sink, slot, player);
    }
    if let Some(value) = choose_value(s, t, sink, slot, player, chosen)? {
        sink.chosen.push((slot, value))?;
    }
    Ok(())
}

/// The value of `kind` that the permanent in `slot` chooses as it enters under `player`'s
/// control, or as it becomes attached to a creature ([`Rewrite::Choose`]), among the names of cards `among` accepts if it says, asked
/// through the record of answers ([`answer`]). A catalog longer than one decision holds is
/// asked a page at a time ([`catalog::entering_page`]), each page a question of its own. A
/// player is one pick among the players offered ([`player`]), and none is chosen where
/// none can be.
pub(crate) fn choose_value<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    (kind, among): (ChosenKind, Option<&'static Filter>),
) -> Result<Option<ChosenValue<L>>, Full> {
    if matches!(kind, ChosenKind::Player | ChosenKind::Opponent) {
        return self::player(s, sink, slot, player, kind);
    }
    if kind == ChosenKind::TwoPlayers {
        return two_players(s, sink, slot, player);
    }
    if kind == ChosenKind::TwoColors {
        return two_colors(s, t, sink, slot, player).map(Some);
    }
    if kind == ChosenKind::ColorAndCreatureType {
        // Two questions, the color first, whose answers are one value.
        let color = choose_value(s, t, sink, slot, player, (ChosenKind::Color, None))?;
        let of = (ChosenKind::CreatureType, None);
        let creature_type = choose_value(s, t, sink, slot, player, of)?;
        return Ok(match (color, creature_type) {
            (Some(ChosenValue::Color(color)), Some(chosen)) => {
                Some(ChosenValue::ColorAndCreatureType {
                    color,
                    creature_type: chosen.byte(),
                })
            }
            _ => None,
        });
    }
    let mut start = 0;
    loop {
        let (d, more) = catalog::entering_page(t, player, (kind, among), slot, start)?;
        let chosen = d.candidates.option(answer(s, sink, &d)?);
        if more && chosen == Some(Opt::Number(L::Count::from(ANOTHER))) {
            start += catalog::PAGE;
            continue;
        }
        return Ok(Some(catalog::value(kind, chosen)));
    }
}

/// Records the opponent that `player` secretly chooses for the permanent in `slot` as it enters
/// ([`Rewrite::ChooseOpponentSecretly`], see CR 614.12a), apart from what permanents choose openly
/// ([`Sink::chosen_secretly`]). With one opponent nothing is asked.
#[cold]
#[inline(never)]
pub(super) fn opponent_secretly<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
) -> Result<(), Full> {
    let about = Bitboard::single(slot);
    let Some(d) = catalog::player_decision(s, player, ChosenKind::Opponent, about)? else {
        return Ok(());
    };
    let forced = s.profile().stops == Stops::Forced;
    let choice = match sink.asking.recorded_secret(&d, forced, player) {
        Some(choice) => choice,
        None => answer(s, sink, &d)?,
    };
    let chosen = catalog::player_value(d.candidates.option(choice));
    sink.chosen_secretly.push((slot, chosen, player));
    Ok(())
}

/// The player of `kind` that `chooser` chooses for the permanent in `slot` as it enters or
/// transforms,
/// asked through the record of answers, or `None` where no player can be chosen.
///
/// Out of line: only a game with a card that chooses a player comes here.
#[cold]
#[inline(never)]
pub(crate) fn player<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    chooser: Seat,
    kind: ChosenKind,
) -> Result<Option<ChosenValue<L>>, Full> {
    let Some(d) = catalog::player_decision(s, chooser, kind, Bitboard::single(slot))? else {
        return Ok(None);
    };
    let chosen = d.candidates.option(answer(s, sink, &d)?);
    Ok(Some(catalog::player_value(chosen)))
}

/// "As this enters, an opponent chooses a [kind]" ([`vellum_card::Rewrite::ChooseByOpponent`]):
/// `controller` picks which opponent, where there are several, and that opponent chooses the
/// value, before the permanent enters (see [CR 614.12a]): "If a replacement effect that modifies
/// how a permanent enters the battlefield requires a choice, that choice is made before the
/// permanent enters the battlefield." With no opponent left, nothing is chosen.
///
/// Out of line: only a game with such a card comes here.
///
/// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
#[cold]
#[inline(never)]
pub(crate) fn by_opponent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    controller: Seat,
    kind: ChosenKind,
) -> Result<(), Full> {
    let opponent = player(s, sink, slot, controller, ChosenKind::Opponent)?;
    if let Some(ChosenValue::Player(opponent)) = opponent {
        choose(s, t, sink, slot, opponent, (kind, None))?;
    }
    Ok(())
}

/// "As this enters, you and an opponent each choose a card name"
/// ([`vellum_card::Rewrite::ChooseNamesWithOpponent`]), among the names of cards `among` accepts:
/// `controller` picks which opponent, where there are several, and then each of the two chooses, the
/// active player first (see CR 101.4), before the permanent enters (see CR 614.12a at
/// [`by_opponent`]). The second may choose the first one's name again, since nothing says the two
/// differ. With no opponent left, `controller` chooses alone.
///
/// Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
pub(super) fn names_with_opponent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    controller: Seat,
    among: &'static Filter,
) -> Result<(), Full> {
    let mut choosers = PlayerSet::only(controller);
    let opponent = player(s, sink, slot, controller, ChosenKind::Opponent)?;
    if let Some(ChosenValue::Player(opponent)) = opponent {
        choosers.insert(opponent);
    }
    for chooser in s.players_in_turn_order(choosers) {
        let name = (ChosenKind::CardName, Some(among));
        // The permanent keeps each name once, so a name both players chose is stored once.
        if let Some(value) = choose_value(s, t, sink, slot, chooser, name)?
            && !sink.chosen.iter().any(|&had| had == (slot, value))
        {
            sink.chosen.push((slot, value))?;
        }
    }
    Ok(())
}

/// The two players `chooser` chooses for the permanent in `slot` as it enters
/// ([`ChosenKind::TwoPlayers`]): one question among every player, then another that leaves out the
/// first answer. With two players in the game they are the two, and nobody is asked, since either
/// order is the same choice. `None` with fewer.
///
/// Out of line: only a game with a card that chooses two players comes here.
#[cold]
#[inline(never)]
pub(crate) fn two_players<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    chooser: Seat,
) -> Result<Option<ChosenValue<L>>, Full> {
    let mut left = s.players();
    if left.count() <= 2 {
        return Ok((left.count() == 2).then_some(ChosenValue::TwoPlayers(left)));
    }
    let mut chosen = PlayerSet::NOBODY;
    for _ in 0..2 {
        let among = (ChosenKind::Player, left);
        let asked = catalog::player_decision_among(s, chooser, among, Bitboard::single(slot))?;
        let Some(d) = asked else {
            return Ok(None);
        };
        let answered = catalog::player_value::<L>(d.candidates.option(answer(s, sink, &d)?));
        if let ChosenValue::Player(player) = answered {
            chosen.insert(player);
            left.remove(player);
        }
    }
    Ok(Some(ChosenValue::TwoPlayers(chosen)))
}

/// The `count` keywords among `among` that `chooser` chooses for the permanent in `slot` as it
/// enters ([`Rewrite::ChooseKeywords`]): one question for each, which leaves out the earlier
/// answers (see CR 614.12a at [`by_opponent`]). The permanent keeps them as one value.
///
/// Out of line: only a game with a card that chooses keywords comes here.
#[cold]
#[inline(never)]
pub(super) fn keywords<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    chooser: Seat,
    (among, count): (&'static [Keywords], u8),
) -> Result<(), Full> {
    let mut chosen = Keywords::NONE;
    let (mut first, mut second) = (None, None);
    for _ in 0..count {
        let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
        for &keyword in among.iter().filter(|&&keyword| !chosen.intersects(keyword)) {
            options.push(Opt::Number(L::Count::from(keyword_bit(keyword))))?;
        }
        let prompt = Prompt::new(Purpose::ChooseKeyword);
        let d = Decision::options(chooser, DecisionKind::Mode, options, prompt)
            .about(Bitboard::single(slot));
        let Some(Opt::Number(n)) = d.candidates.option(answer(s, sink, &d)?) else {
            unreachable!("a mode is answered with one of its numbers")
        };
        let bit = vellum_kernel::UnsignedNumber::to_u8_saturating(n);
        chosen = chosen.union(Keywords(1 << bit));
        if first.is_none() {
            first = Some(bit);
        } else {
            second = Some(bit);
        }
    }
    if let Some(first) = first {
        let second = second.unwrap_or(first);
        sink.chosen
            .push((slot, ChosenValue::Keywords { first, second }))?;
    }
    Ok(())
}

/// The bit of the one keyword in `keyword`.
fn keyword_bit(keyword: Keywords) -> u8 {
    u8::try_from(keyword.0.trailing_zeros()).expect("a keyword's bit fits a byte")
}

/// The two colors `chooser` chooses for the permanent in `slot` as it enters
/// ([`ChosenKind::TwoColors`]): one color question, then another that leaves out the first
/// answer.
///
/// Out of line: only a game with a card that chooses two colors comes here.
#[cold]
#[inline(never)]
pub(crate) fn two_colors<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    chooser: Seat,
) -> Result<ChosenValue<L>, Full> {
    let mut chosen = Colors::NONE;
    for _ in 0..2 {
        let asked = (Prompt::new(Purpose::Color), Bitboard::single(slot));
        let keep = |n| !chosen.intersects(Colors::EACH[usize::from(n)]);
        let (d, _) = catalog::page(t, chooser, ChosenKind::Color, asked, &keep, 0)?;
        let answered = d.candidates.option(answer(s, sink, &d)?);
        if let ChosenValue::Color(color) = catalog::value(ChosenKind::Color, answered) {
            chosen = chosen.union(color);
        }
    }
    Ok(ChosenValue::Color(chosen))
}

/// The two basic land types `chooser` chooses for the permanent in `slot` as it enters
/// ([`ChosenKind::SecondBasicLandType`]): one question, then another that leaves out the first
/// answer. The permanent keeps the first as a [`ChosenKind::BasicLandType`] and the second apart
/// from it, since its other ability tells them apart.
///
/// Out of line: only a game with a card that chooses two land types comes here.
#[cold]
#[inline(never)]
fn two_basic_land_types<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    chooser: Seat,
) -> Result<(), Full> {
    let mut first = None;
    for kind in [ChosenKind::BasicLandType, ChosenKind::SecondBasicLandType] {
        let asked = (Prompt::new(kind.purpose()), Bitboard::single(slot));
        let keep = |n| first != Some(n);
        let (d, _) = catalog::page(t, chooser, kind, asked, &keep, 0)?;
        let value = catalog::value(kind, d.candidates.option(answer(s, sink, &d)?));
        first = Some(value.number());
        sink.chosen.push((slot, value))?;
    }
    Ok(())
}

/// "As this enters, choose a card type shared among two exiled cards used to craft it"
/// ([`Rewrite::ChooseSharedCardType`]): one card type of those that at least `cards` of the materials
/// have ([`State::types_shared_to_craft`]), chosen by `player` before the permanent enters (see CR
/// 614.12a at [`by_opponent`]). With no such type nothing is chosen.
///
/// Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
pub(super) fn shared_card_type<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    cards: u8,
) -> Result<(), Full> {
    let shared = s.types_shared_to_craft(t, slot, cards);
    let asked = (Prompt::new(Purpose::CardType), Bitboard::single(slot));
    let keep = |n| shared.intersects(CARD_TYPES[usize::from(n)].0);
    let (d, _) = catalog::page(t, player, ChosenKind::CardType, asked, &keep, 0)?;
    if d.is_empty() {
        return Ok(());
    }
    let chosen = d.candidates.option(answer(s, sink, &d)?);
    let value = catalog::value(ChosenKind::CardType, chosen);
    sink.chosen.push((slot, value))
}

/// The anchor word of `face`, the face the permanent in `slot` enters with, that `player`
/// chooses for it ([`Purpose::Anchor`]): Hollowmurk Siege's "choose Sultai or Abzan". A copy
/// chooses among the words of the face it copies.
#[cold]
#[inline(never)]
pub(super) fn anchor<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    face: &Face,
) -> Result<ChosenValue<L>, Full> {
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for n in t.anchors_of(face) {
        options.push(Opt::Number(L::Count::from(n)))?;
    }
    let prompt = Prompt::new(Purpose::Anchor);
    let d = Decision::options(player, DecisionKind::Mode, options, prompt)
        .about(Bitboard::single(slot));
    let chosen = d.candidates.option(answer(s, sink, &d)?);
    Ok(catalog::value(ChosenKind::Anchor, chosen))
}

/// "As this enters, each player chooses [one word] or [another]" ([`ChosenKind::WordOfEach`]): each
/// player chooses among the words of `face`, the face the permanent in `slot` enters with, in turn
/// order from the active player (see CR 101.4), before it enters (see CR 614.12a). Each is told of
/// the choices before theirs. The permanent keeps the players who chose each word.
#[cold]
#[inline(never)]
pub(super) fn word_of_each<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    face: &Face,
) -> Result<(), Full> {
    let mut chosen: Vec<(u8, PlayerSet)> = Vec::new();
    for player in s.players_in_turn_order(s.players()) {
        let value = anchor(s, t, sink, slot, player, face)?;
        let ChosenValue::Anchor(word) = value else {
            continue;
        };
        if let Some((_, players)) = chosen.iter_mut().find(|(known, _)| *known == word) {
            players.insert(player);
        } else {
            chosen.push((word, PlayerSet::only(player)));
        }
        sink.note(Event::ValueChosen { player, value });
    }
    for (word, players) in chosen {
        let value = ChosenValue::WordOf { word, players };
        sink.chosen.push((slot, value))?;
    }
    Ok(())
}

/// Has `player`, who will control the permanent in `slot`, choose one of the permanents `among`
/// accepts as it enters ([`vellum_card::Rewrite::ChoosePermanent`]), and keeps it until the
/// permanent has entered ([`remember_permanents`]). The choice comes before any permanent of the
/// batch moves, so none that enters at the same time is offered. It is no target, so hexproof and
/// protection do not stop it. With nothing to choose nothing is asked. A choice made again, as
/// when the move paused to ask, takes the earlier one's place.
#[cold]
#[inline(never)]
pub(super) fn permanent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    (among, optional): (&Filter, bool),
) -> Result<(), Full> {
    // The battlefield's list has no phased-out permanent (see CR 702.26b).
    let here = s.battlefield().iter().copied().collect();
    pick(s, t, sink, slot, player, here, (among, optional))
}

/// Has `player`, who will control the permanent in `slot`, choose one of the permanents they
/// control that `among` accepts, to put a counter on as it enters
/// ([`vellum_card::Rewrite::PutCounterOnControlled`]). [`remember_permanents`] puts it there once
/// the permanent has entered. Everything else is as [`permanent`] says.
#[cold]
#[inline(never)]
pub(super) fn controlled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    among: &Filter,
) -> Result<(), Full> {
    let here = (s.battlefield().iter().copied())
        .filter(|&p| s.controller(p) == player)
        .collect();
    pick(s, t, sink, slot, player, here, (among, false))
}

/// Has `player`, who will control the attachment in `slot`, choose one of the permanents they control
/// that `among` accepts and that it could be attached to, for it to enter attached to
/// ([`vellum_card::Rewrite::EntersAttachedToChosen`]). What it could be attached to is asked of it as
/// it would exist on the battlefield, entering as `entry` says and as a copy of `copied` if it is
/// one, so protection from it rules a permanent out (see CR 702.16d). It is no target, so hexproof
/// and shroud do not. With nothing to choose nothing is asked, and it enters attached to nothing.
#[cold]
#[inline(never)]
pub(super) fn host<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    (entry, copied): (Entry<L>, Option<Copiable<L>>),
    among: &Filter,
) -> Result<Option<L::Slot>, Full> {
    let here: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&p| p != slot && s.controller(p) == player)
        .collect();
    let here = among.select(s, t, here, player, &Words::NONE);
    let (_, hosts) = may_enter_attached_as(s, t, slot, entry, copied, here)?;
    let offered = crate::engine::collapse(s, hosts);
    if offered.is_empty() {
        return Ok(None);
    }
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let d = Decision::objects(player, DecisionKind::ChooseObject, offered, prompt)
        .about(Bitboard::single(slot));
    let Some(chosen) = d.candidates.object(answer(s, sink, &d)?) else {
        return Ok(None);
    };
    crate::zones::tokens::stack::split_one(s, sink, chosen).map(Some)
}

/// The choice of [`permanent`] and [`controlled`], among the permanents `here`.
fn pick<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    here: Bitboard<L::Slot>,
    (among, optional): (&Filter, bool),
) -> Result<(), Full> {
    sink.chosen_permanents.retain(|&(by, _)| by != slot);
    let here = here.filter(|p| p != slot);
    let offered = crate::engine::collapse(s, among.select(s, t, here, player, &Words::NONE));
    if offered.is_empty() {
        return Ok(());
    }
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let about = Bitboard::single(slot);
    let selected = if optional {
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        options.push(Opt::Done)?;
        Candidates::<L>::extend_options(&mut options, offered, |out, p| out.push(Opt::Object(p)))?;
        let d = Decision::options(player, DecisionKind::ChooseUpTo, options, prompt).about(about);
        let Some(Opt::Object(chosen)) = d.candidates.option(answer(s, sink, &d)?) else {
            return Ok(());
        };
        Some(chosen)
    } else {
        let d = Decision::objects(player, DecisionKind::ChooseObject, offered, prompt).about(about);
        d.candidates.object(answer(s, sink, &d)?)
    };
    if let Some(chosen) = selected {
        let chosen = crate::zones::tokens::stack::split_one(s, sink, chosen)?;
        sink.chosen_permanents.push((slot, chosen));
    }
    Ok(())
}

/// Carries out what the batch that has just moved chose permanents for. Each remembers which chose
/// it, for that one's other abilities (see [CR 607.2d]): "The second ability refers only to a choice
/// made as a result of the first ability." An attachment whose other ability makes what it is
/// attached to a copy of the one chosen keeps that one's copiable values
/// ([`State::keep_entry_choice`]), read now, before its own copy effect applies. One chosen for a
/// counter gets the counter and remembers nothing, and one chosen for its text box exchanges it
/// ([`vellum_card::Rewrite::ExchangeRulesTextWithChosen`]). One that has left the battlefield since is no
/// longer there to choose, as one the entering permanent devoured.
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent entered with (see CR 614.12)"
)]
pub(in crate::replacement) fn remember_permanents<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    for (chooser, chosen) in std::mem::take(&mut sink.chosen_permanents) {
        let (Some(by), Some(permanent)) = (s.permanent_at(chooser), s.permanent_at(chosen)) else {
            continue;
        };
        let face = s.definition(chooser).face(t);
        let counter = (face.abilities.iter()).find_map(|ability| {
            if let Rewrite::PutCounterOnControlled { kind, .. } = ability.replacement()?.rewrite {
                Some(kind)
            } else {
                None
            }
        });
        if let Some(kind) = counter {
            // What replaces or forbids the counter is read from the layer results.
            layers::refresh(s, t, sink)?;
            let putter = Putter::effect(s.controller(chooser));
            sink.enter_source(|| s.object_ref(chooser));
            let one = L::Count::from(1);
            let put = counters::add(&mut Game::new(s, t, sink), permanent, kind, one, putter);
            sink.leave();
            put?;
            continue;
        }
        let exchanges = (face.abilities.iter())
            .filter_map(vellum_card::Ability::replacement)
            .any(|r| matches!(r.rewrite, Rewrite::ExchangeRulesTextWithChosen(_)));
        if exchanges {
            crate::continuous::rules_text::exchange_as_entered(s, t, sink, by, permanent)?;
            continue;
        }
        let memo = Memo::linked(LinkKind::ChosenAsEntered, s.object_ref(chooser));
        s.remember(chosen, memo)?;
        if t.can(Capability::CopiesEntryChoice) && layers::copies_choice(face) {
            // A face-down permanent gives its blank values, never its hidden card (see CR 707.2).
            let values = s.copiable_to_copy(chosen).recorded(t);
            let kept = crate::zones::tokens::inherited(t, values, s.inherited(chosen));
            s.keep_entry_choice(by, values)?;
            s.inherit(chooser, kept)?;
        }
    }
    Ok(())
}

/// Has `player`, who will control the permanent in `slot`, look at the hand of an opponent they
/// choose as it enters ([`vellum_card::Rewrite::LookAtHand`]). The look is made in the run that
/// enters the permanent, so a choice that follows in the same run is asked with the hand known.
/// A player with no opponent looks
/// at nothing.
#[cold]
#[inline(never)]
pub(super) fn look_at_hand<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
) -> Result<(), Full> {
    let chosen = self::player(s, sink, slot, player, ChosenKind::Opponent)?;
    if let Some(ChosenValue::Player(opponent)) = chosen {
        let hand = s.zone(ZoneKey::Of(opponent, Zone::Hand));
        s.look_and_record(sink, player, hand);
        sink.looked = Some((slot, opponent));
    }
    Ok(())
}

/// Has each opponent of `player`, who will control the permanent in `slot`, reveal their hand,
/// and `player` choose the name of one of the revealed cards `among` accepts
/// ([`vellum_card::Rewrite::NameFromHands`]). It is one name however many opponents there are,
/// chosen by one pick among all the revealed cards, and with none to pick there is no name. The
/// name is kept as any value chosen as a permanent enters is, before the permanent enters (see
/// [CR 614.12a]): "If a replacement effect that modifies how a permanent enters the battlefield
/// requires a choice, that choice is made before the permanent enters the battlefield."
///
/// A split card in a hand has the names of both halves, of which the player then chooses one
/// (see [CR 201.4b]): "If a player wants to choose the name of a split card, the player must
/// choose the name of one of its halves, but not both." Any other card has one name there, so
/// nothing more is asked.
///
/// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
/// [CR 201.4b]: https://yawgatog.com/resources/magic-rules/#R2014b
#[cold]
#[inline(never)]
pub(super) fn name_from_hands<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    among: &Filter,
) -> Result<(), Full> {
    let mut revealed = Bitboard::EMPTY;
    let opponents = s.opponents_of(player);
    for opponent in s.players_in_turn_order_from(player, opponents) {
        let hand = s.only_cards(s.zone(ZoneKey::Of(opponent, Zone::Hand)));
        for &card in s.in_game_order(t, hand)?.iter() {
            s.reveal(sink, opponent, card);
        }
        revealed |= hand;
    }
    let able = among.select(s, t, revealed, player, &Words::NONE);
    let able = crate::engine::collapse(s, able);
    if able.is_empty() {
        return Ok(());
    }
    let about = Bitboard::single(slot);
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let d = Decision::objects(player, DecisionKind::ChooseObject, able, prompt).about(about);
    let Some(card) = d.candidates.object(answer(s, sink, &d)?) else {
        return Ok(());
    };
    let names = s.names_of(t, card);
    // "Another card" has no name here, so it is not offered.
    let is_its_name = |n| {
        ChosenValue::<L>::of_number(ChosenKind::CardName, n)
            .and_then(|value| value.card_name(t))
            .is_some_and(|name| names.include(name))
    };
    let prompt = Prompt::new(Purpose::CardNameOfKind);
    let d = catalog::decision_among(t, player, ChosenKind::CardName, prompt, about, is_its_name)?;
    let choice = match d.len() {
        0 => return Ok(()),
        1 => Choice(0),
        _ => answer(s, sink, &d)?,
    };
    let name = catalog::value(ChosenKind::CardName, d.candidates.option(choice));
    sink.chosen.push((slot, name))
}
