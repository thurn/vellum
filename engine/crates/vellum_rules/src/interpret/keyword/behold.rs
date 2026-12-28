//! Beholding as an instruction, as "you may behold a Dragon" asks as an ability resolves (see
//! CR 701.4a). Beholding as a cost is `casting::parts::behold`.

use vellum_card::{Filter, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Event;
use crate::state::{Zone, ZoneKey};

/// The objects the controller may behold: the cards in their hand and the permanents they
/// control that `quality` accepts, the ability's own source among them.
pub(in crate::interpret) fn candidates<L: Layout>(
    run: &Run<'_, '_, L>,
    quality: Filter,
) -> Bitboard<L::Slot> {
    let (state, you) = (run.state(), run.you());
    let permanents = state
        .in_zone(Zone::Battlefield)
        .filter(|slot| state.controller(slot) == you);
    let hand = state.only_cards(state.zone(ZoneKey::Of(you, Zone::Hand)));
    run.scene().passing(permanents | hand, quality)
}

/// [`KeywordEffect::Behold`](vellum_card::KeywordEffect::Behold): the controller picks one object,
/// and a card in their hand is revealed. A lone candidate is beheld without asking, and with none
/// nothing happens. "If you do" reads that something was beheld. Beholding does nothing to an
/// object, so "that land" after it still names what the instruction before acted on, as Elven
/// Passage's "put it onto the battlefield tapped ... You may behold an Elf. If you do, untap that
/// land." means.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    quality: Filter,
) -> Result<Outcome<L>, Stop> {
    let able = candidates(run, quality);
    if able.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let (game, resolution) = run.resolving();
    // The question names what is beheld: "Behold a Dragon."
    let slot = resolution.described_by(quality, |resolution| {
        let prompt = Prompt::new(Purpose::Behold).most(1);
        choices::pick_shown(game, resolution, you, able, prompt)
    })?;
    if game.state.object(slot).zone() == Zone::Hand {
        crate::actions::reveal::reveal(game, you, slot);
    } else if game.sink.records() {
        // Nothing happens to a permanent, so only this tells the other player which it was.
        game.sink.note(Event::PermanentAffected {
            object: game.state.object_ref(slot),
            controller: you,
            source_controller: you,
            impact: None,
        });
    }
    Ok(Outcome {
        did: true,
        ..run.outcome()
    })
}
