//! Choosing what an Aura or Equipment card enters the battlefield attached to, where the effect
//! that puts it there says which permanents it may be
//! ([`Effect::PutOntoAttached`](vellum_card::Effect::PutOntoAttached)), and offering a card for
//! each of several permanents ([`ChoiceEffect::AttachToEach`](vellum_card::ChoiceEffect)).
//!
//! Implements: CR 301.5e

use vellum_card::{Filter, Objects, Prompt, Purpose, ZoneSet};
use vellum_kernel::Attachment;
use vellum_kernel::event::OwnEntry;
use vellum_kernel::memos::Inherited;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{Entry, Reason};
use crate::replacement::{Attaches, may_enter_as_copy, may_enter_attached};
use crate::state::Zone;

/// `entry` with what `card` enters attached to: a permanent `host` accepts
/// that the card, as it would exist on the battlefield, can legally enchant or equip. The player
/// who puts it there chooses among them as the effect is applied (see CR 608.2d) and may not
/// decline. Nothing is a target, so hexproof and shroud allow it.
///
/// `taken` are the hosts already chosen for cards that enter with this one. Such a host is not
/// interchangeable with an identical permanent, to which something else or nothing will be
/// attached, so each is offered.
///
/// `None` if the card doesn't enter: it is an Aura that can enchant none of them
/// (see CR 303.4i), which stays where it is. An Equipment enters all the same ([CR 301.5e]): "If
/// an effect attempts to put an Equipment that isn’t also an Aura (see rule 303.4i) onto the
/// battlefield attached to either an object it can’t legally equip or an object that is undefined,
/// the Equipment enters the battlefield unattached." So does a card that is neither.
///
/// [CR 301.5e]: https://yawgatog.com/resources/magic-rules/#R3015e
#[cold]
#[inline(never)]
pub(super) fn entry<L: Layout>(
    run: &mut Run<'_, '_, L>,
    card: L::Slot,
    host: &'static Filter,
    entry: Entry<L>,
    taken: Bitboard<L::Slot>,
) -> Result<Option<Entry<L>>, Stop> {
    let scene = run.scene();
    let named = scene.objects(Objects::All {
        zone: Zone::Battlefield,
        filter: *host,
    });
    // A card in a shared zone has no owner to enter under: it enters under the control of the
    // player who performs the instruction.
    let asked = if run.state().has_owner(card) {
        entry
    } else {
        Entry {
            controller: entry.controller.or(Some(run.taker())),
            ..entry
        }
    };
    let (game, resolution) = run.resolving();
    let (attaches, hosts) =
        may_enter_attached(game.state, game.table, game.sink, card, asked, named)?;
    let (purpose, hosts) = if !hosts.is_empty() {
        let purpose = if attaches == Attaches::Aura {
            Purpose::Enchant
        } else {
            Purpose::AttachTo
        };
        (purpose, hosts)
    } else if attaches == Attaches::Neither
        && !named.is_empty()
        && may_enter_as_copy(game.state, game.table, card, asked)
    {
        // A card that becomes an Aura only by copying as it enters keeps the host the effect
        // named so `prepare_move` can attach or drop it once the copy is known (see CR 303.4i).
        (Purpose::AttachTo, named)
    } else {
        return Ok((attaches != Attaches::Aura).then_some(entry));
    };
    let about = Bitboard::single(card);
    let player = resolution.entry.controller();
    let hosts = crate::engine::collapse(game.state, hosts & !taken) | (hosts & taken);
    let prompt = Prompt::new(purpose).most(1);
    let chosen = resolution.described_by(*host, |resolution| {
        choices::pick_prepared(game, resolution, player, hosts, prompt, about)
    })?;
    Ok(Some(Entry {
        attach: Some(Attachment::Object(chosen)),
        ..entry
    }))
}

/// Puts `cards` onto the battlefield as `entry` says, each attached to a permanent `host` accepts
/// that its player chooses for it ([`entry`]): "return any number of Aura cards from your
/// graveyard to the battlefield attached to creatures you control". The hosts are chosen for one
/// card after another, in the order the cards were picked, and only then do all the cards enter,
/// at once. So what one card would give its host, such as protection, is not there yet as the
/// others are attached. An Aura that can enchant nothing stays where it is. The outcome is the
/// permanents they are.
#[cold]
#[inline(never)]
pub(super) fn several<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Bitboard<L::Slot>,
    host: &'static Filter,
    entry: Entry<L>,
    reason: Reason,
) -> Result<Outcome<L>, Stop> {
    let (mut entering, mut taken) = (Bitboard::EMPTY, Bitboard::EMPTY);
    let mut own = Vec::new();
    for card in run.in_picked_order(cards)? {
        let Some(each) = self::entry(run, card, host, entry, taken)? else {
            continue;
        };
        if let Some(Attachment::Object(host)) = each.attach {
            taken.insert(host);
        }
        entering.insert(card);
        own.push(OwnEntry {
            token: card,
            face: each.face,
            inherited: Inherited::x(each.x),
            attach: each.attach,
            controller: None,
        });
    }
    run.game().sink.kinds = own;
    let entered = super::cards_onto_battlefield(run, entering, reason, entry);
    run.game().sink.kinds.clear();
    Ok(entered?)
}

/// "For each of those tokens, you may put an Aura card from your hand and/or graveyard onto the
/// battlefield attached to it" ([`ChoiceEffect::AttachToEach`](vellum_card::ChoiceEffect)). For
/// one recipient after another the ability's controller may choose one of their `filter` cards in
/// `from` that isn't chosen already and could be attached to it; a card that couldn't be is never
/// offered (see CR 303.4i). Then all the chosen cards enter at once, each attached to its
/// recipient (see CR 608.2f). The outcome is the permanents they are.
#[cold]
#[inline(never)]
pub(crate) fn attach_to_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    recipients: Objects,
    from: ZoneSet,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    // Each token of a stack is a recipient of its own.
    let hosts = super::tokens::split_each_host(run, recipients)?;
    let you = run.you();
    let (mut entering, mut taken) = (Bitboard::EMPTY, Bitboard::EMPTY);
    let mut own = Vec::new();
    for host in hosts {
        let held = [Zone::Hand, Zone::Graveyard, Zone::Exile]
            .into_iter()
            .filter(|&zone| from.contains(zone))
            .fold(Bitboard::EMPTY, |held, zone| {
                held | run.state().in_zone(zone)
            });
        // A card in a shared graveyard has no owner and is in "your graveyard" all the same.
        let yours = held.filter(|slot| {
            run.state().object(slot).owner() == Some(you) || !run.state().has_owner(slot)
        });
        let matching = run.scene().passing(yours & !taken, filter);
        let matching = run.in_game_order(matching)?;
        let (game, resolution) = run.resolving();
        let mut legal = Bitboard::EMPTY;
        for &card in matching.iter() {
            // The one who puts it there controls it, owned or not (see CR 110.2a).
            let entry = Entry {
                controller: Some(you),
                ..Entry::default()
            };
            let single = Bitboard::single(host);
            let (_, onto) =
                may_enter_attached(game.state, game.table, game.sink, card, entry, single)?;
            if !onto.is_empty() {
                legal.insert(card);
            }
        }
        if legal.is_empty() {
            continue;
        }
        let prompt = Prompt::new(Purpose::ChooseAttachment).most(1);
        let chosen = resolution.described_by(filter, |resolution| {
            choices::pick_or_end_about(game, resolution, you, legal, prompt, Bitboard::single(host))
        })?;
        let Some(card) = chosen else { continue };
        taken.insert(card);
        entering.insert(card);
        own.push(OwnEntry {
            token: card,
            face: Entry::<L>::default().face,
            inherited: Inherited::x(Entry::<L>::default().x),
            attach: Some(Attachment::Object(host)),
            controller: None,
        });
    }
    run.game().sink.kinds = own;
    let entry = Entry {
        controller: Some(you),
        ..Entry::default()
    };
    let entered = super::cards_onto_battlefield(run, entering, Reason::Effect, entry);
    run.game().sink.kinds.clear();
    Ok(entered?)
}
