//! Story inputs read from the driver, and authored settings rendered by the same feature.

use std::sync::Arc;

use kit_probe::agent::{TreeOptions, tree};

use super::{Action, Input, Page, RenderState};
use glam::Vec2;
use kit_ui::input::{Button, Input as DeviceInput, Modifiers, Pointer, PointerKind};

impl Page {
    /// Does one action.
    pub fn act(&mut self, action: &Action) {
        match action {
            Action::Press(locator) => self.press(locator),
            Action::Touch(phase, locator) => {
                let position = self.point(locator);
                self.give(Input::Device(DeviceInput::Pointer(Pointer {
                    id: 0,
                    kind: PointerKind::Touch,
                    phase: *phase,
                    position,
                    button: Button::Primary,
                    wheel: Vec2::ZERO,
                    modifiers: Modifiers::default(),
                })));
                self.render();
            }
            Action::Hover(locator) => self.hover(locator),
            Action::Menu(locator) => self.click(locator, Button::Secondary),
            Action::Drag(from, to) => self.drag(from, to),
            Action::Hold(from, to) => {
                let (start, end) = (self.point(from), self.point(to));
                self.hold_between(start, end);
            }
            Action::Type(locator, text) => self.type_text(locator, text),
            Action::Key(chord) => self.key_chord(*chord),
            Action::Nav(action) => self.nav(*action),
            Action::Pad(event) => self.pad(*event),
            Action::Move(point) => self.move_to(*point),
            Action::Wheel(locator, by) => {
                let point = self.point(locator);
                self.wheel(point, *by);
            }
            Action::Step(duration) => self.step(*duration),
            Action::Still => self.still(),
            Action::Scans(delay) => {
                self.client.hold_scans(delay.0);
                self.render_state = RenderState::Dirty;
                self.render();
            }
            Action::Keyboard(height) => {
                self.give(Input::Device(DeviceInput::Keyboard(*height)));
                self.render();
            }
        }
    }

    /// Checks that the live pointer reaches each screen-layer control where the last drawn
    /// frame's hit test does (`kit_probe::agent::pointer_route`, part of "reachable").
    pub(super) fn check_pointer_route(
        &self,
        context: &kit_probe::agent::Context,
        faults: &mut Vec<kit_probe::agent::Fault>,
    ) {
        self.check_pointer_route_with(context, None, faults);
    }

    /// [`Self::check_pointer_route`], reusing a resting spatial overlap index when `frame.lifted`
    /// is empty (so the resting index matches the unswapped frame).
    pub(super) fn check_pointer_route_with(
        &self,
        context: &kit_probe::agent::Context,
        resting_overlaps: Option<&kit_scene::hit::Overlaps>,
        faults: &mut Vec<kit_probe::agent::Fault>,
    ) {
        let frame = self.client.last_frame();
        let overlaps = frame
            .lifted
            .is_empty()
            .then_some(resting_overlaps)
            .flatten();
        faults.extend(
            kit_probe::agent::pointer_route::pointer_route_with_overlaps(
                frame,
                context,
                overlaps,
                |points| self.client.pointer_controls(points),
            ),
        );
    }

    /// The stories its host makes available to the gallery and testing screens.
    #[must_use]
    pub fn with_stories(mut self, stories: Arc<[crate::stories::Source]>) -> Self {
        self.stories = stories;
        self.restart();
        self
    }

    /// Applies the driver actions stored at a captured story's moment.
    ///
    /// # Errors
    ///
    /// If an action is invalid or its locator cannot be reached.
    pub fn story_actions(&mut self, actions: &[String]) -> Result<(), String> {
        for action in actions {
            let parsed = action
                .parse::<super::Action>()
                .map_err(|why| why.to_string())?;
            if let super::Action::Type(locator, words) = &parsed
                && self
                    .try_find(locator)
                    .is_ok_and(|field| field.state.has(kit_frame::frame::StateBits::FOCUSED))
            {
                use kit_ui::input::{Input as DeviceInput, TextChange};

                self.give_input(crate::Input::Device(DeviceInput::Text(TextChange::Insert(
                    words.clone(),
                ))));
            } else {
                self.try_act(&parsed).map_err(|why| why.to_string())?;
            }
            // In standalone stories without a live `ConsoleService`, answer `Request::ConsoleRun`
            // through the default command registry so commands like `help` populate scrollback.
            while let Some(request) = self.next_request() {
                if let crate::command::Request::ConsoleRun(line) = request {
                    let registry = vellum_console::Registry::with_defaults(true);
                    let reply = registry.run_line(&line, None, &mut ());
                    self.give_input(crate::Input::ConsoleReply(reply));
                }
            }
        }
        Ok(())
    }

    /// Prints the current state of a registered feature, by id.
    #[must_use]
    pub fn feature_state(&self, id: &str) -> Option<String> {
        self.client.feature_state(id)
    }

    /// The tree printout of the present frame.
    pub fn tree(&mut self) -> String {
        let frame = self.frame();
        tree(frame, &TreeOptions::default()).expect("the whole tree needs no locator")
    }
}

pub use crate::client::settings_story::{
    settings_element, settings_element_with_words, settings_story_font_scale,
};

mod playback {
    #[cfg(feature = "stories")]
    use game_probe::story::{Capture, SettingsStory};
    #[cfg(feature = "stories")]
    use kit_probe::agent::Judged;
    use kit_ui::element::Element;

    use crate::driver::Page;
    #[cfg(feature = "stories")]
    use crate::driver::{Checked, Duration, Moment};

    impl Page {
        /// A portable capture of the current instant, including the client inputs that led to it.
        #[must_use]
        #[cfg(feature = "stories")]
        pub fn capture(&self) -> Capture {
            Capture {
                source: self.name.clone(),
                at: self.now,
                seat: self.seat,
                scale: self.scale,
                catch_up: self.catch_up,
                messages: self.recording.0.clone(),
                story_catalog: Some(self.stories.clone()),
                end_press: self.cues.end_press.clone(),
                actions: Vec::new(),
            }
        }

        /// Marks the instant a table story exposes as its start and end.
        #[must_use]
        #[cfg(feature = "stories")]
        pub fn with_story_moment(mut self, at: u64) -> Self {
            self.story_moment = Some(at);
            self
        }

        #[must_use]
        #[cfg(feature = "stories")]
        pub fn story_moment(&self) -> Option<u64> {
            self.story_moment
        }

        /// Checks only the instant a captured table story exposes.
        #[cfg(feature = "stories")]
        pub fn check_story(&mut self) -> Option<Checked> {
            self.check_story_observing(|_| {})
        }

        /// Checks the captured instant and lets an inspector observe its frame.
        #[cfg(feature = "stories")]
        pub fn check_story_observing(
            &mut self,
            observe: impl FnOnce(&kit_frame::frame::Frame),
        ) -> Option<Checked> {
            let moment = Moment::At(Duration(self.story_moment?));
            self.set_looking(true);
            self.seek(&moment).ok()?;
            let context = self.context();
            let at_rest = self.client.wake() == kit_frame::frame::Wake::Never;
            self.frame();
            let frame = self.client.last_frame();
            observe(frame);
            let mut judged = Judged::default();
            judged.frame(frame, &context);
            game_probe::agent::count_frame(&mut judged, frame);
            let mut faults = game_probe::agent::check(frame, &context);
            self.check_pointer_route(&context, &mut faults);
            judged.add(
                kit_probe::agent::Rule::Navigable,
                self.check_navigation(&context, &mut faults),
            );
            if at_rest {
                let awaiting = self.client.pointer().awaiting_play();
                for (index, element) in frame.resolved.iter().enumerate() {
                    // Aim arrows to the pointer carry `MOVING` so `lines-hold` skips them even
                    // when no animation is running. A card dropped out of the hand waits where
                    // it was let go, drawn as moving, while the choice among its ways is open.
                    let waiting = element.role == kit_frame::frame::Role::Card
                        && awaiting.is_some_and(|slot| element.id.0 as usize == slot);
                    if element.role != kit_frame::frame::Role::Arrow
                        && !waiting
                        && element.state.has(kit_frame::frame::StateBits::MOVING)
                    {
                        let locator = kit_probe::agent::tree::locator_of(frame, index as u32);
                        let rect = kit_scene::hit::bounds(element);
                        let subject = kit_probe::agent::Subject { locator, rect };
                        let message = format!(
                            "{} is still marked moving while the scene is at rest",
                            subject.describe()
                        );
                        faults.push(kit_probe::agent::Fault {
                            rule: kit_probe::agent::Rule::RestPlacement,
                            elements: vec![subject],
                            at: context.at,
                            message,
                        });
                    }
                }
            }
            Some(Checked {
                faults,
                frames: 1,
                visibility_only_frames: 0,
                line_pairs: 0,
                judged,
            })
        }

        /// The view of a registered feature that has a standalone mount at this moment.
        pub fn feature_element(&mut self, id: &str) -> Option<Element> {
            self.client.feature_element(id)
        }

        /// The settings sheet's transient state and the settings and screen its view reads.
        #[must_use]
        #[cfg(feature = "stories")]
        pub fn settings_story(&self) -> SettingsStory {
            self.client.settings_story()
        }
    }
}
