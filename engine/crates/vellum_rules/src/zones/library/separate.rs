//! Cards of the top of a library separated into two piles, one of which another player chooses: a
//! face-down pile and a face-up pile of cards looked at ([`vellum_card::Taken::FaceDownPile`]), or
//! two piles of cards revealed ([`vellum_card::Taken::RevealedPiles`]), and two piles exiled
//! face down ([`vellum_card::Taken::ExiledPiles`]), or one face down and one face up
//! ([`vellum_card::Taken::ExiledFaceDownPile`]).
//!
//! Implements: CR 700.3, CR 700.3a, CR 700.3d

use vellum_card::{LibraryRest, Players, prompt};

use super::revealed;
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop};
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::objects::linked;
use crate::replacement::event::Reason;
use crate::state::Zone;
use crate::zones;

/// The pile chosen and the other one.
type Piles<L> = (Bitboard<<L as Layout>::Slot>, Bitboard<<L as Layout>::Slot>);

/// "Look at the top [look] cards of your library and separate them into a face-down pile and a
/// face-up pile. An opponent chooses one of those piles. Put that pile into your hand and the
/// other into your graveyard."
///
/// The other players learn only the face-up cards. Each pick is hidden
/// ([`choices::hidden_pick`]), so a state dealt anew for one of them puts the same slots in the
/// face-down pile whatever cards it deals there. The outcome is the cards of the pile that
/// was chosen.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    chooser: Players,
) -> Result<Outcome<L>, Stop> {
    let mut taken = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let looked = super::top(run.state(), player, look);
        zones::look_at(run.game(), player, looked);
        let purposes = (Purpose::Separate, Purpose::ChoosePile);
        if let Some((chosen, _)) = piles(
            run,
            player,
            player,
            looked,
            Some(chooser),
            purposes,
            LibraryRest::Graveyard,
        )? {
            taken |= chosen;
        }
    }
    Ok(Outcome::acted_on(run.state(), taken))
}

/// "Reveal the top [look] cards of your library and separate them into two piles. An opponent
/// chooses one of those piles. Put that pile into your hand and the other into your graveyard."
///
/// Every player sees every card, so the two questions name them
/// ([`Purpose::SeparateRevealed`], [`Purpose::ChooseRevealedPile`]). The outcome is the cards of
/// the other pile that reached a graveyard, as "for each card put into your graveyard this way"
/// counts them: one that a replacement effect put elsewhere is not among them.
#[cold]
#[inline(never)]
pub(super) fn instruction_revealed<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    chooser: Players,
    rest: LibraryRest,
) -> Result<Outcome<L>, Stop> {
    let mut buried = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let shown = super::top(run.state(), player, look);
        revealed::reveal_dig(run.game(), player, shown)?;
        let purposes = (Purpose::SeparateRevealed, Purpose::ChooseRevealedPile);
        let chooser = Some(chooser);
        if let Some((_, other)) = piles(run, player, player, shown, chooser, purposes, rest)? {
            buried |= other.filter(|slot| run.state().object(slot).zone() == Zone::Graveyard);
        }
    }
    Ok(Outcome::acted_on(run.state(), buried))
}

/// "Reveal the top [look] cards of your library and separate them into two piles. An opponent
/// chooses one of those piles. Put a card from the chosen pile into your hand, then put all other
/// cards revealed this way on the bottom of your library in any order."
///
/// Every card is revealed first (see CR 701.20a), separated into two piles (CR 700.3a, CR 700.3d),
/// and one pile is chosen by `chooser`. The player then chooses one card from the chosen pile to
/// put into their hand (if that pile is non-empty), and all other revealed cards go on the bottom
/// of their library in any order (see CR 401.4). The outcome is the card put into the hand.
#[cold]
#[inline(never)]
pub(super) fn instruction_one_from_pile<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    chooser: Players,
    rest: LibraryRest,
) -> Result<Outcome<L>, Stop> {
    let mut taken = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let shown = super::top(run.state(), player, look);
        if shown.is_empty() {
            continue;
        }
        revealed::reveal_dig(run.game(), player, shown)?;
        let Some((chosen, _other)) = split_and_choose(
            run,
            player,
            player,
            shown,
            Some(chooser),
            (Purpose::SeparateRevealed, Purpose::ChooseRevealedPile),
        )?
        else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let mut to_bottom = shown;
        if !chosen.is_empty() {
            let picked = if game.state.each_token(chosen).count() == 1 {
                chosen.min(|slot| slot).expect("non-empty")
            } else {
                let prompt =
                    Prompt::new(Purpose::Look).places(prompt::Place::Hand, prompt::Place::Bottom);
                choices::pick(game, resolution, player, chosen, prompt)?
            };
            zones::move_all_by(
                game,
                player,
                Bitboard::single(picked),
                Zone::Hand,
                Reason::Effect,
            )?;
            to_bottom.remove(picked);
            taken.insert(picked);
        }
        let arrange =
            Prompt::new(Purpose::Arrange).places(prompt::Place::Bottom, prompt::Place::Bottom);
        super::put_rest(
            game,
            resolution,
            player,
            to_bottom,
            rest,
            (arrange, arrange),
        )?;
    }
    Ok(Outcome::acted_on(run.state(), taken))
}

/// "Choose an opponent. They look at the top [look] cards of your library and separate them into
/// a face-down pile and a face-up pile. Put one pile into your hand and the other into your
/// graveyard" (or onto the bottom of your library in any order). The player who separates is
/// chosen before anything is looked at, and only they learn the cards of the face-down pile. The
/// outcome is the cards of the pile chosen.
#[cold]
#[inline(never)]
pub(super) fn instruction_separated_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    separator: Players,
    rest: LibraryRest,
) -> Result<Outcome<L>, Stop> {
    let mut taken = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let Some(separator) = choices::choose_a_player(run, player, separator)? else {
            continue;
        };
        let looked = super::top(run.state(), player, look);
        zones::look_at(run.game(), separator, looked);
        let purposes = (Purpose::Separate, Purpose::ChoosePile);
        if let Some((chosen, _)) = piles(run, player, separator, looked, None, purposes, rest)? {
            taken |= chosen;
        }
    }
    Ok(Outcome::acted_on(run.state(), taken))
}

/// "Reveal the top [look] cards of your library. An opponent separates those cards into two
/// piles. Put one pile into your hand and the other into your graveyard" (or on the bottom of
/// your library in any order). The player whose library it is chooses which opponent after the
/// cards are revealed, and then chooses the pile. The outcome is the cards of the pile chosen.
#[cold]
#[inline(never)]
pub(super) fn instruction_opponent_separates<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    rest: LibraryRest,
) -> Result<Outcome<L>, Stop> {
    let mut taken = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let shown = super::top(run.state(), player, look);
        if shown.is_empty() {
            continue;
        }
        revealed::reveal_dig(run.game(), player, shown)?;
        let separator = choices::choose_a_player(run, player, Players::EachOpponent)?;
        let Some(separator) = separator else {
            continue;
        };
        let purposes = (Purpose::SeparateRevealed, Purpose::ChooseRevealedPile);
        if let Some((chosen, _)) = piles(run, player, separator, shown, None, purposes, rest)? {
            taken |= chosen;
        }
    }
    Ok(Outcome::acted_on(run.state(), taken))
}

/// "Exile the top [look] cards of your library in a face-down pile, then exile the top [look]
/// cards of your library in another face-down pile. Look at the cards in each pile, then turn a
/// pile of your choice face up. An opponent chooses one of those piles. Put that pile into your
/// hand and the other into your graveyard."
///
/// Only the player looks at the cards (see [CR 406.3]): "Cards “exiled face down” can't be
/// examined by any player except when instructions allow it." A library with fewer cards makes
/// a smaller second pile or an empty one (see CR 609.3), and either pile may be turned up or
/// chosen. Each card is linked to what is resolving, which is how the question's view finds the
/// pile the question is not about. The outcome is the cards of the pile put into the hand.
///
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
#[cold]
#[inline(never)]
pub(super) fn instruction_exiled<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    chooser: Players,
) -> Result<Outcome<L>, Stop> {
    let mut taken = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let first = super::top(run.state(), player, look);
        zones::look_at(run.game(), player, first);
        zones::exile_face_down_by(run.game(), player, first, Reason::Effect)?;
        let second = super::top(run.state(), player, look);
        zones::look_at(run.game(), player, second);
        zones::exile_face_down_by(run.game(), player, second, Reason::Effect)?;
        let exile = run.state().in_zone(Zone::Exile);
        let (first, second) = (first & exile, second & exile);
        let cards = first | second;
        if cards.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        if let Some(source) = resolution.needed_source() {
            linked::link_by(game, cards, source, resolution.text().0)?;
        }
        crate::interpret::note_guess_or_pile(run)?;
        let (game, resolution) = run.resolving();
        let count = u16::try_from(game.state.each_token(cards).count()).unwrap_or(u16::MAX);
        let turn = Prompt::new(Purpose::ExiledPiles)
            .part(Part::First)
            .count(count);
        let (up, down) = if choices::choose_pile(game, resolution, player, first, turn)? {
            (first, second)
        } else {
            (second, first)
        };
        let mut turning = up;
        while let Some(slot) = turning.min(|slot| slot) {
            turning.remove(slot);
            game.state.turn_face_up_in_exile(game.sink, player, slot);
        }
        // A static ability may count the cards in exile, and what follows reads permanents.
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        let Some(chooser) = choices::choose_a_player(run, player, chooser)? else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let choose = Prompt::new(Purpose::ExiledPiles)
            .part(Part::Second)
            .count(count);
        let (chosen, other) = if choices::choose_pile(game, resolution, chooser, down, choose)? {
            (down, up)
        } else {
            (up, down)
        };
        zones::move_all_by(game, player, chosen, Zone::Hand, Reason::Effect)?;
        zones::move_all_by(game, player, other, Zone::Graveyard, Reason::Effect)?;
        taken |= chosen;
    }
    Ok(Outcome::acted_on(run.state(), taken))
}

/// "[Separator] looks at the top [look] cards of your library and separates them into two
/// face-down piles. Exile one of those piles. Search the other pile for a card, put it into your
/// hand, then shuffle the rest of that pile into your library."
///
/// Only the separator learns the cards, and keeps knowing those exiled. The player whose library it
/// is picks a pile knowing only how many cards each has (see CR 700.3d: either may be empty). The
/// pile picked is exiled face down (see CR 406.3). The other is searched as a library is, so a card
/// that stops or narrows a search does so here; the library is shuffled even when that pile is
/// empty (see CR 701.24c). The outcome is the card put into the hand.
#[cold]
#[inline(never)]
pub(super) fn instruction_search_one_pile<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    separator: Players,
) -> Result<Outcome<L>, Stop> {
    let mut taken = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let Some(separator) = choices::choose_a_player(run, player, separator)? else {
            continue;
        };
        let looked = super::top(run.state(), player, look);
        zones::look_at(run.game(), separator, looked);
        let first = first_pile(run, separator, looked, Purpose::Separate, true)?;
        let second = looked & !first;
        // Whatever the player knew of where their cards lay, the piles were made out of sight.
        run.game().state.forget_library_cards(player, looked);
        let count = u16::try_from(run.state().each_token(looked).count()).unwrap_or(u16::MAX);
        let prompt = Prompt::new(Purpose::ChoosePile)
            .count(count)
            .places(prompt::Place::Exile, prompt::Place::Exile);
        let (game, resolution) = run.resolving();
        let (exiled, searched) = if choices::choose_pile(game, resolution, player, first, prompt)? {
            (first, second)
        } else {
            (second, first)
        };
        zones::exile_face_down_by(run.game(), player, exiled, Reason::Effect)?;
        let (game, resolution) = run.resolving();
        let found = crate::actions::search::search_pile(game, resolution, player, searched)?;
        zones::move_all_by(game, player, found, Zone::Hand, Reason::Effect)?;
        taken |= found;
        crate::actions::shuffle::shuffle(run.game(), player)?;
    }
    Ok(Outcome::acted_on(run.state(), taken))
}

/// "Look at the top [look] cards of your library. Exile any number of them in a face-down pile and
/// the rest in a face-up pile. [Chooser] chooses one of those piles. Put that pile into your hand."
///
/// The player picks the cards of the face-down pile as for [`instruction`], and either pile may be
/// empty (see CR 700.3d). Every player sees the cards of the face-up pile once it is exiled, and of
/// the other only how many there are (see CR 406.3). The cards are linked to what is resolving, as
/// [`instruction_exiled`] links them, until a pile is chosen. The pile that is not chosen stays in exile as it is. The
/// outcome is the cards of the pile put into the hand.
#[cold]
#[inline(never)]
pub(super) fn instruction_exiled_face_down<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    chooser: Players,
) -> Result<Outcome<L>, Stop> {
    let mut taken = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let looked = super::top(run.state(), player, look);
        if looked.is_empty() {
            continue;
        }
        zones::look_at(run.game(), player, looked);
        let down = first_pile(run, player, looked, Purpose::Separate, false)?;
        let up = looked & !down;
        zones::exile_face_down_by(run.game(), player, down, Reason::Effect)?;
        zones::move_all_by(run.game(), player, up, Zone::Exile, Reason::Effect)?;
        // A replacement effect may have put a card elsewhere, which is then in neither pile.
        let exile = run.state().in_zone(Zone::Exile);
        let (down, up) = (down & exile, up & exile);
        let (game, resolution) = run.resolving();
        let source = resolution.needed_source();
        if let Some(source) = source {
            linked::link_by(game, down | up, source, resolution.text().0)?;
        }
        // A static ability may count the cards in exile, and what follows reads permanents.
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        let Some(chooser) = choices::choose_a_player(run, player, chooser)? else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let choose = Prompt::new(Purpose::ExiledPiles)
            .part(Part::Second)
            .count(u16::try_from(game.state.each_token(down | up).count()).unwrap_or(u16::MAX));
        let chosen = if choices::choose_pile(game, resolution, chooser, down, choose)? {
            down
        } else {
            up
        };
        // Another such look by the same source must not find the pile that stays: only the question
        // reads the link.
        if let Some(source) = source {
            (game.state).forget_exiled_with((down | up) & !chosen, source);
        }
        zones::move_all_by(game, player, chosen, Zone::Hand, Reason::Effect)?;
        taken |= chosen;
    }
    Ok(Outcome::acted_on(run.state(), taken))
}

/// Has `separator` pick the cards of the first of two piles of `cards`, some of them, in a question
/// for `purpose`, without the other players learning which ([CR 700.3a]): "Each of the affected
/// objects must be put into exactly one of those piles, unless the effect specifies otherwise." The
/// rest are the second pile.
///
/// [CR 700.3a]: https://yawgatog.com/resources/magic-rules/#R7003a
fn first_pile<L: Layout>(
    run: &mut Run<'_, '_, L>,
    separator: Seat,
    cards: Bitboard<L::Slot>,
    purpose: Purpose,
    both_face_down: bool,
) -> Result<Bitboard<L::Slot>, Stop> {
    crate::interpret::note_guess_or_pile(run)?;
    let (game, resolution) = run.resolving();
    let count =
        |cards: Bitboard<L::Slot>| u16::try_from(cards.one_per_stack().count()).unwrap_or(u16::MAX);
    let mut prompt = Prompt::new(purpose).part(Part::First).count(count(cards));
    if both_face_down {
        prompt = prompt.places(prompt::Place::Exile, prompt::Place::Exile);
    }
    let mut first = Bitboard::EMPTY;
    while !(cards & !first).is_empty() {
        let left = cards & !first;
        let prompt = prompt.most(count(left));
        let Some(slot) = choices::hidden_pick(game, resolution, separator, left, prompt)? else {
            break;
        };
        first.insert(slot);
    }
    Ok(first)
}

/// Has `separator` separate `cards`, on top of `player`'s library, into two piles and `chooser`
/// (`player` where there is none) choose one, puts that pile into the player's hand and the other into their graveyard, and returns
/// the pile chosen and the other.
///
/// The separator picks the cards of the first pile, and the rest are the second
/// ([CR 700.3a]): "Each of the affected objects must be put into exactly one of those piles,
/// unless the effect specifies otherwise." Either pile may be empty ([CR 700.3d]): "A pile can
/// contain zero or more objects." The cards stay in the library until a pile is chosen (see
/// CR 700.3c). Where the first pile is face down ([`Purpose::Separate`]), the cards of the second
/// are revealed once the piles are made.
///
/// The choice of a pile is asked even when one is empty. With no cards nothing is asked.
///
/// [CR 700.3a]: https://yawgatog.com/resources/magic-rules/#R7003a
/// [CR 700.3d]: https://yawgatog.com/resources/magic-rules/#R7003d
fn split_and_choose<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    separator: Seat,
    cards: Bitboard<L::Slot>,
    chooser: Option<Players>,
    (separate, choose): (Purpose, Purpose),
) -> Result<Option<Piles<L>>, Stop> {
    if cards.is_empty() {
        return Ok(None);
    }
    let first = first_pile(run, separator, cards, separate, false)?;
    let count =
        |cards: Bitboard<L::Slot>| u16::try_from(cards.one_per_stack().count()).unwrap_or(u16::MAX);
    let game = run.game();
    let second = cards & !first;
    if separate == Purpose::Separate {
        revealed::reveal_dig(game, player, second)?;
    }
    let chooser = match chooser {
        Some(chooser) => choices::choose_a_player(run, player, chooser)?,
        None => Some(player),
    };
    let Some(chooser) = chooser else {
        return Ok(None);
    };
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(choose).count(count(cards));
    let pair = if choices::choose_pile(game, resolution, chooser, first, prompt)? {
        (first, second)
    } else {
        (second, first)
    };
    Ok(Some(pair))
}

fn piles<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    separator: Seat,
    cards: Bitboard<L::Slot>,
    chooser: Option<Players>,
    purposes: (Purpose, Purpose),
    rest: LibraryRest,
) -> Result<Option<Piles<L>>, Stop> {
    let Some((chosen, other)) = split_and_choose(run, player, separator, cards, chooser, purposes)?
    else {
        return Ok(None);
    };
    let (game, resolution) = run.resolving();
    zones::move_all_by(game, player, chosen, Zone::Hand, Reason::Effect)?;
    if matches!(rest, LibraryRest::Graveyard) {
        revealed::rest_to_graveyard(game, player, other)?;
    } else {
        let arrange =
            Prompt::new(Purpose::Arrange).places(prompt::Place::Bottom, prompt::Place::Bottom);
        super::put_rest(game, resolution, player, other, rest, (arrange, arrange))?;
    }
    Ok(Some((chosen, other)))
}

/// "Exile the top [down] cards of your library in a face-down pile, then exile the top [up] cards
/// of your library in a face-up pile. An opponent chooses one of those piles. Put that pile into
/// your graveyard. Look at the cards in the other pile", then run `then`
/// ([`vellum_card::ChoiceEffect::ExilePiles`]).
///
/// Neither side gets hidden previews of the face-down pile before the opponent chooses (see
/// CR 406.3: "Cards “exiled face down” can't be examined by any player except when instructions
/// allow it."). The controller chooses which opponent decides and the spell's instructions are
/// followed in order (see CR 608.2c, see CR 608.2d). Each exiled card is linked to what is
/// resolving so the prompt view can show both piles with their separate counts. After the opponent
/// chooses, the chosen pile moves to the graveyard, only the instructed player is allowed to look
/// at the remaining pile, and `then` runs with those remaining cards as its outcome.
#[cold]
#[inline(never)]
pub(crate) fn instruction_exile_piles<L: Layout>(
    run: &mut Run<'_, '_, L>,
    down: u8,
    up: u8,
) -> Result<Outcome<L>, Stop> {
    let player = run.you();
    let first = super::top(run.state(), player, u32::from(down));
    zones::exile_face_down_by(run.game(), player, first, Reason::Effect)?;
    let second = super::top(run.state(), player, u32::from(up));
    zones::move_all_by(run.game(), player, second, Zone::Exile, Reason::Effect)?;
    let exile = run.state().in_zone(Zone::Exile);
    let (first, second) = (first & exile, second & exile);
    let cards = first | second;
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    crate::interpret::note_guess_or_pile(run)?;
    let (game, resolution) = run.resolving();
    if let Some(source) = resolution.needed_source() {
        linked::link_by(game, cards, source, resolution.text().0)?;
    }
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let Some(chooser) = choices::choose_a_player(run, player, Players::EachOpponent)? else {
        return Ok(Outcome::NOTHING);
    };
    let count = u16::try_from(run.state().each_token(cards).count()).unwrap_or(u16::MAX);
    let (game, resolution) = run.resolving();
    let choose = Prompt::new(Purpose::ExiledPiles)
        .part(Part::Second)
        .count(count);
    let (chosen, other) = if choices::choose_pile(game, resolution, chooser, first, choose)? {
        (first, second)
    } else {
        (second, first)
    };
    zones::move_all_by(game, player, chosen, Zone::Graveyard, Reason::Effect)?;
    let viewers = vellum_kernel::PlayerSet::only(player);
    game.state.allow_exile_look(other, viewers)?;
    zones::look_at(game, player, other);
    Ok(Outcome::acted_on(run.state(), other))
}
