//! The throw shape: the player throws a card onto a mat of permanents by letting go of it.
//!
//! The engine asks two picks, the card aimed at and where on it to aim, because that is how an
//! agent throws. A person sees one prompt. The click that answers it says how the card was
//! released, which goes to the game's chance in place of an agent's unsteady hand. The two
//! picks then no longer matter, and the run makes each with its first candidate.

use vellum_card::throw::{Mat, Release};
use vellum_engine::bitboard::Bitboard;
use vellum_engine::card::{Part, Purpose};
use vellum_engine::rng::SplitMix64;
use vellum_engine::{Decision, GameTable, Layout, SlotId as _, State};

use super::held::{Clicked, Run, Step, Table, Want};
use super::{Click, PromptView, ShapeBody};
use crate::protocol::{DecisionId, DecisionView, ObjectId};

/// The state of a prompt of the throw shape.
#[derive(Clone, Debug)]
pub struct Throw {
    /// The permanents on the mat, in the order of its cells.
    mat: Vec<ObjectId>,
    sway: u32,
    practice: Option<u8>,
    /// The part of the prompt the open decision asks for. A mat of one card has nothing to
    /// pick, so its prompt opens at the aim.
    part: Part,
}

impl Throw {
    /// The state the throw prompt of `decision`, the open decision on `table`, opens in, with
    /// no limit on practice.
    pub fn open<L: Layout>(table: &Table<'_, L>, decision: &DecisionView) -> Option<Throw> {
        Some(Throw {
            mat: throw_mat(table.shown, table.t, table.d?),
            sway: sway(decision.id),
            practice: None,
            part: table.record.part,
        })
    }

    /// Sets how many practice throws the player may make, or none for no limit.
    pub fn allow_practice(&mut self, practice: Option<u8>) {
        self.practice = practice;
    }

    fn surface(&self) -> Mat {
        surface(&self.mat)
    }

    pub fn click(&self, click: Click) -> Clicked {
        let Click::Throw { release } = click else {
            return Clicked::Same;
        };
        let card = (self.part == Part::Pick).then_some(Step::Index(0));
        let aim = Step::One(Part::Aim, Want::Number(0));
        let run = Run::new(Purpose::Throw, card.into_iter().chain([aim]));
        Clicked::Answers(run.throwing(release.clamped(&self.surface())))
    }

    /// Writes the state into `view`. Nothing is marked: the mat shows the cards itself.
    pub fn show(&self, view: &mut PromptView) {
        view.marks = Vec::new();
        view.buttons = Vec::new();
        view.body = ShapeBody::Throw {
            mat: self.mat.clone(),
            columns: self.surface().columns,
            sway: self.sway,
            practice: self.practice,
        };
    }
}

/// The grid that the permanents `mat` lie in.
pub fn surface(mat: &[ObjectId]) -> Mat {
    Mat::new(u16::try_from(mat.len()).expect("a battlefield's permanents fit a mat"))
}

/// The permanents on the mat that `d`, either pick of a throw, is asked about, in the order
/// of its cells. `s` is the game with the paused resolution done up to that question.
pub fn throw_mat<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> Vec<ObjectId> {
    let cards = if d.prompt.part == Part::Pick {
        d.object_candidates().collect::<Bitboard<_>>()
    } else {
        d.about
    };
    (vellum_engine::throw_mat(s, t, cards).iter())
        .map(|slot| ObjectId(slot.num()))
        .collect()
}

/// The seed of how the held card sways at the decision `id`. It comes from the decision's name
/// and not from the game's seed, so it tells a player nothing about cards still hidden, and a
/// throw asked again after an undo sways differently.
fn sway(id: DecisionId) -> u32 {
    let session = SplitMix64::new(u64::from(id.session.0)).next_u64();
    let drawn = SplitMix64::new(session ^ u64::from(id.seq)).next_u64();
    u32::try_from(drawn >> 32).expect("the high half of a draw")
}

/// A throw as a seat's script tells it ([`crate::script::Heard::throws`]) once the game's
/// record of chance says how the card was released.
#[derive(Clone, Debug, PartialEq)]
pub struct Thrown {
    /// Which of the game's throws it is, counting from 1: a screen shown one update twice tells
    /// its throw once.
    pub number: u32,
    /// The card thrown.
    pub object: ObjectId,
    pub mat: Vec<ObjectId>,
    pub release: Release,
    /// The resolving spell or ability that has it thrown, by the name scripts give it.
    pub cause: Option<crate::script::Subject>,
}
