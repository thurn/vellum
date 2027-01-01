//! Playing a land: the special action and the questions a land asks as it enters.
//!
//! Implements: CR 116.2a, CR 116.3, CR 305.1, CR 702.187c

use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::{
    self,
    event::{self, Entry, EntryChange, Reason, Sink},
};
use crate::state::{Pending, RuleKind, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_card::{FaceIx, Filter, Governed};

mod entry_questions;
pub(crate) mod face;
pub(crate) mod library_top;
mod limit;

use entry_questions::choose_or_enter;
pub(crate) use entry_questions::{
    Asked, answer_choosing, answer_paying, ask_counters_or_enter, choosing_page, copying_decision,
    enter_as, enter_or_choose, paying_decision,
};

pub(crate) use face::accepts as accepts_land;
use face::{accepts, land_face, land_faces, own_permission};

/// Plays a land: a special action that puts it onto the battlefield. A land that enters
/// tapped unless its controller pays life asks them first, and one that chooses a value or a card
/// to copy as it enters asks them for it.
///
/// [CR 305.1](https://yawgatog.com/resources/magic-rules/#R3051): "Playing a land is a
/// special action; it doesn't use the stack (see rule 116). Rather, the player simply puts the
/// land onto the battlefield."
///
/// [CR 116.3](https://yawgatog.com/resources/magic-rules/#R1163): "If a player takes a special
/// action, that player receives priority afterward."
///
/// See [CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194): "If a cost or effect allows
/// a player to pay an amount of life greater than 0, the player may do so only if their life
/// total is greater than or equal to the amount of the payment."
///
/// The land is in its owner's hand, which an effect may let another player play it from
/// ([`super::opponents_lands`]), in exile under a permission to play it
/// ([`permitted_lands`], [`super::exiled::lands`]), which one for a single card each turn uses up
/// ([`super::exiled::use_for_land`]), outside the game under such a permission or a permanent's
/// ([`super::graveyard::outside`]), in a graveyard or on top of a library under a
/// rule change ([`rule_lands`]), or in a graveyard under its own permission
/// ([`self_permitted_lands`]) or a permanent's, which it uses as it enters
/// ([`use_permanents_permission`]).
pub(crate) fn play_land<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    face: Option<FaceIx>,
) -> Result<(), Full> {
    let face = (face.or_else(|| land_face(s, t, slot))).expect("a land face");
    debug_assert!(matches!(
        s.object(slot).zone(),
        Zone::Hand | Zone::Exile | Zone::Graveyard | Zone::Library | Zone::Outside
    ));
    if cfg!(debug_assertions)
        && s.object(slot).zone() == Zone::Graveyard
        && let Some(ability) = own_permission(s, t, player, slot, face)
    {
        crate::coverage::hit(ability);
    }
    let used_once_each_turn = t.can(Capability::ReadsExilers)
        && s.object(slot).zone() == Zone::Exile
        && !permitted_lands(s, t, player).contains(slot)
        && super::exiled::use_once_each_turn(s, t, player, slot, None)?;
    if matches!(
        s.object(slot).zone(),
        Zone::Exile | Zone::Graveyard | Zone::Library
    ) {
        if s.object(slot).zone() == Zone::Library {
            library_top::use_for(s, t, player, slot, face)?;
        }
        crate::stack::trigger::played_under(s, t, slot, |s| {
            limit::relied_on(s, t, player, slot).map(|permission| permission.source)
        });
        limit::use_up(s, t, player, slot);
    } else if s.object(slot).zone() == Zone::Outside {
        if permitted_lands(s, t, player).contains(slot) {
            limit::use_up(s, t, player, slot);
            s.admit_offered(t, slot);
            s.withdraw_offered()?;
        } else {
            // The other cards lose their objects before the next priority.
            super::graveyard::outside::use_permission(s, t, player, slot, face)?;
            s.admit_offered(t, slot);
        }
    }
    s.count_land_played(player);
    if !used_once_each_turn
        && t.can(Capability::CastsExiled)
        && s.object(slot).zone() == Zone::Exile
    {
        super::exiled::use_for_land(s, t, player, slot)?;
    }
    if t.can_either(Capability::PlayedFromElsewhere, Capability::PlayedFromExile) {
        super::note_played(s, t, player, slot, s.object(slot).zone())?;
    }
    crate::stack::trigger::played_exiled_with(s, t, player, slot)?;
    s.give_priority(player);
    let entry = Entry {
        face,
        controller: Some(player),
        ..Entry::default()
    };
    match life_to_ask(s, t, player, slot, entry)? {
        // "As this land enters, choose a basic land type. Then you may pay 2 life."
        Some(_) if t.can(Capability::ChoosesAsEnters) && chooses_only(s, t, slot, entry)? => {
            choose_or_enter(s, t, sink, slot, Asked::new(face))
        }
        Some(life) => {
            s.ask(Pending::EnterPayingLife {
                slot,
                face,
                life,
                chosen: None,
            });
            Ok(())
        }
        None => enter_or_choose(s, t, sink, slot, Asked::new(face)),
    }
}

/// The life `player` is asked to pay for the land in `slot` so that it doesn't enter tapped, if
/// it has such an ability and they have that much life (see CR 119.4).
fn life_to_ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<Option<u8>, Full> {
    Ok(replacement::life_to_enter(s, t, slot, entry)?
        .filter(|&life| crate::game::life::can_pay(s, t, player, life)))
}

/// Whether the land in `slot` chooses a value as it enters and has no cost to enter, so that
/// the value is the first thing it asks for. Out of line: only a game with a card that chooses
/// as it enters comes here.
#[cold]
#[inline(never)]
fn chooses_only<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<bool, Full> {
    Ok(
        replacement::chosen_to_enter(s, t, slot, entry, None)?.is_some()
            && replacement::cost_to_enter(s, t, slot, entry, None)?.is_none(),
    )
}

/// Uses the permission of a permanent that the land being played in `slot` with its face `face`
/// relies on, if it is in a graveyard and its player chose that permission
/// ([`super::graveyard::ask_which`]), or neither a rule change nor the card itself lets the active
/// player play that face from there, and says what the land enters changed to under it. The land's questions come first, so
/// that what they find out is still known as the land enters.
fn use_permanents_permission<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: FaceIx,
) -> Result<Option<EntryChange<L>>, Full> {
    let player = land_player(s, slot);
    if t.can(Capability::CastsFromGraveyard) && s.object(slot).zone() == Zone::Graveyard {
        let chosen = s.take_land_permission();
        if chosen.is_some()
            || !rule_lands(s, t, player, Some(face)).contains(slot)
                && own_permission(s, t, player, slot, face).is_none()
        {
            return super::graveyard::play_land(s, t, player, slot, chosen);
        }
    }
    Ok(None)
}

/// Puts the land being played into its owner's graveyard instead of onto the battlefield: its
/// cost to enter was not paid, so it never enters.
fn decline<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    face: FaceIx,
) -> Result<(), Full> {
    if s.object(slot).zone() == Zone::Graveyard {
        // It was played, though it never enters.
        use_permanents_permission(s, t, slot, face)?;
        return Ok(());
    }
    event::move_batch(
        s,
        t,
        sink,
        Bitboard::single(slot),
        Zone::Graveyard,
        Reason::Effect,
        Entry::default(),
    )
}

/// How the land being played in `slot` with its face `face` enters, before its replacements
/// apply.
fn played<L: Layout>(s: &State<L>, slot: L::Slot, face: FaceIx) -> Entry<L> {
    Entry {
        face,
        controller: Some(land_player(s, slot)),
        played_by: Some(land_player(s, slot)),
        tapped: enters_tapped_as_played(s, slot),
        ..Entry::default()
    }
}

/// Whether the permission the active player plays the card in `slot` under says "each land
/// played this way enters tapped" (see CR 614.1c).
fn enters_tapped_as_played<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    let player = land_player(s, slot);
    s.cast_permissions().any(|p| {
        p.terms.lands_tapped()
            && p.terms.player == player
            && p.card.slot == slot
            && s.is_current(p.card)
    })
}

/// The player who plays the land in `slot`, who is the active player (see CR 305.3). Where teams
/// share their turns it is the active player who owns the card, and the primary player for a card that
/// none of them owns.
pub(crate) fn land_player<L: Layout>(s: &State<L>, slot: L::Slot) -> Seat {
    let owner = s.object(slot).owner().filter(|_| s.shares_turns());
    (owner.filter(|&owner| s.is_active(owner))).unwrap_or(s.turn().active())
}

/// Moves the land being played from the zone it is in onto the battlefield, under the control
/// of the player playing it, who is the active player
/// (see [CR 305.3](https://yawgatog.com/resources/magic-rules/#R3053): "A player can’t play a land,
/// for any reason, if it isn't their turn.") and need not be its owner when a permission lets
/// them play it from exile. In a shared-deck game, a land played from the shared graveyard
/// gains that player as its owner. A land with an entry cost has been paid for by now.
pub(crate) fn enter_played<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    asked: Asked<L>,
) -> Result<(), Full> {
    let entry = Entry {
        pay_life: Some(asked.pay_life),
        cost_paid: true,
        ..played(s, slot, asked.face)
    };
    move_played(s, t, sink, slot, entry)
}

/// [`enter_played`] for a land that was asked nothing before it moves, other than whether it
/// pays life: the move asks the rest, its cost to enter included.
#[cold]
#[inline(never)]
pub(crate) fn enter_asking<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    (face, pay_life): (FaceIx, bool),
) -> Result<(), Full> {
    let entry = Entry {
        pay_life: Some(pay_life),
        ..played(s, slot, face)
    };
    move_played(s, t, sink, slot, entry)
}

/// The move of the land being played in `slot`, entering as `entry` says.
fn move_played<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    mut entry: Entry<L>,
) -> Result<(), Full> {
    let player = land_player(s, slot);
    let objects = Bitboard::single(slot);
    entry.changed = use_permanents_permission(s, t, slot, entry.face)?;
    if s.object(slot).owner() == Some(player) {
        entry.controller = None;
        event::put_batch(s, t, sink, player, objects, Reason::Play, entry)
    } else {
        event::move_batch_by(
            s,
            t,
            sink,
            player,
            objects,
            Zone::Battlefield,
            Reason::Play,
            entry,
        )
    }
}

/// The land cards in exile, or elsewhere but in a hand, that `player` may play now under a permission
/// to play them
/// ([CR 116.2a](https://yawgatog.com/resources/magic-rules/#R1162a)): "To play a land, a
/// player puts that land onto the battlefield from the zone it was in (usually that player's
/// hand)." Only a permission that says "play" counts: "cast" never plays a land
/// (see [CR 305.9](https://yawgatog.com/resources/magic-rules/#R3059): "If an object is both a
/// land and another card type, it can be played only as a land. It can't be cast as a
/// spell."). The caller has found that `player` may play a land now. Out of line: only a game
/// with a casting permission comes here.
#[cold]
#[inline(never)]
pub(crate) fn permitted_lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let mut lands = Bitboard::EMPTY;
    for p in s.cast_permissions() {
        if limit::lets_play(s, t, player, &p)
            && s.is_current(p.card)
            && matches!(
                s.object(p.card.slot).zone(),
                Zone::Exile | Zone::Outside | Zone::Graveyard | Zone::Library
            )
            && land_face(s, t, p.card.slot).is_some()
            && !crate::continuous::rule_change::prohibits_land_from_zone(
                s,
                t,
                p.card.slot,
                s.object(p.card.slot).zone(),
                player,
            )
        {
            lands.insert(p.card.slot);
        }
    }
    lands
}

/// The land cards `player` may play under a rule change that lets them play lands from
/// another zone ([CR 116.2a]): "To play a land, a player puts that land onto the battlefield
/// from the zone it was in (usually that player's hand)." Each rule names its zone: their
/// graveyard's land cards, or the top card of their library if it is a land ("You may play
/// lands from the top of your library"), and may accept only some of them ("You may play
/// historic lands"). With `face`, those that they may play with that face; otherwise with any
/// face that is a land. Short-circuits in one bitwise AND when no such rule
/// is in force for `player`. Out of line: only a game with such a rule comes here.
///
/// [CR 116.2a]: https://yawgatog.com/resources/magic-rules/#R1162a
#[cold]
#[inline(never)]
pub(crate) fn rule_lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: Option<FaceIx>,
) -> Bitboard<L::Slot> {
    let in_force =
        crate::continuous::rule_change::permissions(s, t, player, RuleKind::PlayLandsFrom);
    let mut lands = Bitboard::EMPTY;
    for zone in [Zone::Graveyard, Zone::Library] {
        // The lands each rule in force for this zone accepts.
        let accepted = || {
            in_force.iter().filter_map(|id| {
                let what = t.rule(id).what;
                let (from, lands) = if let Governed::PlayMatchingLandsFrom { zone, lands } = what {
                    (zone, lands)
                } else if let Governed::PlayLandsFrom(zone) = what {
                    (zone, Filter::Any)
                } else {
                    unreachable!("a rule of kind PlayLandsFrom")
                };
                (from == zone).then_some(lands)
            })
        };
        if accepted().next().is_none() {
            continue;
        }
        let cards = if zone == Zone::Library {
            s.library_cards_from_top(player).take(1).collect()
        } else {
            rule_change::graveyard_to_play(s, t, player)
        };
        lands |= cards.filter(|slot| {
            (land_faces(s, t, slot).into_iter().flatten())
                .filter(|&ix| face.is_none_or(|face| face == ix))
                .any(|ix| accepted().any(|lands| accepts(s, t, player, slot, ix, lands)))
                && !crate::continuous::rule_change::prohibits_land_from_zone(
                    s, t, slot, zone, player,
                )
        });
    }
    lands
}

/// The land cards in `player`'s graveyard that a permission of their own lets them play from
/// there ([`vellum_card::Ability::play_self_from`]), as mayhem without a cost does ([CR 702.187c]):
/// "“Mayhem” without a cost means “You may play this card from your graveyard if you discarded
/// it this turn.”" So may those that a permanent lets them play a land from among, as a card of one
/// permanent type. The permission's condition is read for `player`, so in a game whose players
/// share a graveyard only the one who discarded the card may play it. Out of line: only a game
/// with a card that changes land plays comes here.
///
/// [CR 702.187c]: https://yawgatog.com/resources/magic-rules/#R702187c
#[cold]
#[inline(never)]
pub(crate) fn self_permitted_lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let by_permanent = if t.can(Capability::CastsFromGraveyard) {
        super::graveyard::lands(s, t, player)
    } else {
        Bitboard::EMPTY
    };
    by_permanent
        | rule_change::graveyard_to_play(s, t, player).filter(|slot| {
            (land_faces(s, t, slot).into_iter().flatten())
                .any(|face| own_permission(s, t, player, slot, face).is_some())
                && !crate::continuous::rule_change::prohibits_land_from_zone(
                    s,
                    t,
                    slot,
                    Zone::Graveyard,
                    player,
                )
        })
}

/// The land cards of `cards` that `player` may play as a resolving effect lets them, as
/// "you may play the exiled card" does ([`vellum_card::CastFace::Played`]): none unless it is
/// their turn and they have a land play left (see [CR 305.2]): "A player can normally play one
/// land during their turn; however, continuous effects may increase this number." (see
/// [CR 305.3]): "A player can't play a land, for any reason, if it isn't their turn." The
/// effect sets aside only the main-phase and empty-stack timing. Out of line: only a game
/// with such an effect comes here.
///
/// [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
/// [CR 305.3]: https://yawgatog.com/resources/magic-rules/#R3053
#[cold]
#[inline(never)]
pub(crate) fn playable_during_resolution<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    player: Seat,
) -> Bitboard<L::Slot> {
    if !s.is_active(player) || crate::continuous::land_plays::land_plays_left(s, t, player) == 0 {
        return Bitboard::EMPTY;
    }
    cards.filter(|slot| {
        let zone = s.object(slot).zone();
        land_face(s, t, slot).is_some()
            && !crate::continuous::rule_change::prohibits_land_from_zone(s, t, slot, zone, player)
    })
}

/// `player` plays the land in `slot`, with its face `face` or with the first that is a land, while an effect resolves ([`playable_during_resolution`]
/// found it playable): it counts as their land play, and it is put onto the battlefield as a
/// land they play from their hand is ([CR 305.1]), without giving anyone priority. A land
/// that enters tapped unless its controller pays life asks them first, in the resolution.
///
/// [CR 305.1]: https://yawgatog.com/resources/magic-rules/#R3051
#[cold]
#[inline(never)]
pub(crate) fn play_during_resolution<L: Layout>(
    game: &mut crate::game::Game<'_, L>,
    resolution: &mut crate::resolution::Resolution<'_, L>,
    player: Seat,
    slot: L::Slot,
    face: Option<FaceIx>,
) -> Result<(), crate::card::Stop> {
    let (s, t) = (&*game.state, game.table);
    let face = (face.or_else(|| land_face(s, t, slot))).expect("a land face");
    let mut entry = Entry {
        face,
        controller: Some(player),
        ..Entry::default()
    };
    if let Some(life) = replacement::life_to_enter(s, t, slot, entry)?
        && crate::game::life::can_pay(s, t, player, life)
    {
        let pay = crate::card::Prompt::new(crate::card::Purpose::PayLife).count(u16::from(life));
        let about = Bitboard::single(slot);
        entry.pay_life = Some(crate::interpret::choices::yes_no(
            game, resolution, player, pay, about,
        )?);
    }
    game.state.count_land_played(player);
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    if t.can_either(Capability::PlayedFromElsewhere, Capability::PlayedFromExile) {
        super::note_played(s, t, player, slot, s.object(slot).zone())?;
    }
    crate::stack::trigger::played_exiled_with(s, t, player, slot)?;
    crate::stack::trigger::played_under(s, t, slot, |_| Some(resolution.entry.card()));
    let objects = Bitboard::single(slot);
    if s.object(slot).owner() == Some(player) {
        entry.controller = None;
        event::put_batch(s, t, sink, player, objects, Reason::Play, entry)?;
    } else {
        let (to, reason) = (Zone::Battlefield, Reason::Play);
        event::move_batch_by(s, t, sink, player, objects, to, reason, entry)?;
    }
    Ok(())
}
