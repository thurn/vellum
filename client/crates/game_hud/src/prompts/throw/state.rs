//! What the thrower is doing with the card. Practice belongs to this screen alone: a
//! practice throw draws the same flight and sends nothing.

use game_table::profiles::Profile;
use glam::Vec2;
use kit_base::data::pointer::ThrowTuning;
use kit_frame::frame::FrameBuilder;
use kit_scene::Context;
use kit_ui::input::{FaceId, Pointer, PointerPhase};
use vellum_protocol::prompt::Click;
use vellum_protocol::protocol::DecisionId;
use vellum_protocol::throw::{Mat, Release};

use super::flight::{Card, Flight};
use super::gesture::{Charge, Hold};
use super::layout::Layout;
use crate::prompts::Command;

/// Spreads the sway seeds of one prompt's throws over all four of their phases.
const SEED_STEP: u32 = 0x9E37_79B9;

/// Everything a pickup of the card needs, from the prompt as it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    pub(super) decision: DecisionId,
    pub(super) revision: u32,
    pub(super) mat: Mat,
    pub(super) seed: u32,
    pub(super) face: FaceId,
    /// How many practice throws this decision allows; none allows any number.
    pub(super) practice: Option<u8>,
}

impl Grip {
    #[must_use]
    pub fn layout(&self, profile: Profile, tuning: ThrowTuning, font_scale: f32) -> Layout {
        Layout::new(profile, self.mat, tuning, font_scale)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Message {
    Grab(Grip),
    Begin(Grip, Vec2, u64),
    Sample(Pointer, Layout, u64),
    /// A direction from a key or a controller moves the aim by one step.
    Aim(Grip, Layout, Vec2),
    /// Confirm went down: the speed meter starts to run.
    Charge(Grip, Layout, u64),
    /// Confirm came up: the card leaves at the meter's speed.
    Loose(Layout, u64),
    TogglePractice(Grip),
    AutoThrow(Grip),
    /// A held or charging card goes back.
    Cancel,
    Submit,
    PracticeDone,
    Reset,
}

#[derive(Debug)]
pub(super) enum Motion {
    Held(Hold),
    /// Where the card lies over the mat, in mat units, moved there by direction input.
    Aiming(Vec2),
    Charging(Charge),
    Practicing(Flight),
    Flying(Flight),
    Sent(Flight),
    /// The agent was asked to answer the prompt.
    Answering,
}

impl Motion {
    /// The prompt's real answer is under way, so nothing can change it.
    pub(super) fn answered(&self) -> bool {
        matches!(self, Self::Flying(_) | Self::Sent(_) | Self::Answering)
    }
}

/// What lasts from one throw of a decision to the next.
#[derive(Clone, Copy, Debug)]
pub(super) struct Round {
    decision: DecisionId,
    pub practicing: bool,
    practiced: u8,
    thrown: u32,
}

#[derive(Debug, Default)]
pub struct State {
    round: Option<Round>,
    motion: Option<(Grip, Motion)>,
}

impl State {
    #[must_use]
    pub fn active(&self) -> bool {
        self.motion.is_some()
    }

    #[must_use]
    pub fn sent(&self) -> bool {
        matches!(self.motion, Some((_, Motion::Sent(_))))
    }

    #[must_use]
    pub fn answering(&self) -> bool {
        matches!(self.motion, Some((_, Motion::Answering)))
    }

    #[must_use]
    pub fn charging(&self) -> bool {
        matches!(self.motion, Some((_, Motion::Charging(_))))
    }

    /// The mat a pointer is holding the card over.
    #[must_use]
    pub fn held(&self) -> Option<Mat> {
        let (grip, Motion::Held(_)) = self.motion.as_ref()? else {
            return None;
        };
        Some(grip.mat)
    }

    pub(super) fn motion(&self, grip: Grip) -> Option<&Motion> {
        self.motion
            .as_ref()
            .filter(|(active, _)| *active == grip)
            .map(|(_, motion)| motion)
    }

    pub(super) fn practicing(&self, decision: DecisionId) -> bool {
        self.round
            .is_some_and(|round| round.decision == decision && round.practicing)
    }

    /// The practice throws left, where the prompt limits them.
    pub(super) fn left(&self, grip: Grip) -> Option<u8> {
        let used = self
            .round
            .filter(|round| round.decision == grip.decision)
            .map_or(0, |round| round.practiced);
        grip.practice.map(|limit| limit.saturating_sub(used))
    }

    /// Whether the card can be picked up: not while it is in use, and not in practice
    /// with no throws left, so that a flick meant as practice is never the real one.
    pub(super) fn ready(&self, grip: Grip) -> bool {
        matches!(self.motion, None | Some((_, Motion::Aiming(_))))
            && !(self.practicing(grip.decision) && self.left(grip) == Some(0))
    }

    fn round(&mut self, decision: DecisionId) -> &mut Round {
        if self.round.is_none_or(|round| round.decision != decision) {
            self.round = None;
        }
        self.round.get_or_insert(Round {
            decision,
            practicing: false,
            practiced: 0,
            thrown: 0,
        })
    }

    /// The sway seed of the next throw, which differs for every throw of a decision.
    fn seed(&mut self, grip: Grip) -> u32 {
        let thrown = self.round(grip.decision).thrown;
        grip.seed.wrapping_add(thrown.wrapping_mul(SEED_STEP))
    }

    fn throw(&mut self, grip: Grip, release: Release, now: u64) {
        let flight = Flight::new(release, now);
        let round = self.round(grip.decision);
        round.thrown = round.thrown.wrapping_add(1);
        let motion = if round.practicing {
            round.practiced = round.practiced.saturating_add(1);
            Motion::Practicing(flight)
        } else {
            Motion::Flying(flight)
        };
        self.motion = Some((grip, motion));
    }

    /// Where the aim is, or where it starts: below the mat, in front of the thrower.
    fn aim(&self, grip: Grip, layout: Layout) -> Vec2 {
        match self.motion(grip) {
            Some(Motion::Aiming(aim)) => *aim,
            _ => layout.start(),
        }
    }

    pub(super) fn update(
        &mut self,
        message: &Message,
        context: &mut Context<'_, Command, std::convert::Infallible>,
    ) -> bool {
        match *message {
            Message::Begin(grip, point, now) if self.ready(grip) => {
                let seed = self.seed(grip);
                self.motion = Some((grip, Motion::Held(Hold::new(now, point, seed))));
            }
            Message::Sample(pointer, layout, now) => {
                let Some((grip, Motion::Held(hold))) = &mut self.motion else {
                    return false;
                };
                hold.sample(now, pointer.position, layout);
                if pointer.phase != PointerPhase::Up {
                    return false;
                }
                let (grip, release) = (*grip, hold.release(now, layout));
                self.throw(grip, release, now);
            }
            Message::Aim(grip, layout, direction) => {
                if let Some((_, Motion::Charging(charge))) = &mut self.motion {
                    charge.nudge(direction, layout);
                } else if self.ready(grip) {
                    let aim = layout.nudged(self.aim(grip, layout), direction);
                    self.motion = Some((grip, Motion::Aiming(aim)));
                } else {
                    return false;
                }
            }
            Message::Charge(grip, layout, now) if self.ready(grip) => {
                let aim = self.aim(grip, layout);
                let seed = self.seed(grip);
                self.motion = Some((grip, Motion::Charging(Charge::new(now, aim, seed))));
            }
            Message::Loose(layout, now) => {
                let Some((grip, Motion::Charging(charge))) = &self.motion else {
                    return false;
                };
                let (grip, release) = (*grip, charge.release(now, layout));
                self.throw(grip, release, now);
            }
            Message::TogglePractice(grip) => {
                if self
                    .motion
                    .as_ref()
                    .is_some_and(|(_, motion)| motion.answered())
                    || (!self.practicing(grip.decision) && self.left(grip) == Some(0))
                {
                    return false;
                }
                // Whatever the card was doing stops, so that a practice throw cut short
                // can never turn into the real one.
                self.motion = None;
                let round = self.round(grip.decision);
                round.practicing = !round.practicing;
            }
            Message::AutoThrow(grip) => {
                if self
                    .motion
                    .as_ref()
                    .is_some_and(|(_, motion)| motion.answered())
                {
                    return false;
                }
                self.motion = Some((grip, Motion::Answering));
                context.command(Command::Delegate);
            }
            Message::Submit => {
                if let Some((grip, Motion::Flying(flight))) = self.motion {
                    context.command(Command::Click(Click::Throw {
                        release: flight.release,
                    }));
                    self.motion = Some((grip, Motion::Sent(flight)));
                }
                return false;
            }
            Message::Cancel
                if matches!(
                    self.motion,
                    Some((_, Motion::Held(_) | Motion::Charging(_)))
                ) =>
            {
                self.motion = None;
            }
            Message::PracticeDone if matches!(self.motion, Some((_, Motion::Practicing(_)))) => {
                self.motion = None;
            }
            Message::Reset => self.motion = None,
            _ => return false,
        }
        true
    }

    #[must_use]
    pub fn advance(
        &self,
        decision: Option<DecisionId>,
        revision: Option<u32>,
        now: u64,
        tuning: ThrowTuning,
    ) -> Option<Message> {
        let (grip, motion) = self.motion.as_ref()?;
        if Some(grip.decision) != decision || Some(grip.revision) != revision {
            return Some(Message::Reset);
        }
        match motion {
            Motion::Flying(flight) if flight.finished(tuning, now) => Some(Message::Submit),
            Motion::Practicing(flight) if flight.finished(tuning, now) => {
                Some(Message::PracticeDone)
            }
            _ => None,
        }
    }

    /// Returns whether this throw needs another frame.
    pub fn draw(
        &self,
        now: u64,
        profile: Profile,
        tuning: ThrowTuning,
        font_scale: f32,
        faces: &game_table::faces::Faces,
        plane: &kit_base::geometry::plane::ScreenPlane,
        builder: &mut FrameBuilder,
    ) -> bool {
        let Some((grip, motion)) = &self.motion else {
            return false;
        };
        let layout = grip.layout(profile, tuning, font_scale);
        let card = Card {
            face: grip.face,
            faces,
            plane,
            alpha: 1.0,
        };
        match motion {
            Motion::Held(hold) => card.held(layout, hold.release(now, layout), builder),
            Motion::Aiming(aim) => card.held(layout, layout.resting(*aim), builder),
            Motion::Charging(charge) => {
                card.held(layout, charge.release(now, layout), builder);
                card.meter(layout, charge.meter(now, tuning), builder);
            }
            Motion::Practicing(flight) | Motion::Flying(flight) | Motion::Sent(flight) => {
                flight.draw(now, layout, &card, builder);
            }
            Motion::Answering => {}
        }
        matches!(
            motion,
            Motion::Held(_) | Motion::Charging(_) | Motion::Practicing(_) | Motion::Flying(_)
        )
    }
}
