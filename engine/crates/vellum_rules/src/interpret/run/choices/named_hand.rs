//! "Choose a card name. Target opponent guesses whether a card with that name is in your hand."
//! ([`vellum_card::ChoiceEffect::NameCardOpponentGuessesInHand`]).
//!
//! Implements: none. Naming, revealing and drawing belong to other modules.

use vellum_card::{ChosenKind, Filter, Players, Prompt, Purpose};
use vellum_kernel::event::Event;

use crate::actions::reveal::reveal;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// The controller names a card (see CR 201.4), then `guesser` says whether a card with that name
/// is in the controller's hand, without seeing it. The controller may then reveal their hand
/// (see CR 701.20a), an empty one too, and draws a card if the guess was wrong. The outcome is
/// the cards drawn.
#[cold]
#[inline(never)]
pub(super) fn name_and_guess<L: Layout>(
    run: &mut Run<'_, '_, L>,
    guesser: Players,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let kind = ChosenKind::CardName;
    let (game, resolution) = run.resolving();
    let value = choices::catalog(game, resolution, you, kind, Bitboard::EMPTY)?;
    game.sink.note(Event::ValueChosen { player: you, value });
    run.remember_chosen(value);
    run.note_named(you, value);
    let Some(guesser) = run.one(guesser) else {
        return Ok(Outcome::NOTHING);
    };
    crate::interpret::note_guess_or_pile(run)?;
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::GuessCardInHand).most(value.number());
    let yes = choices::yes_no(game, resolution, guesser, prompt, Bitboard::EMPTY)?;
    let hand = run
        .state()
        .only_cards(run.state().zone(ZoneKey::Of(you, Zone::Hand)));
    let held = !run.scene().passing(hand, Filter::Chosen(kind)).is_empty();
    let wrong = yes != held;
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::MayRevealHand).most(u16::from(wrong));
    if !choices::yes_no(game, resolution, you, prompt, hand)? {
        return Ok(Outcome::NOTHING);
    }
    for slot in run.state().unstacked(hand).sorted(|slot| slot) {
        reveal(run.game(), you, slot);
    }
    if wrong {
        Ok(crate::zones::drawing::instruction(
            run,
            Players::You,
            vellum_card::Amount::Fixed(1),
        )?)
    } else {
        Ok(Outcome::NOTHING)
    }
}
