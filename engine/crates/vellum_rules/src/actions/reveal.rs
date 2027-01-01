//! Reveal (see [CR 701.20](https://yawgatog.com/resources/magic-rules/#R70120)).
//!
//! Implements: none. Delegates revealing a card to the kernel's knowledge store.

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::casting::start;
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Entry, Reason};
use crate::replacement::{Attaches, may_enter_attached};
use crate::resolution::Resolution;
use crate::state::Zone;
use crate::table::Capability;
use crate::zones;
use crate::zones::{arrival, library};
use vellum_card::{Amount, Arrival, Filter, Objects, Players, PutTo, Revealed, prompt};
use vellum_kernel::Attachment;

/// Reveals a card to every player
/// (see [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)): "To reveal a card,
/// show that card to all players for a brief time." Each player knows it from then on,
/// until it is shuffled or otherwise hidden anew.
#[inline]
pub fn reveal<L: Layout>(game: &mut Game<'_, L>, player: Seat, card: L::Slot) {
    game.state.reveal(game.sink, player, card);
}

/// Reveals the named cards without moving them. The next instruction can refer to the cards
/// shown this way (see CR 701.20a).
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
) -> Result<Outcome<L>, Full> {
    let named = cards;
    let cards = run.elsewhere_than(cards, Zone::Nowhere);
    let player = run.resolution().controller();
    // "Two target players each reveal the top card of their library": each reveals their own.
    let each_their_own = matches!(
        named,
        Objects::LibraryTop { players, .. }
            | Objects::LibraryBottom { players, .. }
            | Objects::AllButLibraryBottom { players, .. }
            if !matches!(players, Players::You)
    );
    for &slot in run.in_game_order(cards)?.iter() {
        // Only a hand's owner can show a card in it, whoever's instruction says to: "Then
        // each player reveals their chosen card."
        let object = run.state().object(slot);
        let by_owner = each_their_own || object.zone() == Zone::Hand;
        let revealer = by_owner.then(|| object.owner()).flatten().unwrap_or(player);
        if run.registers.at_random.contains(slot) {
            // Whoever holds it does not know which card chance picked, so it is shown to
            // them too (see [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)):
            // "show that card to all players for a brief time."
            let game = run.game();
            game.state.reveal_from_look(game.sink, revealer, slot);
        } else {
            reveal(run.game(), revealer, slot);
        }
    }
    // "Reveal the top three cards of your library. ... Then exile the rest": those of them
    // still in the library are "the rest" (see CR 701.20d).
    if matches!(named, Objects::LibraryTop { .. }) {
        run.keep_looked(cards);
    }
    if run.game().table.can(Capability::ReadsRevealed) && !cards.is_empty() {
        note_revealed(run, named, cards)?;
    }
    Ok(Outcome::acted_on(run.state(), cards))
}

/// Notes who revealed each of `cards` for [`Objects::RevealedBy`]: of the top cards of several
/// players' libraries, each player their own, and of any other cards, each card's owner. In a
/// game with one library for all, each player who reveals its top card reveals the same one.
#[cold]
#[inline(never)]
fn note_revealed<L: Layout>(
    run: &mut Run<'_, '_, L>,
    named: Objects,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if let Objects::LibraryTop { players, count } = named {
        let count = run.scene().top_count(*count);
        for player in run.scene().players(*players).in_seat_order() {
            let own: Bitboard<L::Slot> = (run.state().library_cards_from_top(player))
                .take(count)
                .collect();
            run.note_revealed(player, own & cards);
        }
        return Ok(());
    }
    if let Objects::LibraryBottom { players, count } = named {
        let count = run.scene().top_count(*count);
        for player in run.scene().players(*players).in_seat_order() {
            let own: Bitboard<L::Slot> = (run.state().library_cards_from_bottom(player))
                .take(count)
                .collect();
            run.note_revealed(player, own & cards);
        }
        return Ok(());
    }
    for &slot in run.in_game_order(cards)?.iter() {
        if let Some(owner) = run.state().object(slot).owner() {
            run.note_revealed(owner, std::iter::once(slot).collect());
        }
    }
    Ok(())
}

/// Whether `filter`, or a part of an "and" of filters, asks for a creature type shared with other
/// objects ([`Filter::SharesCreatureTypeWithObjects`]).
fn compares_creature_types(filter: Filter) -> bool {
    if let Filter::All(parts) = filter {
        return parts.iter().any(|&part| compares_creature_types(part));
    }
    matches!(filter, Filter::SharesCreatureTypeWithObjects(_))
}

/// [`Effect::RevealUntil`](vellum_card::Effect::RevealUntil): "[player] reveals cards from the
/// top of their library until they reveal a [filter] card". Each card is revealed to every
/// player before the filter reads it, so a card whose identity was not yet fixed is fixed
/// first. With no such card the whole library is revealed (see [CR 609.3]): "If an effect
/// attempts to do something impossible, it does only as much as possible." Without `then` the
/// cards stay in the library. A `cap` also stops it once that many cards are revealed. With
/// `then`, revealing stops at the [`Revealed::matches`]th card accepted, the cards that matched go where [`Revealed::found`]
/// names ([`PutTo::BattlefieldUnderYours`] giving them to the ability's controller) and the other cards revealed where [`Revealed::rest`] names, or every card revealed
/// there when none matched, as Hermit Druid's "Put that card into your hand and all other
/// cards revealed this way into your graveyard" does. The outcome is every revealed card, and
/// its `last` is the one that matched.
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[cold]
#[inline(never)]
pub(crate) fn until_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    filter: Filter,
    then: Option<&Revealed>,
    count: Option<Amount>,
    cap: Option<Amount>,
) -> Result<Outcome<L>, Stop> {
    // Read before anything is revealed (see CR 608.2h).
    if count.is_some() || cap.is_some() {
        let (game, _) = run.resolving();
        layers::refresh(game.state, game.table, game.sink)?;
    }
    let wanted = match count {
        Some(amount) => run.scene().count_amount(amount)?,
        None => u32::from(then.map_or(1, |then| then.matches)),
    };
    let mut left = match cap {
        Some(amount) => run.scene().count_amount(amount)?,
        None => u32::MAX,
    };
    let Some(revealer) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    // "A card that shares a card type with it" compares with the types passed as X, and a stat
    // comparison against an amount ("with greater mana value") passes that amount as X (see
    // CR 608.2h).
    let shared =
        (filter.shares_card_type_with()).map(|objects| run.scene().types_among(objects).0.into());
    let compared = match filter.reads_amount() {
        Some(amount) => u32::try_from(run.scene().value(*amount)?).ok(),
        None => None,
    };
    let no_match = filter.reads_amount().is_some() && compared.is_none();
    // "A card with that name" is compared with the name chosen, which X can't hold.
    let chosen_name = (filter == Filter::Chosen(vellum_card::ChosenKind::CardName))
        .then(|| run.scene().chosen_card_name());
    let (_, resolving) = run.resolving();
    let you = resolving.entry.controller();
    let x = shared
        .or(compared)
        .unwrap_or_else(|| vellum_kernel::UnsignedNumber::to_u32_saturating(resolving.entry.x));
    let mut shown = Bitboard::EMPTY;
    let mut last = None;
    let mut matched = Bitboard::EMPTY;
    let mut wanted = wanted;
    // A filter that compares creature types with another object, one that has died among them,
    // is read as the resolution names objects (see CR 608.2h), and so is one that compares with
    // the source's power.
    let by_scene = compares_creature_types(filter) || filter.reads_source_power();
    // Read the library anew for each card: revealing a card may fix which card it is.
    while wanted > 0 && left > 0 {
        let (game, _) = run.resolving();
        let next =
            (game.state.library_cards_from_top(revealer)).find(|&slot| !shown.contains(slot));
        let Some(slot) = next else { break };
        reveal(game, revealer, slot);
        shown.insert(slot);
        left -= 1;
        let accepted = if by_scene {
            !(run.scene().passing_by_name(Bitboard::single(slot), filter)).is_empty()
        } else {
            let (game, resolving) = run.resolving();
            let words = resolving.words(game);
            match chosen_name {
                Some(name) => name.is_some_and(|name| game.state.has_name(game.table, slot, name)),
                None => !no_match && filter.matches_x(game.state, game.table, slot, you, &words, x),
            }
        };
        if accepted {
            last = Some(slot);
            matched.insert(slot);
            wanted -= 1;
        }
    }
    let entering = match then.and_then(Revealed::sorting) {
        Some(filter) => entering_if(run, matched, *filter)?,
        None => Bitboard::EMPTY,
    };
    // Read before the card moves: a creature that has left the battlefield is nothing to attach
    // to (see CR 400.7).
    let host = match then.map(|then| then.found) {
        Some(PutTo::BattlefieldAttachedTo(to)) => run.permanents(*to).slots().min(|slot| slot),
        _ => None,
    };
    let (game, resolving) = run.resolving();
    if let Some(&Revealed { found, rest, .. }) = then {
        let mut others = shown & !matched;
        match found {
            PutTo::BattlefieldIfElseHand(_) => {
                library::put_to(
                    game,
                    revealer,
                    entering,
                    PutTo::Battlefield { tapped: false },
                )?;
                library::put_to(
                    game,
                    revealer,
                    matched & !entering,
                    PutTo::Hand { reveal: false },
                )?;
            }
            PutTo::BattlefieldUnderYours { tapped } => {
                zones::put_onto_battlefield_under(game, you, matched, tapped)?;
            }
            PutTo::BattlefieldAttacking => {
                put_attacking(game, resolving, revealer, matched)?;
            }
            PutTo::BattlefieldAttachedTo(_) => {
                for &card in game.state.in_game_order(game.table, matched)?.iter() {
                    put_attached(game, revealer, card, host)?;
                }
            }
            PutTo::CastFreeOrBottom => {
                offer_cast(game, resolving, you, matched)?;
                // Neither the spell cast nor a card drawn to pay for it is still in the
                // library (see CR 400.7).
                others = shown & game.state.in_zone(Zone::Library);
            }
            PutTo::BattlefieldOrHand { tapped, .. } => {
                if !matched.is_empty() {
                    library::battlefield_or_hand(
                        game,
                        resolving,
                        revealer,
                        matched,
                        tapped,
                        Some(Filter::Any),
                    )?;
                }
            }
            PutTo::Hand { .. }
            | PutTo::Battlefield { .. }
            | PutTo::BattlefieldMayTransform
            | PutTo::BattlefieldWithCounter(_)
            | PutTo::BattlefieldFaceDown(_)
            | PutTo::Graveyard
            | PutTo::Exile
            | PutTo::LibraryBottom
            | PutTo::RevealOnTop
            | PutTo::BattlefieldOrHandIf { .. }
            | PutTo::MayEnterMatchingElseHand(_)
            | PutTo::LandsTappedElseHand
            | PutTo::BattlefieldLandsTapped => {
                library::put_to(game, revealer, matched, found)?;
            }
        }
        let bottom =
            Prompt::new(Purpose::Arrange).places(prompt::Place::Bottom, prompt::Place::Bottom);
        let top = Prompt::new(Purpose::Arrange).places(prompt::Place::Top, prompt::Place::Top);
        library::put_rest(game, resolving, revealer, others, rest, (bottom, top))?;
    }
    let outcome = Outcome {
        last,
        ..Outcome::acted_on(game.state, shown)
    };
    if then.is_none() {
        // The cards stay in the library, where a later instruction may still name them after
        // others: "Put the revealed cards on the bottom of your library in any order."
        run.keep_looked(shown);
        if run.game().table.can(Capability::ReadsRevealed) {
            run.note_revealed(revealer, shown);
        }
    }
    Ok(outcome)
}

/// "Put that card onto the battlefield attached to that creature" of a card a reveal-until
/// found, under the control of `player`. An Equipment that can't be attached to `host`, or with
/// no `host`, enters unattached (see CR 301.5e), and an Aura stays where it is (see CR 303.4i).
#[cold]
#[inline(never)]
fn put_attached<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    slot: L::Slot,
    host: Option<L::Slot>,
) -> Result<(), Full> {
    let entry = Entry {
        controller: Some(player),
        ..Entry::default()
    };
    let among = host.map_or(Bitboard::EMPTY, Bitboard::single);
    let (s, t, sink) = (&*game.state, game.table, &*game.sink);
    let (attaches, onto) = may_enter_attached(s, t, sink, slot, entry, among)?;
    if attaches == Attaches::Aura && onto.is_empty() {
        return Ok(());
    }
    // One token of a stack takes the Equipment alone.
    let attach = match host.filter(|_| !onto.is_empty()) {
        Some(host) => Some(Attachment::Object(zones::tokens::stack::split_one(
            game.state, game.sink, host,
        )?)),
        None => None,
    };
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    let card = Bitboard::single(slot);
    let entry = Entry { attach, ..entry };
    event::move_batch_by(
        s,
        t,
        sink,
        player,
        card,
        Zone::Battlefield,
        Reason::Effect,
        entry,
    )
}

/// Which of the cards a reveal-until found enter the battlefield, as "if its mana value is less
/// than or equal to the number of lands you control, put it onto the battlefield" says
/// ([`PutTo::BattlefieldIfElseHand`]).
#[cold]
#[inline(never)]
fn entering_if<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matched: Bitboard<L::Slot>,
    filter: Filter,
) -> Result<Bitboard<L::Slot>, Full> {
    let (game, _) = run.resolving();
    layers::refresh(game.state, game.table, game.sink)?;
    Ok(run.scene().passing(matched, filter))
}

/// "Put that card onto the battlefield tapped and attacking" of the cards a reveal-until found,
/// under the control of `player`, who chooses what each attacks (see
/// [CR 508.4](https://yawgatog.com/resources/magic-rules/#R5084)): "its controller chooses which
/// defending player, planeswalker a defending player controls, or battle a defending player
/// protects it's attacking as it enters the battlefield".
#[cold]
#[inline(never)]
pub(crate) fn put_attacking<L: Layout>(
    game: &mut Game<'_, L>,
    resolving: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    if cards.is_empty() {
        return Ok(());
    }
    let arrival = Arrival::attacking(Players::EachOpponent);
    let counters = [None; vellum_card::effect::MOST_ARRIVAL_COUNTERS];
    let opponents = game.state.opponents_of(player);
    let arriving = arrival::plan(game, arrival, counters, player, opponents)?;
    let entry = Entry {
        controller: Some(player),
        ..arriving.entry
    };
    let (to, reason) = (Zone::Battlefield, Reason::Effect);
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    event::move_batch_by(s, t, sink, player, cards, to, reason, entry)?;
    // A replacement effect may have sent one elsewhere.
    let entered = cards & game.state.in_zone(Zone::Battlefield);
    arrival::aim(game, resolving, player, entered, &arriving)
}

/// "You may cast that card without paying its mana cost" of the card a reveal-until found,
/// while the ability resolves (see
/// [CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)): "they do so by following
/// the steps in rules 601.2a-i, except no player receives priority after it's cast."
#[cold]
#[inline(never)]
fn offer_cast<L: Layout>(
    game: &mut Game<'_, L>,
    resolving: &mut Resolution<'_, L>,
    player: Seat,
    matched: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    if !matched.is_empty() {
        // No limit on the spell's mana value: the filter has already read the card's.
        start::offer_free_below(game, resolving, matched, player, i64::MAX)?;
    }
    Ok(())
}
