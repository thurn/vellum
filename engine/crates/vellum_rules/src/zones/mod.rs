//! Zones (see [CR 400](https://yawgatog.com/resources/magic-rules/#R400)): moving an object from
//! one to another, and looking at the cards of a hidden one.
//!
//! Implements: CR 110.2a, CR 400.2, CR 400.3, CR 400.4a

pub(crate) mod arrival;
mod attached;
pub mod attractions;
pub(crate) use attached::attach_to_each;
mod attacking;
pub(crate) mod blocking;
pub(crate) use attacking::{leave_noncreatures, sneak_entry};
pub(crate) mod command;
pub mod counters;
pub mod drawing;
pub mod emblems;
mod face_down;
pub(crate) mod kept_counters;
pub mod library;
mod noted_return;
pub(crate) use noted_return::return_noted;
pub mod outside;
pub(crate) mod piles;
pub(crate) mod proliferate;
pub(crate) mod stickers;
pub mod tokens;
mod watched_draws;

use vellum_card::{Objects, Players, PutOnto, Types};
use vellum_kernel::reference::{Cards, ZoneMark};

use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::{FaceIx, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Putter, Run};
use crate::layout::{Layout, Queue};
use crate::objects::linked;
use crate::replacement::event::{self, CountersIf, Entry, EntryChange, Reason, Wanted};
use crate::replacement::may_enter_attached_to;
use crate::resolution::Resolution;
use crate::stack;
use crate::state::{CounterKind, ObjectRef, State, Zone};
use crate::table::GameTable;
use crate::zone::Place;
use vellum_kernel::Attachment;
use vellum_kernel::memos::LinkKind;

pub use face_down::exile_face_down_by;

/// Moves an object to a zone, to the top of an ordered one. One that has changed zones since
/// does not move (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)): "An object
/// that moves from one zone to another becomes a new object with no memory of, or relation
/// to, its previous existence."
#[inline]
pub fn move_to<L: Layout>(
    game: &mut Game<'_, L>,
    object: ObjectRef<L>,
    to: Zone,
    reason: Reason,
) -> Result<(), Full> {
    if !game.state.is_current(object) {
        return Ok(());
    }
    event::move_one(game.state, game.table, game.sink, object.slot, to, reason)
}

/// [`move_to`] by `player`, who takes the object if it leaves a shared library or graveyard
/// and owns it from then on ([`Sink::taker`](event::Sink::taker)).
// Always inline: the move of every game of another format runs through here, and
// the test of the format must cost it no call.
#[inline(always)]
#[allow(clippy::inline_always)]
pub fn move_to_by<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    object: ObjectRef<L>,
    to: Zone,
    reason: Reason,
) -> Result<(), Full> {
    if !game.state.is_current(object) {
        return Ok(());
    }
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    event::move_one_by(s, t, sink, player, object.slot, to, reason)
}

/// Moves a set of objects to one zone simultaneously, each to its owner's
/// ([CR 400.3](https://yawgatog.com/resources/magic-rules/#R4003)): "If an object would go to
/// any library, graveyard, or hand other than its owner's, it goes to its owner's
/// corresponding zone."
#[inline]
pub fn move_all<L: Layout>(
    game: &mut Game<'_, L>,
    objects: Bitboard<L::Slot>,
    to: Zone,
    reason: Reason,
) -> Result<(), Full> {
    let entry = Entry::default();
    event::move_batch(
        game.state, game.table, game.sink, objects, to, reason, entry,
    )
}

/// [`move_all`] by `player`, who takes the objects that leave a shared library or graveyard and
/// owns them from then on ([`Sink::taker`](event::Sink::taker)).
// Always inline: the move of every game of another format runs through here, and
// the test of the format must cost it no call.
#[inline(always)]
#[allow(clippy::inline_always)]
pub fn move_all_by<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    objects: Bitboard<L::Slot>,
    to: Zone,
    reason: Reason,
) -> Result<(), Full> {
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    event::move_batch_by(s, t, sink, player, objects, to, reason, Entry::default())
}

/// `payer` exiles cards chosen for a cost together, and takes those that leave a shared
/// graveyard. A token does not represent a card
/// (see [CR 111.6]) and cannot enter the payment's checked set.
///
/// ```compile_fail,E0308
/// use vellum_kernel::reference::{Graveyard, Permanents};
/// use vellum_rules::{Game, zones::exile_cards_for_cost};
///
/// fn pay(game: &mut Game<'_>, tokens: Permanents) {
///     let payer = vellum_kernel::ids::Seat::P0;
///     let _ = exile_cards_for_cost::<Graveyard, _>(game, payer, tokens.slots());
/// }
/// ```
///
/// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
#[inline]
pub fn exile_cards_for_cost<Z: ZoneMark, L: Layout>(
    game: &mut Game<'_, L>,
    payer: Seat,
    cards: Cards<Z, L>,
) -> Result<(), Full> {
    move_all_by(game, payer, cards.slots(), Zone::Exile, Reason::Exile)
}

/// Puts a permanent card onto the battlefield under `controller`'s control, with the face up
/// that it enters with and any counters it enters with
/// ([CR 110.2a](https://yawgatog.com/resources/magic-rules/#R1102a)): "If an effect instructs
/// a player to put an object onto the battlefield, that object enters the battlefield under
/// that player's control unless the effect states otherwise."
pub fn put_onto_battlefield<L: Layout>(
    game: &mut Game<'_, L>,
    object: ObjectRef<L>,
    controller: Seat,
    face: FaceIx,
    counters: Option<(CounterKind, u8)>,
) -> Result<(), Full> {
    if !game.state.is_current(object) {
        return Ok(());
    }
    let entry = Entry {
        controller: Some(controller),
        face,
        counters: counters.map(|(kind, n)| (kind, n.into())),
        ..Entry::default()
    };
    let (objects, to) = (Bitboard::single(object.slot), Zone::Battlefield);
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    // A card that leaves a shared library or graveyard is taken by the player it enters under.
    event::move_batch_by(s, t, sink, controller, objects, to, Reason::Effect, entry)
}

/// [`Effect::ReturnToBattlefield`](vellum_card::Effect::ReturnToBattlefield): "Return
/// [cards] to the battlefield under their owners' control", from whatever zone each is in,
/// all at once, untapped and as new objects
/// (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)). The outcome is the
/// permanents they are.
///
/// An instant or sorcery card stays where it is
/// ([CR 400.4a](https://yawgatog.com/resources/magic-rules/#R4004a)): "If an instant or
/// sorcery card would enter the battlefield, it remains in its previous zone." A token that
/// left the battlefield has ceased to exist
/// (see [CR 111.7](https://yawgatog.com/resources/magic-rules/#R1117)), so nothing names it.
pub(crate) fn return_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
) -> Result<Outcome<L>, Full> {
    onto_battlefield(run, cards, Entry::default())
}

/// [`Effect::ReturnWithLandsTapped`](vellum_card::Effect::ReturnWithLandsTapped): return
/// `cards` to the battlefield under their owners' control simultaneously, with any entering land
/// entering tapped (see CR 400.7, see CR 614.1c).
pub(crate) fn return_with_lands_tapped_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
) -> Result<Outcome<L>, Full> {
    let entry = Entry {
        lands_tapped: true,
        ..Entry::default()
    };
    onto_battlefield(run, cards, entry)
}

/// Whether every object `objects` names passes `filter`.
#[cold]
#[inline(never)]
fn all_pass<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    filter: &'static vellum_card::Filter,
) -> bool {
    let scene = run.scene();
    let named = scene.objects(objects);
    scene.passing(named, *filter) == named
}

/// [`Effect::PutOntoBattlefield`](vellum_card::Effect::PutOntoBattlefield): "Return [objects]
/// to the battlefield under your control", from whatever zone each is in, all at once and as
/// new objects (see CR 400.7), under the control of the one player [`PutOnto::under`] names or
/// else of each one's owner
/// ([CR 110.2a](https://yawgatog.com/resources/magic-rules/#R1102a)): "If an effect
/// instructs a player to put an object onto the battlefield, that object enters the
/// battlefield under that player's control unless the effect states otherwise." An instant
/// or sorcery card stays where it is (CR 400.4a). The outcome is the permanents they are.
///
/// A linked instruction has each permanent remember the ability's source
/// ([`LinkKind::PutOntoBattlefieldWith`]), also once that source has left: Animate Dead's
/// "enchant creature put onto the battlefield with this Aura" and "that creature" read it.
///
/// With `host`, each card enters attached to a permanent that filter accepts, which the player
/// chooses before any moves ([`Effect::PutOntoAttached`](vellum_card::Effect::PutOntoAttached),
/// [`attached::entry`], or [`attached::several`] for more than one).
pub(crate) fn put_onto_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    onto: &PutOnto,
    host: Option<&'static vellum_card::Filter>,
) -> Result<Outcome<L>, Stop> {
    put_onto(run, onto, host, None)
}

/// [`put_onto_instruction`] whose counters of each kind are given only to a permanent that is what
/// `only` says of the kind ([`vellum_card::Bring::ReturnCountedByType`],
/// [`vellum_card::Bring::ReturnCountedByFilter`]).
pub(crate) fn put_onto<L: Layout>(
    run: &mut Run<'_, '_, L>,
    onto: &PutOnto,
    host: Option<&'static vellum_card::Filter>,
    only: Option<&dyn Fn(CounterKind) -> Wanted>,
) -> Result<Outcome<L>, Stop> {
    // "If that card is an enchantment card, it enters tapped and attacking": read of the card
    // where it is, before it moves.
    let unattacking;
    let onto = match onto.attacking_if {
        Some(filter) if !all_pass(run, onto.objects, filter) => {
            unattacking = PutOnto {
                tapped: false,
                attacking: None,
                ..*onto
            };
            &unattacking
        }
        _ => onto,
    };
    // A permanent has one controller: players that are not one player put nothing there,
    // which the card table refuses to say (`Malformed::Under`).
    let controller = match onto.under {
        // "Under an opponent's control": the one the controller chooses (see CR 608.2d).
        Some(Players::EachOpponent) => {
            let you = run.you();
            match crate::interpret::choices::choose_opponent(run, you, Players::EachOpponent)? {
                Some(opponent) => Some(opponent),
                None => return Ok(Outcome::NOTHING),
            }
        }
        Some(players) => match run.scene().players(players).sole() {
            Some(player) => Some(player),
            None => return Ok(Outcome::NOTHING),
        },
        None => None,
    };
    // Only an instruction that attacks or links uses its ability's source. A room of a dungeon
    // has none (see CR 309.4c), and a room that puts a card onto the battlefield, as the
    // Undercity's last room does, neither attacks nor links.
    let source = (onto.attacking.is_some() || onto.linked)
        .then(|| run.resolution().needed_source())
        .flatten();
    let arrival = onto.arrival();
    let counters = arrival::counters(run, arrival)?;
    // Attacking players: under the one player who puts them there, or else under the player
    // whose ability it is, who chooses what each attacks.
    let (entry, aimed) = match arrival.attacking {
        Some(how) if how.defenders().is_some() => {
            let defending = arrival::defending(run, how);
            let attacker = controller.unwrap_or_else(|| run.resolution().controller());
            let arriving = arrival::plan(run.game(), arrival, counters, attacker, defending)?;
            (arriving.entry, Some((arriving, attacker)))
        }
        _ => {
            let attacking = onto.attacking.and_then(|how| {
                // Under its owner's control, which for the card an ability puts onto the
                // battlefield from its owner's hand is the player who activated it.
                let source = source?;
                let s = run.state();
                let under = controller.or_else(|| s.object(source.slot).owner());
                attacking::target(s, how, source, under?)
            });
            let entry = Entry {
                attacking,
                ..arrival::entry(arrival, counters)
            };
            (entry, None)
        }
    };
    let counters_if = match only {
        Some(only) => Some(CountersIf::each(&entry, only)),
        None => onto.counters_if.map(CountersIf::all),
    };
    let mut entry = Entry {
        controller,
        changed: entry_change(run, onto.changed),
        counters_if,
        ..entry
    };
    let mut together = None;
    if let Some(host) = host {
        let cards = run.elsewhere_than(onto.objects, Zone::Battlefield);
        if let Some(card) = run.state().each_token(cards).sole() {
            match attached::entry(run, card, host, entry, Bitboard::EMPTY)? {
                Some(attached) => entry = attached,
                None => return Ok(Outcome::NOTHING),
            }
        } else {
            together = Some(attached::several(
                run,
                cards,
                host,
                entry,
                reason_to_put(run, onto.objects),
            )?);
        }
    }
    let outcome = match together {
        Some(outcome) => outcome,
        None => onto_battlefield(run, onto.objects, entry)?,
    };
    if let Some((arriving, attacker)) = &aimed {
        let (game, resolution) = run.resolving();
        arrival::aim(game, resolution, *attacker, outcome.objects, arriving)?;
    } else if entry.attacking.is_some() {
        attacking::leave_noncreatures(run.game(), outcome.objects)?;
    }
    if onto.linked {
        let link = LinkKind::PutOntoBattlefieldWith;
        if let Some(source) = source {
            linked::link(run.game(), outcome.objects, source, link)?;
        }
    }
    Ok(outcome)
}

/// What `changed` makes of each permanent the resolving ability puts onto the battlefield, with
/// the face that says it, or `None` when it changes nothing.
pub(crate) fn entry_change<L: Layout>(
    run: &Run<'_, '_, L>,
    changed: &'static [vellum_card::Modification],
) -> Option<EntryChange<L>> {
    if changed.is_empty() {
        return None;
    }
    let entry = &run.resolution().entry;
    Some(EntryChange {
        modifications: changed,
        card: entry.card(),
        face: entry.face(),
    })
}

/// Puts the objects `objects` names onto the battlefield from whatever zone each is in, all at
/// once, as `entry` says, but for instant and sorcery cards, which stay where they are
/// (CR 400.4a). The outcome is the permanents they are.
fn onto_battlefield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    entry: Entry<L>,
) -> Result<Outcome<L>, Full> {
    let reason = reason_to_put(run, objects);
    let objects = run.elsewhere_than(objects, Zone::Battlefield);
    cards_onto_battlefield(run, objects, reason, entry)
}

/// Why the cards `objects` names move onto the battlefield: a player picked them where the others
/// can't see, or an effect puts them there.
fn reason_to_put<L: Layout>(run: &Run<'_, '_, L>, objects: Objects) -> Reason {
    if matches!(objects, Objects::Those) && run.outcome_hidden() {
        Reason::HiddenPick
    } else {
        Reason::Effect
    }
}

/// [`return_instruction`] for the cards in `objects`, which a player chose in public.
pub(crate) fn return_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Full> {
    cards_onto_battlefield(run, objects, Reason::Effect, Entry::default())
}

/// Whether the card in `slot` is an instant or sorcery card, face up or down, which never enters the
/// battlefield.
pub(crate) fn is_instant_or_sorcery<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    // A split card off the stack has both halves' card types (see CR 709.4c).
    let types = s.copiable(slot).types(t);
    types.intersects(Types::INSTANT.union(Types::SORCERY))
        || crate::objects::face_down::hides_instant_or_sorcery(s, t, slot)
}

/// [`onto_battlefield`] for the cards in `objects`.
fn cards_onto_battlefield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Bitboard<L::Slot>,
    reason: Reason,
    entry: Entry<L>,
) -> Result<Outcome<L>, Full> {
    // "Under its owner's control" of a card in a shared zone, which has no owner, is under the
    // control of the player who performs the instruction.
    let taker = run.taker();
    let putter = run.putter();
    let table = run.game().table;
    let objects = objects.filter(|slot| !is_instant_or_sorcery(run.state(), table, slot));
    if objects.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    // See CR 608.2h: "the effect uses the object's last known information."
    run.remember(objects)?;
    let to = Zone::Battlefield;
    // A card that a player chose from a shared graveyard enters under that player's control,
    // as theirs (see CR 110.2a).
    let resolving = &run.resolution().entry;
    let put_by = if table.can(crate::table::Capability::ChecksEnteredWithAbility)
        && let (Some(source), Some(ability)) = (resolving.source(), resolving.ability())
    {
        Some(event::PutBy {
            cards: objects,
            source,
            card: resolving.card(),
            ability: ability.number(),
        })
    } else {
        None
    };
    let picks = core::mem::take(run.shared_picks());
    let game = run.game();
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    for (player, chosen) in picks {
        for &slot in s.in_game_order(table, chosen & objects)?.iter() {
            if !s.has_owner(slot) {
                s.claim(slot, player);
            }
        }
    }
    let outer = core::mem::replace(&mut sink.put_by, put_by);
    if putter == Putter::Owners {
        event::move_batch_by_owners(s, t, sink, taker, objects, to, reason, entry)?;
    } else {
        event::move_batch_by(s, t, sink, taker, objects, to, reason, entry)?;
    }
    sink.put_by = outer;
    Ok(run.now_in(objects, Zone::Battlefield))
}

/// `player` puts cards onto the battlefield, each under its owner's control, simultaneously,
/// as a search's "put it onto the battlefield" does. A card that leaves a shared library or
/// graveyard has no owner, and enters under `player`'s control and owned by them.
pub fn put_onto_battlefield_by<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let (to, reason) = (Zone::Battlefield, Reason::Effect);
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    event::move_batch_by(s, t, sink, player, cards, to, reason, Entry::default())
}

/// `player` puts each of `cards` onto the battlefield attached to the source of the resolving
/// ability, under `player`'s control (see CR 110.2a). A card that can't be attached to it, and
/// every card once the source has left the battlefield, stays where it is (see CR 303.4i).
#[cold]
#[inline(never)]
pub(crate) fn put_onto_battlefield_attached_to_source<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let Some(source) = resolution.source() else {
        return Ok(());
    };
    let object = game.state.object(source.slot);
    if !game.state.is_current(source)
        || object.zone() != Zone::Battlefield
        || object.is_phased_out()
    {
        return Ok(());
    }
    put_onto_battlefield_attached(game, player, cards, Attachment::Object(source.slot))
}

/// [`Effect::PutOntoAttachedToPlayer`](vellum_card::Effect::PutOntoAttachedToPlayer): "return
/// [cards] to the battlefield attached to [player]", with no target (see
/// [CR 303.4f](https://yawgatog.com/resources/magic-rules/#R3034f)): "If an Aura is entering the
/// battlefield under a player's control by any means other than by resolving as an Aura spell,
/// and the effect putting it onto the battlefield doesn't specify the object or player the Aura
/// will enchant, that player chooses what it will enchant as the Aura enters the battlefield."
/// This effect specifies the player. A player who is not there gets nothing, and the outcome is
/// the permanents they are.
#[cold]
#[inline(never)]
pub(crate) fn put_onto_attached_to_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
    player: Players,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let Some(host) = run.scene().players(player).in_seat_order().next() else {
        return Ok(Outcome::NOTHING);
    };
    let cards = run.scene().objects(cards);
    put_onto_battlefield_attached(run.game(), you, cards, Attachment::Player(host))?;
    Ok(Outcome::acted_on(run.state(), cards))
}

/// `player` puts each of `cards` onto the battlefield attached to `host`, under `player`'s
/// control (see CR 110.2a). An Aura that can't enchant `host` stays where it is (see CR 303.4i).
#[cold]
#[inline(never)]
pub(crate) fn put_onto_battlefield_attached<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    host: Attachment<L::Slot>,
) -> Result<(), Full> {
    for &slot in game.state.in_game_order(game.table, cards)?.iter() {
        let entry = Entry {
            attach: Some(host),
            controller: Some(player),
            ..Entry::default()
        };
        let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
        let (_, attaches) = may_enter_attached_to(s, t, sink, slot, entry, Some(host))?;
        if attaches {
            let (to, reason) = (Zone::Battlefield, Reason::Effect);
            let card = Bitboard::single(slot);
            event::move_batch_by(s, t, sink, player, card, to, reason, entry)?;
        }
    }
    Ok(())
}

/// `player` puts cards onto the battlefield tapped, each under its owner's control,
/// simultaneously: "Those cards enter tapped." A card that leaves a shared library or graveyard
/// has no owner, and enters under `player`'s control and owned by them.
pub fn put_onto_battlefield_tapped<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let entry = Entry {
        tapped: true,
        ..Entry::default()
    };
    let (to, reason) = (Zone::Battlefield, Reason::Effect);
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    event::move_batch_by(s, t, sink, player, cards, to, reason, entry)
}

/// Puts `cards` onto the battlefield under `player`'s control, whoever owns them, tapped where
/// `tapped` says so (see [CR 110.2a]): "that object enters the battlefield under that player's
/// control unless the effect states otherwise."
///
/// [CR 110.2a]: https://yawgatog.com/resources/magic-rules/#R1102a
pub(crate) fn put_onto_battlefield_under<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    tapped: bool,
) -> Result<(), Full> {
    if cards.is_empty() {
        return Ok(());
    }
    let entry = Entry {
        tapped,
        controller: Some(player),
        ..Entry::default()
    };
    let (to, reason) = (Zone::Battlefield, Reason::Effect);
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    event::move_batch_by(s, t, sink, player, cards, to, reason, entry)
}

/// [`put_onto_battlefield_under`], untapped and with as many counters as `counters` says, there as
/// the cards enter (see CR 122.6).
#[cold]
#[inline(never)]
pub(crate) fn put_onto_battlefield_under_with<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    counters: (CounterKind, L::Count),
) -> Result<(), Full> {
    if cards.is_empty() {
        return Ok(());
    }
    let entry = Entry {
        controller: Some(player),
        counters: (!counters.1.is_zero()).then_some(counters),
        ..Entry::default()
    };
    let (to, reason) = (Zone::Battlefield, Reason::Effect);
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    event::move_batch_by(s, t, sink, player, cards, to, reason, entry)
}

/// Puts `cards` onto the battlefield under `player`'s control, tapped where `tapped` says so,
/// with `count` counters of `kind`, there as they enter (see [CR 122.6]): "This refers to putting counters
/// on that object while it's on the battlefield and also to an object that's given counters as
/// it enters the battlefield."
///
/// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
#[cold]
#[inline(never)]
pub(crate) fn put_onto_battlefield_counted<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    kind: CounterKind,
    count: u8,
    tapped: bool,
) -> Result<(), Full> {
    let (to, reason) = (Zone::Battlefield, Reason::Effect);
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    let entry = Entry {
        tapped,
        counters: Some((kind, L::Count::from(count))),
        controller: Some(player),
        ..Entry::default()
    };
    event::move_batch_by(s, t, sink, player, cards, to, reason, entry)
}

/// `player` looks at the cards in `cards` and from then on knows them (architecture §13): a
/// library and a hand are hidden zones
/// ([CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002)), "zones in which not all
/// players can be expected to see the cards' faces."
#[inline]
pub fn look_at<L: Layout>(game: &mut Game<'_, L>, player: Seat, cards: Bitboard<L::Slot>) {
    game.state.look(game.sink, player, cards);
}

/// [`Effect::LookAt`](vellum_card::Effect::LookAt): "[Player] looks at [cards]" (CR 400.2):
/// [`vellum_kernel::State::look_and_record`], for each player. The outcome is the cards.
pub(crate) fn look_at_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    cards: Objects,
) -> Outcome<L> {
    let cards = run.scene().objects(cards);
    for player in run.in_turn_order(players) {
        let game = run.game();
        game.state.look_and_record(game.sink, player, cards);
    }
    run.keep_looked(cards);
    Outcome::acted_on(run.state(), cards)
}

/// [`Effect::ReturnToHand`](vellum_card::Effect::ReturnToHand): "Return [objects] to their
/// owners' hands." The outcome is the cards that are there, and that it was done though a
/// replacement effect put every one of them elsewhere ([`put_instruction`]).
pub(crate) fn return_to_hand_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    put_instruction(run, objects, Zone::Hand, Place::Top)
}

/// [`Effect::PutIntoGraveyard`](vellum_card::Effect::PutIntoGraveyard): "Put [objects] into
/// their owners' graveyards" (CR 400.3), each in the order the game lists them. The outcome
/// is the cards it moved, wherever a replacement effect put them: what the effect goes on
/// to say of "it" is said of the card, not of where it went.
pub(crate) fn put_into_graveyard_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let objects = run.elsewhere_than(objects, Zone::Graveyard);
    if objects.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(objects)?;
    // A spell among them leaves the stack without resolving, and one that is exiled
    // instead has moved already.
    let rest = stack::unstack(run.game(), objects, Zone::Graveyard)?;
    let mut moved = objects & !rest;
    let taker = run.taker();
    if !rest.is_empty() && (rest & !run.state().in_zone(Zone::Library)).is_empty() {
        let graveyard = moved | library_cards_into_graveyard(run, taker, rest)?;
        return Ok(Outcome::acted_on(run.state(), graveyard));
    }
    for &slot in run.in_game_order(rest)?.iter() {
        let object = run.state().object_ref(slot);
        let pile = run.with_piles(Bitboard::single(slot));
        let you = run.you();
        crate::actions::discard::caused_by(run.game(), you, |game| {
            move_to_by(game, taker, object, Zone::Graveyard, Reason::Effect)
        })?;
        if !run.state().is_current(object) {
            moved |= pile;
        }
    }
    let (you, (game, resolution)) = (run.you(), run.resolving());
    let ability = resolution.ability;
    crate::keywords::madness::remember_uncast(game.state, game.table, ability, you, moved)?;
    Ok(Outcome::acted_on(run.state(), moved))
}

/// Cards of libraries put into their owners' graveyards by one instruction, as one move
/// ([CR 400.3]): "If an object would go to any library, graveyard, or hand other than its
/// owner's, it goes to its owner's corresponding zone." A whole library revealed and then put
/// into a graveyard is one move, so the layers are brought up to date once rather than once a
/// card. A card in a library is no pile of merged cards. Returns the cards that moved,
/// wherever a replacement effect put them.
///
/// [CR 400.3]: https://yawgatog.com/resources/magic-rules/#R4003
#[cold]
#[inline(never)]
fn library_cards_into_graveyard<L: Layout>(
    run: &mut Run<'_, '_, L>,
    taker: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut before = L::Queue::<ObjectRef<L>, 128>::default();
    for &slot in run.in_game_order(cards)?.iter() {
        before.push(run.state().object_ref(slot))?;
    }
    move_all_by(run.game(), taker, cards, Zone::Graveyard, Reason::Effect)?;
    let s = run.state();
    Ok(before
        .iter()
        .filter(|&&card| !s.is_current(card))
        .map(|card| card.slot)
        .collect())
}

/// Moves cards that are in their owners' libraries already to `place` there, as a card just
/// revealed from the top of a library goes to its bottom, and says so to the other players. They
/// change no zone, so each stays the object it was, and they keep their order among themselves.
#[cold]
#[inline(never)]
fn put_within_library<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Bitboard<L::Slot>,
    place: Place,
) -> Result<(), Full> {
    let taker = run.taker();
    let cards = run.in_game_order(cards)?;
    let game = run.game();
    let mut put = |slot: L::Slot| {
        let object = game.state.object_ref(slot);
        let owner = game.state.object(slot).owner().unwrap_or(taker);
        library::put_into(game, owner, object, place)?;
        if place == Place::Bottom {
            game.sink.note(event::Event::TopOrBottom {
                player: owner,
                from_top: None,
            });
        }
        Ok(())
    };
    // Each card put on top, or at one place under it, goes above the one put there before it.
    if place == Place::Bottom {
        cards.iter().try_for_each(|&slot| put(slot))
    } else {
        cards.iter().rev().try_for_each(|&slot| put(slot))
    }
}

/// Puts the objects `objects` names into their owners' hands or libraries, at `place` in a
/// library (CR 400.3): the arm of [`return_to_hand_instruction`] and of
/// [`library::put_instruction`](crate::zones::library::put_instruction). A spell among them leaves
/// the stack without resolving. A card that is in its library already moves within it. The outcome
/// is the cards that are there.
pub(crate) fn put_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    to: Zone,
    place: Place,
) -> Result<Outcome<L>, Full> {
    let by_namer = matches!(objects, Objects::RevealedAsNamed) && run.state().shares_zones();
    let named = run.scene().objects(objects);
    let objects = run.elsewhere_than(objects, to);
    if to == Zone::Library && named != objects {
        put_within_library(run, named & !objects, place)?;
    }
    if objects.is_empty() {
        return Ok(if to == Zone::Library && !named.is_empty() {
            run.now_in(named, to)
        } else {
            Outcome::NOTHING
        });
    }
    run.remember(objects)?;
    let found = run.with_piles(objects) | named;
    // "Its owner's hand" of a card in a shared zone is the hand of the player who performs the
    // instruction, who takes it. For `RevealedAsNamed`, each card goes to the player who named it.
    let by_namer = by_namer.then(|| run.scene().revealed_as_named_by());
    let taker = run.taker();
    let before = run.tokens_in(found);
    let game = run.game();
    let rest = stack::unstack(game, objects, to)?;
    let (reason, entry) = (Reason::Effect, Entry::default());
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    if let Some(pairs) = by_namer {
        for (namer, slot) in pairs {
            if rest.contains(slot) {
                let one = std::iter::once(slot).collect();
                event::move_batch_to_by(s, t, sink, namer, one, to, place, reason, entry)?;
            }
        }
    } else {
        event::move_batch_to_by(s, t, sink, taker, rest, to, place, reason, entry)?;
    }
    // See CR 118.12: "If you do" asks whether the player started to do it, "regardless of what
    // events actually occurred", as for a commander that went to the command zone instead.
    let placed = run.now_in(found, to);
    Ok(Outcome {
        did: true,
        ..run.moved_from(placed, found, before)
    })
}
