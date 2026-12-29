//! Cipher ([CR 702.99]): encoding the card of a resolving spell on a creature.
//!
//! The exiled card remembers the creature ([`Memo::EncodedOn`](vellum_kernel::memos::Memo::EncodedOn)).
//! The ability the creature has for it is in [`vellum_card::designations::CIPHER`]; layer 6
//! grants it to the host at the encode timestamp (`continuous::layers::stored`), and granted
//! trigger matching finds it as the creature deals combat damage (`stack::trigger`).
//!
//! [CR 702.99]: https://yawgatog.com/resources/magic-rules/#R70299

use vellum_card::{Prompt, Purpose, Types};
use vellum_kernel::memos::LinkKind;

use crate::actions::exile;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::objects::linked;
use crate::state::Zone;

/// [`KeywordEffect::Cipher`](vellum_card::KeywordEffect::Cipher) ([CR 702.99a]): "If this spell is
/// represented by a card, you may exile this card encoded on a creature you control". A copy of a
/// spell and a cast copy of a card are no cards, so nothing is asked for one, nor of a player who
/// controls no creature.
///
/// The creature is chosen as the spell resolves and is no target. The card goes from the stack
/// straight to exile, and is encoded on the creature only if it reached exile. The outcome is the
/// card, if it was exiled.
///
/// [CR 702.99a]: https://yawgatog.com/resources/magic-rules/#R70299a
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    let player = resolution.entry.controller();
    let Some(spell) = (resolution.entry.spell()).filter(|&spell| game.state.is_current(spell))
    else {
        return Ok(Outcome::NOTHING);
    };
    let card = game.state.only_cards(Bitboard::single(spell.slot));
    if card.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let (s, t) = (&*game.state, game.table);
    let creatures = s
        .permanents()
        .slots()
        .filter(|slot| s.controller(slot) == player && s.types(t, slot).contains(Types::CREATURE));
    if creatures.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let prompt = Prompt::new(Purpose::EncodeCreature).most(1);
    let Some(host) = choices::pick_or_end_about(game, resolution, player, creatures, prompt, card)?
    else {
        return Ok(Outcome::NOTHING);
    };
    let host = game.state.object_ref(host);
    exile::exile(game, player, card)?;
    let exiled = card & game.state.in_zone(Zone::Exile);
    linked::link(game, exiled, host, LinkKind::EncodedOn)?;
    Ok(run.now_exiled(exiled)?)
}

/// [`KeywordEffect::ExileAndGrantCombatCast`](vellum_card::KeywordEffect::ExileAndGrantCombatCast):
/// exiles `cards`, and if a card is exiled this way, links each exiled card to each permanent in
/// `host` still on the battlefield so layer 6 grants that permanent the combat-damage copy-and-cast
/// trigger (see CR 607.2a).
#[cold]
#[inline(never)]
pub(super) fn exile_and_grant_combat_cast<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: vellum_card::Objects,
    host: vellum_card::Objects,
) -> Result<Outcome<L>, Stop> {
    let targets = run.scene().objects(cards);
    if targets.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let hosts = run.scene().objects(host);
    let (game, resolution) = run.resolving();
    let player = resolution.entry.controller();
    exile::exile(game, player, targets)?;
    let exiled = targets & game.state.in_zone(Zone::Exile);
    if !exiled.is_empty() {
        let mut left = hosts;
        while let Some(slot) = left.min(|slot| slot) {
            left.remove(slot);
            if game.state.object(slot).zone() == Zone::Battlefield {
                let host_ref = game.state.object_ref(slot);
                linked::link(game, exiled, host_ref, LinkKind::ExiledCombatCast)?;
            }
        }
    }
    Ok(run.now_exiled(exiled)?)
}
