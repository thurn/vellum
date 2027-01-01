//! Turn-start checkpoints in saves (architecture §14): the board as each turn begins, in the
//! rules' terms (each zone's cards by name, life, tapped, counters, attachments), so a replay
//! can check itself against the record and, where it can no longer go on, rebuild the game from
//! the latest turn start before it.
//!
//! A checkpoint is taken as the upkeep begins, once the untap step is over: the first place
//! the session sees a turn. A rebuild puts the board back as it stood just before the turn
//! began and begins the turn, so the untap step and what the turn's beginning triggers happen
//! again. Permanents that stayed tapped through that step must stay tapped through its
//! replay too, even if the step removed their last stun counter.
//!
//! What lasts past a turn's beginning off the board (an effect lasting until a player's next
//! turn, a delayed trigger, a permission to cast) is not recorded: a checkpoint names the first
//! such thing ([`State::off_board`]), and no game is rebuilt from it.

use serde::{Deserialize, Serialize};
use vellum_engine::card::{CastingKind, CastingKinds, Types};

use crate::save::ZoneName;
use vellum_engine::layout::Queue;
use vellum_engine::query::Copiable;
use vellum_engine::state::{Duration, Flag, Link, LinkKind, Memo, ObjectMarks};
use vellum_engine::{
    CardId as _, CardIx, GameTable, Layout, Number as _, Seat, State, Zone, ZoneKey, ZoneRule,
};

mod cast;
mod commanders;
mod counters;
mod diff;
mod exception;
mod face;
mod library;
mod nameless;
mod owners;
mod player_counters;
mod start;

pub use commanders::Commander;
pub use counters::{CounterName, PlayerCounter};
pub use exception::{Defined, Exception};
pub use face::Face;
pub use owners::Gained;
pub use start::{clean, start};

use library::{arrange_libraries, take_out};
use owners::Owned;

/// The board as a turn begins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Checkpoint {
    pub turn: u16,
    /// Turns begun across every game in this playthrough, when different from `turn`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elapsed: Option<u16>,
    /// The suspended board. Its pending resolution is restored by replaying the log
    /// from the start of the game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outer: Option<Box<Checkpoint>>,
    /// Where the checkpoint was taken in a turn with a planned step sequence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordinal: Option<u32>,
    pub active: u8,
    /// Each seated player's side of the board, in seat order: two in every file written
    /// before games seated more.
    pub players: Vec<Side>,
    /// Every permanent, in the order they entered the battlefield.
    pub battlefield: Vec<Permanent>,
    /// What rebuilding from this board would lose, in words, if anything: no game is rebuilt
    /// from it then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lingering: Option<String>,
}

/// One player's cards off the battlefield, and their life.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Side {
    pub life: i16,
    /// The hand, in name order.
    pub hand: Vec<String>,
    /// The cards of the hand the other player knows, in name order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shown: Vec<String>,
    /// Top first.
    pub graveyard: Vec<String>,
    /// In name order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exile: Vec<Exiled>,
    /// How many cards the library holds.
    pub library: u16,
    /// The library's cards some player knows, top first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub known: Vec<Known>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emblems: Vec<String>,
    /// Counters on the player, by their names in the rules.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counters: Vec<PlayerCounter>,
    /// The cards of the ante zone this player owns, in name order
    /// ([CR 407.2](https://yawgatog.com/resources/magic-rules/#R4072)).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ante: Vec<String>,
    /// The cards of this player's, off the battlefield, that another player first owned.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gained: Vec<Gained>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commanders: Vec<Commander>,
}

/// A card of a library that some player knows, as a look at the top puts it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Known {
    /// How many cards are above it.
    pub depth: u16,
    pub card: String,
    /// Who knows it.
    pub by: Vec<u8>,
}

/// A card in exile, and the permanent it is linked to, by its place in
/// [`Checkpoint::battlefield`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exiled {
    pub card: String,
    /// Exiled "with" that permanent, by its ability whose linked ability refers to it
    /// ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<u16>,
    /// The other permanents it is exiled with: a token created with the abilities of the exiled
    /// cards and each copy of it share them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also_with: Vec<u16>,
    /// Exiled to pay the cost of the craft ability that put that permanent onto the battlefield
    /// ([CR 702.167c](https://yawgatog.com/resources/magic-rules/#R702167c)).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub material: bool,
    /// The cards whose abilities exiled it, in a game where a permanent can have the abilities of
    /// other cards: "the exiled card" of each card's abilities is another one
    /// ([CR 607.5](https://yawgatog.com/resources/magic-rules/#R6075)).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_abilities_of: Vec<String>,
    /// The card of its owner's that it was exiled for before the game
    /// ([CR 607.2](https://yawgatog.com/resources/magic-rules/#R6072)), as Arcane Savant does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_shuffle_for: Option<String>,
    /// The tokens created for it as it was exiled, each of which returns it as it leaves
    /// ([CR 607.5](https://yawgatog.com/resources/magic-rules/#R6075)).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tokens: Vec<u16>,
    /// Encoded on that permanent, by cipher (see CR 702.99b).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encoded: Option<u16>,
    /// Haunting that permanent, by haunt (see CR 702.55b).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub haunts: Option<u16>,
    /// Exiled until that permanent leaves the battlefield
    /// ([CR 610.3](https://yawgatog.com/resources/magic-rules/#R6103)).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<u16>,
    /// It returns to its owner's hand then, which it was exiled from, and not to the battlefield.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub to_hand: bool,
    /// It returns to its owner's graveyard then, which it was exiled from.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub to_graveyard: bool,
}

/// A permanent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "a permanent's statuses and how it was made, each yes or no in the rules"
)]
pub struct Permanent {
    /// The card's name, or the token's.
    pub card: String,
    pub owner: u8,
    /// Who first owned it, where its owner has changed since
    /// ([CR 108.3](https://yawgatog.com/resources/magic-rules/#R1083)).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<u8>,
    /// Its controller before continuous effects.
    pub controller: u8,
    #[serde(default, skip_serializing_if = "is_default")]
    pub face: Face,
    #[serde(default, skip_serializing_if = "is_default")]
    pub token: bool,
    /// The exceptions a token copy was made with, such as offspring's "except it's 1/1"
    /// ([CR 707.9b](https://yawgatog.com/resources/magic-rules/#R7079b)), in the order they
    /// were made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excepts: Vec<Exception>,
    /// The card or token whose values a card that entered as a copy has
    /// ([CR 707.5](https://yawgatog.com/resources/magic-rules/#R7075)), with `excepts` the
    /// exceptions of its copy and `face` the face of what it copied; none for a card that is no
    /// copy. `card` stays the card it really is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_of: Option<String>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub tapped: bool,
    /// Not under its controller's control continuously since their most recent turn began
    /// ([CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026)).
    #[serde(default, skip_serializing_if = "is_default")]
    pub sick: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counters: Vec<Counter>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub damage: u8,
    /// The permanent it is attached to, by its place in [`Checkpoint::battlefield`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attached_to: Option<u16>,
    /// The permanent whose ability created this token, by its place likewise, where the token's
    /// own ability names it ([CR 201.5a](https://yawgatog.com/resources/magic-rules/#R2015a)).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<u16>,
    /// The seat it enchants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enchanted_player: Option<u8>,
    /// Cast for its impending cost
    /// ([CR 702.176a](https://yawgatog.com/resources/magic-rules/#R702176a)).
    #[serde(default, skip_serializing_if = "is_default")]
    pub impending: bool,
    /// Entered by resolving a face-down spell cast for morph.
    #[serde(default, skip_serializing_if = "is_default")]
    pub morphed: bool,
    /// Manifested or cloaked, so it can be turned face up for its mana cost
    /// ([CR 701.40b](https://yawgatog.com/resources/magic-rules/#R70140b)).
    #[serde(default, skip_serializing_if = "is_default")]
    pub manifested: bool,
    /// Turned face down on the battlefield by an effect, so it can't be turned face up for its
    /// mana cost.
    #[serde(default, skip_serializing_if = "is_default")]
    pub turned_face_down: bool,
    /// The card whose name was noted as this permanent was put onto the battlefield face down.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noted_card: Option<String>,
    /// The faces and value of each die whose result is stored on it, by place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stored_dice: Vec<(u8, i64)>,
    /// Was a spell its controller cast, which "if you cast it" asks.
    #[serde(default, skip_serializing_if = "is_default")]
    pub cast: bool,
    /// Who cast the spell it was and then lost control of it, which "if it was cast" asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_by: Option<u8>,
    /// The zone the spell it was had been cast from, which "if you cast it from your hand" asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_from: Option<String>,
    /// The persistent designations of a Class, a Case or a monstrous permanent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class_level: Option<u8>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub solved: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub monstrous: bool,
    /// Doesn't untap during its controller's next untap step.
    #[serde(default, skip_serializing_if = "is_default")]
    pub skips_next_untap: bool,
    /// Whether it skips the untap after that one too.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skips_untap_after_next: bool,
    /// The seat of the player who exerted it, until that player's next untap step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exerted_by: Option<u8>,
    /// The seats of the other players who exerted it, likewise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also_exerted_by: Vec<u8>,
    /// Who knows a face-down permanent's card.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub known: Vec<u8>,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// Counters of one kind on a permanent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Counter {
    pub kind: CounterName,
    pub count: u8,
}

impl Counter {
    /// The counters on the object in `slot`, a kind at a time, in the order of the list of
    /// kinds.
    pub fn on<L: Layout>(s: &State<L>, slot: L::Slot) -> Vec<Counter> {
        s.counters(slot)
            .iter()
            .map(|(kind, count)| Counter {
                kind: CounterName(kind),
                count: vellum_engine::UnsignedNumber::to_u8_saturating(count),
            })
            .collect()
    }
}

/// The players who know the object in `slot`.
fn knowers<L: Layout>(s: &State<L>, slot: L::Slot) -> Vec<u8> {
    s.seated()
        .in_seat_order()
        .filter(|&p| s.knows(p, slot))
        .map(Seat::get)
        .collect()
}

impl Checkpoint {
    /// The board of `s` as its turn begins: called as the upkeep begins.
    pub fn of<L: Layout>(t: &GameTable, s: &State<L>) -> Checkpoint {
        let battlefield = s.battlefield();
        let place = |slot: L::Slot| {
            battlefield
                .iter()
                .position(|&b| b == slot)
                .map(|i| u16::try_from(i).expect("a battlefield fits u16"))
        };
        Checkpoint {
            turn: s.turn().number(),
            elapsed: (s.elapsed_turns() != s.turn().number()).then_some(s.elapsed_turns()),
            outer: s.suspended_game().map(|outer| Box::new(Self::of(t, outer))),
            ordinal: crate::save::saved_ordinal(s),
            active: s.turn().active().get(),
            players: s
                .seated()
                .in_seat_order()
                .map(|p| side(t, s, p, &place))
                .collect(),
            battlefield: (0..battlefield.len())
                .map(|at| permanent(t, s, at, &place))
                .collect(),
            lingering: (s.off_board(t))
                .or_else(|| owners::unlisted(t, s))
                .or_else(|| commanders::unlisted(t, s))
                .or_else(|| s.waiting_control_words()),
        }
    }

    pub fn elapsed_turns(&self) -> u16 {
        self.elapsed.unwrap_or(self.turn)
    }

    /// Arranges `s`, a new game's state, as this board stood just before its turn began, so
    /// the engine's next call begins the turn ([`State::begin_before_turn`]). The library's
    /// cards no player knows go in an order `seed` shuffles. Fails, saying why, where the
    /// game's decks cannot hold the board.
    pub fn arrange<L: Layout>(
        &self,
        t: &GameTable,
        s: &mut State<L>,
        seed: u64,
    ) -> Result<(), String> {
        if self.outer.is_some() || self.elapsed.is_some() {
            return Err(
                "a checkpoint with another game in its history needs its replay log".to_owned(),
            );
        }
        let seat = |p: u8| Seat::try_new(p).ok_or_else(|| format!("no seat {p}"));
        let full = |_| "a zone is full".to_owned();
        s.board().begin_before_turn(self.turn, seat(self.active)?);
        if self.players.len() != s.seated().in_seat_order().count() {
            return Err(format!("a board of {} players", self.players.len()));
        }
        let mut gains: Vec<Owned> = self.players.iter().map(Owned::new).collect();
        for ((p, side), gain) in (s.seated().in_seat_order().zip(&self.players)).zip(&mut gains) {
            let life = L::Life::try_from_i64(i64::from(side.life)).ok_or("life out of range")?;
            s.board().set_life(p, life);
            player_counters::arrange(s, p, &side.counters)?;
            for name in &side.emblems {
                let card = game_index_for(t, name)?;
                s.board().add_emblem(p, card).map_err(full)?;
            }
            let mut shown = side.shown.clone();
            for name in &side.hand {
                let slot = gain.take(t, s, p, ZoneName::Hand, name)?;
                s.board().place(slot, Zone::Hand).map_err(full)?;
                if let Some(i) = shown.iter().position(|n| n == name) {
                    shown.swap_remove(i);
                    for opponent in s.opponents_of(p).in_seat_order() {
                        s.board().set_known(opponent, slot, true);
                    }
                }
            }
            if let Some(name) = shown.first() {
                return Err(format!(
                    "player {} shows a {name} not in their hand",
                    p.get()
                ));
            }
        }
        let mut slots = Vec::with_capacity(self.battlefield.len());
        for b in &self.battlefield {
            let owner = seat(b.owner)?;
            let additions = b
                .excepts
                .iter()
                .map(|e| e.addition(t))
                .collect::<Result<Vec<_>, _>>()?;
            let slot = if b.token {
                s.board()
                    .place_token(owner, game_index_for(t, &b.card)?, b.face.ix(), &additions)
                    .map_err(full)?
            } else {
                let slot = match b.first {
                    Some(first) => owners::take_gained(t, s, owner, seat(first)?, &b.card)?,
                    None => take_out(t, s, owner, &b.card)?,
                };
                s.board().place(slot, Zone::Battlefield).map_err(full)?;
                slot
            };
            s.board().set_controller(slot, seat(b.controller)?);
            if !b.token && b.face != Face::Front {
                s.board().set_face(slot, b.face.ix());
            }
            if let Some(copied) = b.copy_of.as_deref().filter(|_| !b.token) {
                let copied = Copiable::<L>::of_card(game_index_for(t, copied)?);
                let values = additions
                    .iter()
                    .try_fold(copied.turned(t, b.face.ix()), |values, &a| {
                        values.with_addition(a)
                    })
                    .map_err(full)?;
                let permanent = s
                    .permanent_at(slot)
                    .expect("a permanent placed by the checkpoint");
                s.enter_as_copy(permanent, values, Duration::Indefinite)
                    .map_err(full)?;
            }
            s.board().set_tapped(slot, b.tapped);
            s.board().set_sick(slot, b.sick);
            for c in &b.counters {
                let count =
                    L::Count::try_from_u64(u64::from(c.count)).ok_or("too many counters")?;
                s.board()
                    .set_counters(slot, c.kind.0, count)
                    .map_err(full)?;
            }
            let damage = L::Count::try_from_u64(u64::from(b.damage)).ok_or("too much damage")?;
            s.board().set_damage(slot, damage);
            if b.impending {
                let impending = CastingKinds::NONE.with(CastingKind::Impending);
                s.board()
                    .remember(slot, Memo::Paid(impending))
                    .map_err(full)?;
            }
            if b.morphed {
                s.board().remember(slot, Memo::Morphed).map_err(full)?;
            }
            if b.manifested {
                s.board().remember(slot, Memo::Manifested).map_err(full)?;
            }
            if b.turned_face_down {
                (s.board().remember(slot, Memo::TurnedFaceDown)).map_err(full)?;
            }
            if let Some(card) = &b.noted_card {
                let noted = Memo::NotedCardName(game_index_for(t, card)?);
                s.board().remember(slot, noted).map_err(full)?;
            }
            for &(sides, value) in &b.stored_dice {
                s.store_die(slot, sides, value).map_err(full)?;
            }
            cast::restore(s, slot, b)?;
            if let Some(name) = &b.cast_from {
                let zone = CAST_ZONES
                    .into_iter()
                    .find(|zone| format!("{zone:?}") == *name)
                    .ok_or_else(|| format!("no spell is cast from {name}"))?;
                s.remember(slot, Memo::CastFrom(zone)).map_err(full)?;
            }
            if let Some(level) = b.class_level {
                if level < 2 {
                    return Err(format!("invalid Class level {level}"));
                }
                s.remember(slot, Memo::ClassLevel(level)).map_err(full)?;
            }
            if b.solved {
                s.remember(slot, Memo::Solved).map_err(full)?;
            }
            if b.monstrous {
                s.make_monstrous(slot).map_err(full)?;
            }
            // The checkpoint already includes the result of this untap step. The step
            // consumes the mark, leaving the next turn's untap alone (see CR 502.3).
            if b.skips_next_untap || (b.tapped && b.controller == self.active) {
                s.skip_untaps(slot, if b.skips_untap_after_next { 2 } else { 1 })
                    .map_err(full)?;
            }
            for &by in b.exerted_by.iter().chain(&b.also_exerted_by) {
                s.exert(slot, seat(by)?).map_err(full)?;
            }
            if b.face.ix().is_face_down() {
                for p in s.seated().in_seat_order() {
                    s.board().set_known(p, slot, b.known.contains(&p.get()));
                }
            }
            slots.push(slot);
        }
        let permanent = |i: u16| {
            slots
                .get(usize::from(i))
                .copied()
                .ok_or_else(|| format!("no permanent {i}"))
        };
        for (b, &slot) in self.battlefield.iter().zip(&slots) {
            match (b.attached_to, b.enchanted_player) {
                (Some(i), None) => s.board().attach(slot, permanent(i)?),
                (None, Some(seat)) => {
                    let player = Seat::try_new(seat).ok_or_else(|| format!("no player {seat}"))?;
                    let aura = s
                        .permanent_at(slot)
                        .ok_or("an attachment must be on the battlefield")?;
                    s.attach_to_player(aura, player);
                }
                (None, None) => {}
                (Some(_), Some(_)) => return Err("an attachment has more than one host".to_owned()),
            }
            if let Some(i) = b.created_by {
                let creator = Memo::CreatedBy(Link::to(s.object_ref(permanent(i)?)));
                s.board().remember(slot, creator).map_err(full)?;
            }
        }
        // In the shared-deck format both sides list the one shared library and graveyard, so
        // they are arranged once, from the first side.
        let shared = t.format().zones() == ZoneRule::SharedLibraryAndGraveyard;
        for ((p, side), gain) in (s.seated().in_seat_order().zip(&self.players)).zip(&mut gains) {
            let own_piles = !shared || p == Seat::P0;
            // Top first: the last placed is on top.
            for name in side.graveyard.iter().rev().filter(|_| own_piles) {
                let slot = gain.take(t, s, p, ZoneName::Graveyard, name)?;
                s.board().place(slot, Zone::Graveyard).map_err(full)?;
            }
            for x in &side.exile {
                let slot = gain.take(t, s, p, ZoneName::Exile, &x.card)?;
                s.board().place(slot, Zone::Exile).map_err(full)?;
                for &i in x.with.iter().chain(&x.also_with) {
                    let with = Memo::linked(LinkKind::ExiledWith, s.object_ref(permanent(i)?));
                    s.board().remember(slot, with).map_err(full)?;
                }
                if x.material {
                    (s.board().remember(slot, Memo::CraftMaterial)).map_err(full)?;
                }
                for by in &x.by_abilities_of {
                    let by = Memo::ExiledByAbilityOf(game_index_for(t, by)?);
                    s.board().remember(slot, by).map_err(full)?;
                }
                if let Some(card) = &x.before_shuffle_for {
                    let card = Memo::ExiledBeforeShuffle(game_index_for(t, card)?);
                    s.board().remember(slot, card).map_err(full)?;
                }
                for &i in &x.tokens {
                    let token = Memo::linked(LinkKind::ExiledFor, s.object_ref(permanent(i)?));
                    s.board().remember(slot, token).map_err(full)?;
                }
                if let Some(i) = x.encoded {
                    let on = Memo::linked(LinkKind::EncodedOn, s.object_ref(permanent(i)?));
                    s.board().remember(slot, on).map_err(full)?;
                }
                if let Some(i) = x.haunts {
                    let on = Memo::linked(LinkKind::Haunts, s.object_ref(permanent(i)?));
                    s.board().remember(slot, on).map_err(full)?;
                }
                if let Some(i) = x.until {
                    let until = Memo::ExiledUntil(Link::to(s.object_ref(permanent(i)?)));
                    s.board().remember(slot, until).map_err(full)?;
                    for (returns, mark) in [
                        (x.to_hand, ObjectMarks::RETURNS_TO_HAND),
                        (x.to_graveyard, ObjectMarks::RETURNS_TO_GRAVEYARD),
                    ] {
                        if returns {
                            (s.board().remember(slot, Memo::Marks(mark))).map_err(full)?;
                        }
                    }
                }
            }
        }
        for ((p, side), gain) in (s.seated().in_seat_order().zip(&self.players)).zip(&mut gains) {
            for name in &side.ante {
                let slot = gain.take(t, s, p, ZoneName::Ante, name)?;
                s.board().place(slot, Zone::Ante).map_err(full)?;
            }
        }
        // A card another player first owned goes into its owner's library before any is put
        // in order.
        for (p, gain) in s.seated().in_seat_order().zip(gains) {
            gain.finish(t, s, p)?;
        }
        // The libraries go last: in the shared-deck format the other side's exile comes out of
        // the one library too.
        arrange_libraries(t, s, &self.players, shared, seed)
    }

    /// Where `replayed`, the board a replay reached as this turn began in the game of `t`,
    /// first differs from this one, the record's, in words; none where they agree. Some
    /// differences are none:
    /// - permanents and exiled cards that differ only in where they stand among their like,
    ///   as two untapped Islands of one player do;
    /// - the order of a graveyard, where cards put there at once go in the order of their
    ///   slots;
    /// - whether a permanent that is no creature card has been under its controller's control
    ///   since their turn began, which restricts only creatures
    ///   ([CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026)): "A creature's
    ///   activated ability with the tap symbol ... can't be activated unless the creature has
    ///   been under its controller's control continuously since their most recent turn
    ///   began", so which of two Islands, one played last turn, a payment taps follows their
    ///   slots;
    ///
    /// A rebuild restores each of these as recorded.
    pub fn difference(&self, t: &GameTable, replayed: &Checkpoint) -> Option<String> {
        diff::from_record(&self.canonical(t), replayed.canonical(t))
    }

    /// This board as [`Checkpoint::difference`] compares it: without noncreature cards'
    /// summoning sickness, with its graveyards in name order and its
    /// permanents and exiled cards each in one line and in name order, naming the permanents
    /// they are linked to rather than counting to them.
    fn canonical(&self, t: &GameTable) -> serde_json::Value {
        let named: Vec<String> = self
            .battlefield
            .iter()
            .map(|b| format!("{} of player {}", b.card, b.controller))
            .collect();
        let name = |i: &mut serde_json::Value| {
            if let Some(n) = i.as_u64() {
                let n = usize::try_from(n).expect("an index fits usize");
                *i = named
                    .get(n)
                    .map_or(serde_json::Value::Null, |n| n.as_str().into());
            }
        };
        let lines = |values: Vec<serde_json::Value>, links: &[&str]| {
            let mut lines: Vec<String> = values
                .into_iter()
                .map(|mut v| {
                    for &link in links {
                        if let Some(i) = v.get_mut(link) {
                            name(i);
                        }
                    }
                    v.to_string()
                })
                .collect();
            lines.sort();
            lines
        };
        let mut value = to_value(self);
        if let Some(outer) = &self.outer {
            value["outer"] = outer.canonical(t);
        }
        let battlefield = self
            .battlefield
            .iter()
            .map(|b| {
                let values = b.copy_of.as_ref().unwrap_or(&b.card);
                let creature = game_index(t, values).map_or(true, |card| {
                    t.def(card)
                        .face(b.face.ix())
                        .types
                        .contains(Types::CREATURE)
                });
                let mut v = to_value(b);
                if !creature {
                    let fields = v.as_object_mut().expect("a permanent is an object");
                    fields.remove("sick");
                }
                v
            })
            .collect();
        value["battlefield"] = lines(battlefield, &["attachedTo"]).into();
        for (i, side) in self.players.iter().enumerate() {
            let exile = side.exile.iter().map(to_value).collect();
            let mut graveyard = side.graveyard.clone();
            graveyard.sort();
            let v = &mut value["players"][i];
            v["exile"] = lines(exile, &["with", "until"]).into();
            v["graveyard"] = graveyard.into();
        }
        value
    }
}

fn to_value(value: &impl Serialize) -> serde_json::Value {
    crate::json::to_value(value).expect("a checkpoint serializes")
}

/// The name of the card in `slot`.
fn name<L: Layout>(t: &GameTable, s: &State<L>, slot: L::Slot) -> String {
    nameless::saved_name(t, s.card_really_is(slot)).to_owned()
}

/// The zones a spell can be cast from, by whose names a checkpoint records one
/// ([`Permanent::cast_from`]).
const CAST_ZONES: [Zone; 6] = [
    Zone::Hand,
    Zone::Graveyard,
    Zone::Library,
    Zone::Exile,
    Zone::Command,
    Zone::Outside,
];

/// Player `p`'s cards off the battlefield and their life; `place` finds a permanent's place
/// on the battlefield.
fn side<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    p: Seat,
    place: &impl Fn(L::Slot) -> Option<u16>,
) -> Side {
    let hand = s.zone(ZoneKey::Of(p, Zone::Hand));
    // Shown to the player's opponents: at a table of more, to every one of them.
    let opponents = s.opponents_of(p);
    let shown = hand
        .filter(|slot| opponents.in_seat_order().all(|o| s.knows(o, slot)))
        .sorted(|slot| name(t, s, slot));
    let hand = hand.sorted(|slot| name(t, s, slot));
    let exile = s.zone(ZoneKey::Of(p, Zone::Exile)).sorted(|slot| {
        let memos = s.memos(slot);
        let mut with = memos.each_exiled_with().filter_map(place);
        Exiled {
            card: name(t, s, slot),
            with: with.next(),
            also_with: with.collect(),
            material: memos.iter().any(|m| matches!(m, Memo::CraftMaterial)),
            by_abilities_of: (s.exiling_cards(slot))
                .map(|card| nameless::saved_name(t, card).to_owned())
                .collect(),
            before_shuffle_for: (s.exiled_before_shuffle(slot))
                .map(|card| nameless::saved_name(t, card).to_owned()),
            tokens: memos.exiled_for().filter_map(place).collect(),
            encoded: memos.encoded_on().and_then(place),
            haunts: memos.haunts().and_then(place),
            until: memos.exiled_until().and_then(place),
            to_hand: s.marks(slot).contains(ObjectMarks::RETURNS_TO_HAND),
            to_graveyard: s.marks(slot).contains(ObjectMarks::RETURNS_TO_GRAVEYARD),
        }
    });
    // A library's top is its last slot.
    let library = s.library(p);
    let known = library
        .iter()
        .rev()
        .enumerate()
        .filter_map(|(depth, &slot)| {
            let by = knowers(s, slot);
            (!by.is_empty()).then(|| Known {
                depth: u16::try_from(depth).expect("a library fits u16"),
                card: name(t, s, slot),
                by,
            })
        })
        .collect();
    Side {
        life: vellum_engine::SignedNumber::to_i16_saturating(s.player(p).life()),
        counters: s
            .player_counters(p)
            .map(|(kind, count)| PlayerCounter {
                kind: CounterName(kind),
                count: vellum_engine::UnsignedNumber::to_u32_saturating(count),
            })
            .collect(),
        hand,
        shown,
        graveyard: s
            .graveyard(p)
            .iter()
            .rev()
            .map(|&slot| name(t, s, slot))
            .collect(),
        exile,
        library: u16::try_from(library.len()).expect("a library fits u16"),
        known,
        emblems: s
            .player(p)
            .emblems()
            .iter()
            .map(|&card| t.def(card).name.to_owned())
            .collect(),
        ante: owners::ante(t, s, p),
        gained: owners::gained(t, s, p),
        commanders: commanders::record(t, s, p),
    }
}

/// The permanent at battlefield position `at`. `place` finds the position of a slot.
fn permanent<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    at: usize,
    place: &impl Fn(L::Slot) -> Option<u16>,
) -> Permanent {
    let slot = s.battlefield()[at];
    let o = s.object(slot);
    let controller = s.base_controller_at(at);
    let face = Face::of(o.face());
    let class_level = s.class_level(slot);
    Permanent {
        card: name(t, s, slot),
        // Every permanent has an owner: the battlefield is never shared.
        owner: o.owner().unwrap_or(controller).get(),
        first: (s.first_owner(slot))
            .filter(|&first| Some(first) != o.owner())
            .map(Seat::get),
        controller: controller.get(),
        face,
        token: o.is_token(),
        excepts: Exception::of(t, s, slot),
        copy_of: (!o.is_token() && o.flags().has(Flag::Copy))
            .then(|| nameless::saved_name(t, s.definition(slot).record(t).0).to_owned()),
        tapped: o.is_tapped(),
        sick: o.is_summoning_sick(),
        counters: Counter::on(s, slot),
        damage: vellum_engine::UnsignedNumber::to_u8_saturating(o.damage()),
        attached_to: o.attached_to().and_then(place),
        created_by: s.created_by(slot).and_then(place),
        enchanted_player: o.enchanted_player().map(Seat::get),
        impending: s.paid(slot, CastingKind::Impending),
        morphed: s.morphed(slot),
        manifested: s.memos(slot).iter().any(|m| matches!(m, Memo::Manifested)),
        turned_face_down: s.turned_face_down(slot),
        stored_dice: s.stored_dice(slot),
        noted_card: (s.noted_card(slot)).map(|card| nameless::saved_name(t, card).to_owned()),
        cast: s.was_cast(slot),
        cast_by: cast::lost_by(s, slot),
        cast_from: s.cast_from(slot).map(|zone| format!("{zone:?}")),
        class_level: (class_level > 1).then_some(class_level),
        solved: s.is_solved(slot),
        monstrous: s.is_monstrous(slot),
        skips_next_untap: s.marks(slot).contains(ObjectMarks::SKIPS_NEXT_UNTAP),
        skips_untap_after_next: s.skips_untap_after_next(slot),
        exerted_by: s.marks(slot).exerter().map(Seat::get),
        also_exerted_by: (s.later_exerters(slot).in_seat_order().map(Seat::get)).collect(),
        known: if face.ix().is_face_down() {
            knowers(s, slot)
        } else {
            Vec::new()
        },
    }
}

/// The game index of the card or token `name`.
fn game_index(t: &GameTable, name: &str) -> Result<CardIx, String> {
    nameless::index_saved(t, name).ok_or_else(|| format!("the game has no {name}"))
}

/// The game index of the card or token `name` in layout card numbering `C`.
fn game_index_for<C: vellum_engine::CardId>(t: &GameTable, name: &str) -> Result<C, String> {
    game_index(t, name)?
        .to::<C>()
        .ok_or_else(|| format!("the game has no {name}"))
}

#[cfg(test)]
mod tests;
