//! Aura swap's exchange of an Aura on the battlefield with an Aura card in a hand
//! ([CR 702.65]).
//!
//! [CR 702.65]: https://yawgatog.com/resources/magic-rules/#R70265

use vellum_card::{KeywordEffect, Place, Prompt, Purpose};
use vellum_kernel::Attachment;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::{self, Entry, Reason};
use crate::replacement::{Attaches, has_nothing_to_enchant, may_enter_attached_to};
use crate::state::{Zone, ZoneKey};
use crate::zones;

const AURA: vellum_card::Filter = KeywordEffect::AURA_CARD;

/// [`KeywordEffect::AuraSwap`](vellum_card::KeywordEffect::AuraSwap) ([CR 702.65a]): "You may
/// exchange this permanent with an Aura card in your hand." What this permanent was attached to is
/// what the Aura card is then attached to (see [CR 701.12e]): "that card stops being attached to
/// that object and the other card becomes attached to that object."
///
/// "If either half of the exchange can’t be completed, the ability has no effect"
/// ([CR 702.65b]). So nobody is asked when this permanent has left the battlefield, is a token,
/// which is no card, or is owned by another player (see [CR 701.12d]): "they can exchange the cards
/// only if all the cards are owned by the same player". The player is offered only the Aura cards
/// that could enchant what this permanent is attached to, and is asked even with none, because the
/// other players can't tell. The controller of this permanent may have changed: what counts is that
/// the ability's controller owns it.
///
/// Both cards move in one event, and an ability that triggers on "one or more" sees it once. The
/// outcome is the Aura that entered.
///
/// [CR 701.12d]: https://yawgatog.com/resources/magic-rules/#R70112d
/// [CR 701.12e]: https://yawgatog.com/resources/magic-rules/#R70112e
/// [CR 702.65a]: https://yawgatog.com/resources/magic-rules/#R70265a
/// [CR 702.65b]: https://yawgatog.com/resources/magic-rules/#R70265b
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let source = run.resolution().entry.object();
    let s = run.state();
    let Some(this) = source.and_then(|source| s.permanent(source)) else {
        return Ok(Outcome::NOTHING);
    };
    let this = this.slot();
    let leaving = s.only_cards(Bitboard::single(this));
    if leaving.is_empty() || s.object(this).owner() != Some(you) {
        return Ok(Outcome::NOTHING);
    }
    let entry = Entry {
        controller: Some(you),
        attach: s.object(this).attachment(),
        ..Entry::default()
    };
    let hand = s.only_cards(s.zone(ZoneKey::Of(you, Zone::Hand)));
    let auras = run.scene().passing(hand, AURA);
    let candidates = able_to_take_its_place(run.game(), auras, entry)?;
    let (game, resolution) = run.resolving();
    let picked = resolution.described_by(AURA, |resolution| {
        let prompt = Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Battlefield, Place::None);
        choices::hidden_pick(game, resolution, you, candidates, prompt)
    })?;
    let Some(aura) = picked else {
        return Ok(Outcome::NOTHING);
    };
    run.remember(leaving)?;
    exchange(run.game(), you, leaving, Bitboard::single(aura), entry)?;
    Ok(run.now_in(Bitboard::single(aura), Zone::Battlefield))
}

/// Those of `auras` that could enter as `entry` says: attached to what it names, or with nothing
/// named, as of a permanent that an effect made no Aura, to something its player chooses (see
/// CR 303.4f).
fn able_to_take_its_place<L: Layout>(
    game: &Game<'_, L>,
    auras: Bitboard<L::Slot>,
    entry: Entry<L>,
) -> Result<Bitboard<L::Slot>, Full> {
    let (s, t, sink) = (&*game.state, game.table, &*game.sink);
    let mut able = Bitboard::EMPTY;
    for slot in auras.one_per_stack().sorted(|slot| slot) {
        let allowed = match entry.attach {
            Some(Attachment::Object(_) | Attachment::Player(_)) => {
                may_enter_attached_to(s, t, sink, slot, entry, entry.attach)?
                    == (Attaches::Aura, true)
            }
            None => !has_nothing_to_enchant(s, t, sink, slot, entry)?,
        };
        if allowed {
            able.insert(slot);
        }
    }
    Ok(able)
}

/// Returns `leaving` to its owner's hand and puts `aura` onto the battlefield as `entry` says, in
/// one event. The Aura on the battlefield leaves first, so that an ability of either card that
/// looks for the other finds only what was there before or after the exchange.
fn exchange<L: Layout>(
    game: &mut Game<'_, L>,
    you: Seat,
    leaving: Bitboard<L::Slot>,
    aura: Bitboard<L::Slot>,
    entry: Entry<L>,
) -> Result<(), Full> {
    zones::move_all_by(game, you, leaving, Zone::Hand, Reason::Effect)?;
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    let (to, reason) = (Zone::Battlefield, Reason::HiddenPick);
    event::move_batch_by(s, t, sink, you, aura, to, reason, entry)
}
