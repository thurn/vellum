//! [`ChoiceEffect::LookThenOffer`]: "Look at the top card of your library. If it's a [`first`]
//! card, you may put it onto the battlefield. If it's a [`second`] card, you may reveal it and
//! put it into your hand. Otherwise, you may put it into your graveyard."
//!
//! Implements: none. Uses the choices module and library helpers.

use vellum_card::{Filter, PutTo, prompt};

use crate::actions::reveal::reveal;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::Zone;
use crate::zones::library;

#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    first: Filter,
    second: Filter,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let Some(slot) = run.state().library_cards_from_top(you).next() else {
        return Ok(Outcome::NOTHING);
    };
    let card = Bitboard::single(slot);
    // Keep the inspected card private until revealed (see CR 400.2; see CR 701.20a).
    let (game, _) = run.resolving();
    game.state.look_and_record(game.sink, you, card);
    let mut moved = false;
    // Offer the top card for the battlefield under the first test (see CR 608.2c-d).
    if !run.scene().passing(card, first).is_empty() {
        let offer =
            Prompt::new(Purpose::May).places(prompt::Place::Battlefield, prompt::Place::None);
        let (game, resolution) = run.resolving();
        if choices::yes_no(game, resolution, you, offer, card)? {
            library::put_to(game, you, card, PutTo::Battlefield { tapped: false })?;
            moved = true;
        }
    }
    // Check whether the card is still in the library (see CR 400.7): if it moved (even to another
    // zone via replacement), neither later offer applies.
    if !run.state().in_zone(Zone::Library).contains(slot) {
        return Ok(if moved {
            Outcome::acted_on(run.state(), card)
        } else {
            Outcome::NOTHING
        });
    }
    // Second test: reveal and put into hand, otherwise offer the graveyard.
    if run.scene().passing(card, second).is_empty() {
        let offer =
            Prompt::new(Purpose::May).places(prompt::Place::Graveyard, prompt::Place::None);
        let (game, resolution) = run.resolving();
        if choices::yes_no(game, resolution, you, offer, card)? {
            library::put_to(game, you, card, PutTo::Graveyard)?;
            moved = true;
        }
    } else {
        let offer = Prompt::new(Purpose::May).places(prompt::Place::Hand, prompt::Place::None);
        let (game, resolution) = run.resolving();
        if choices::yes_no(game, resolution, you, offer, card)? {
            reveal(game, you, slot);
            library::put_to(game, you, card, PutTo::Hand { reveal: false })?;
            moved = true;
        }
    }
    Ok(if moved {
        Outcome::acted_on(run.state(), card)
    } else {
        Outcome::NOTHING
    })
}
