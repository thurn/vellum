//! A card thrown onto a mat: a person's own release given to the game's chance, and each throw
//! told to every seat's script.

use vellum_card::throw::Release;
use vellum_engine::card::{Part, Purpose};
use vellum_engine::chance::Random;
use vellum_engine::{Decision, Large, Relayout, Seat, SlotId as _, view};

use super::{Boards, Game, on_board};
use crate::prompt::{Thrown, surface, throw_mat};
use crate::protocol::ObjectId;

/// How many practice throws a player may make while another person waits for them.
const PRACTICE: u8 = 3;

/// The throws of a game in progress.
#[derive(Default)]
pub(super) struct Throws {
    /// How the human released the card, from their run's answer to the aim until that answer
    /// is applied, in the same step.
    pub(super) release: Option<Release>,
    /// How many the game has made, counting those taken back.
    count: u32,
    /// Those since the latest view.
    fresh: Vec<Thrown>,
    /// Those the latest view tells of.
    pub(super) told: Vec<Thrown>,
}

impl Throws {
    /// A new view tells of the throws since the one before.
    pub(super) fn tell(&mut self) {
        self.told = std::mem::take(&mut self.fresh);
    }

    /// No view will tell of the throws so far.
    pub(super) fn forget(&mut self) {
        self.fresh.clear();
        self.told.clear();
    }
}

impl Game {
    /// Readies the throw that answering `d` makes, if `d` is a throw's last pick: the throw,
    /// short of how the card is released. The human's own release becomes the next throw of
    /// the game's chance. The caller applies the answer at once, which throws the card, so
    /// nothing else can use that release.
    pub(super) fn ready_throw(&mut self, d: &Decision<Large>) -> Option<Thrown> {
        if (d.prompt.purpose, d.prompt.part) != (Purpose::Throw, Part::Aim) {
            return None;
        }
        if let Some(release) = self.throws.release.take() {
            self.chance = std::mem::take(&mut self.chance).with_throws(&[release]);
        }
        let card = self.board.stack().last()?.object()?;
        let mat = on_board!(&mut self.board, b => {
            throw_mat(view(&b.state, &self.table, &mut b.peek), &self.table, &d.relayout())
        });
        Some(Thrown {
            number: self.throws.count + 1,
            object: ObjectId(card.slot.num()),
            mat,
            release: Release::default(),
            cause: self.names.stack().last().copied(),
        })
    }

    /// Keeps `thrown` for the next view, released as the game's chance has just recorded.
    pub(super) fn note_throw(&mut self, mut thrown: Thrown) {
        let release = (self.chance.happened().iter()).find_map(|outcome| match *outcome {
            Random::Throw { release, .. } => Some(release),
            _ => None,
        });
        if let Some(release) = release {
            thrown.release = release.clamped(&surface(&thrown.mat));
            self.throws.count = thrown.number;
            self.throws.fresh.push(thrown);
        }
    }

    /// How many practice throws `thrower` may make: no limit while only agents wait for them.
    pub(super) fn practice_throws(&self, thrower: Seat) -> Option<u8> {
        let waits = |&seat: &Seat| seat != thrower && !self.handed(seat) && !self.has_left(seat);
        self.humans.iter().any(waits).then_some(PRACTICE)
    }

    /// The view drawn next says that nothing has happened since the one before.
    pub(super) fn forget_events(&mut self) {
        self.events.clear();
        self.said.clear();
        self.throws.forget();
    }
}
