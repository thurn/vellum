//! How the client takes pointer and key input (docs/vellum-3d.md, "Hosts"): a press on the flat
//! layer or a card, a drag that scrolls or sets a slider, and the keys of shortcuts, focus and
//! the bug report.

use glam::Vec2;
use vellum_protocol::prompt::{ButtonId, Click};
use vellum_protocol::protocol::{ObjectId, PlayerView, Side};

use super::Client;
use app_screens::screens::{Screen, Sheet};
use game_hud::inspect::Viewed;
use game_table::table::{Scroller, Table};
use kit_frame::frame::{
    ElementId, Frame, Place, Resolved, Role, StateBits, TRAY_CARD_BOX_IDS, TRAY_GRID_IDS,
};
use kit_scene::hit::PointerHit;
use kit_scene::input::{Hold as TouchHold, Point, Router, Target, TouchPolicy};
use kit_scene::scroll::ScrollGesture;
use kit_ui::element::Action;
use kit_ui::input::{Button, Pointer, PointerKind, PointerPhase};
use kit_ui::layout::{Edit, Layer, PointerTarget};

mod control;
mod keys;
mod pointer_source;
mod sideboard;
mod table;
pub(super) use table::TableScene;

pub(super) use control::Control;

/// The part of the scene that owns a pointer action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Node {
    Control(ElementId),
    Card(usize),
    /// An ability on the stack, by the number the table gives it.
    Ability(u32),
    Pile(Viewed),
    Tray(usize),
    Other(ElementId),
    Blocked,
}

pub(super) type SceneTarget = Target<Node, Place>;

pub(super) struct ScenePoint {
    event: Point<SceneTarget>,
    pub flat: Option<PointerTarget>,
}

impl std::ops::Deref for ScenePoint {
    type Target = Point<SceneTarget>;

    fn deref(&self) -> &Self::Target {
        &self.event
    }
}

impl ScenePoint {
    pub fn action(&self) -> Option<&Action> {
        let (action, enabled) = self.flat.as_ref()?.press.as_ref()?;
        enabled.then_some(action)
    }

    pub fn hovering(&self) -> bool {
        let pointer = self.pointer;
        !(matches!(pointer.phase, PointerPhase::Cancel | PointerPhase::Leave)
            || (pointer.kind == PointerKind::Touch && pointer.phase == PointerPhase::Up))
    }

    pub fn on_screen(&self) -> bool {
        on_screen(self.target)
    }
}

#[derive(Default)]
pub(super) struct Routes {
    router: Router<SceneTarget>,
    pub scrolling: ScrollGesture<super::scrolling::Target>,
    pub control: Control,
    action: Option<Action>,
    /// The row the keys scroll: the last one pressed, until another press or screen.
    pub row_focus: Option<Scroller>,
    /// Where the finger landed for a long press, until it lifts or starts a drag.
    pub(super) zoomed_at: Option<Vec2>,
    /// The protected orb whose details a resting finger is reading.
    pub(super) held_protection: Option<Side>,
    /// The tray grid whose slider the screen was last built with, and where it was scrolled to
    /// (`Client::refresh_tray_slider`).
    pub tray_slider: Option<game_table::table::TrayScroll>,
}

impl Routes {
    pub(super) fn manipulating(&self) -> bool {
        self.router.pressed().is_some() || !matches!(self.control, Control::None)
    }
}

/// The current screen over the last drawn table.
pub(super) struct PointerScene<'a> {
    layer: &'a Layer,
    frame: &'a Frame,
    table: &'a Table,
    view: Option<&'a PlayerView>,
    open: bool,
    screen: Screen,
    sheet: bool,
    /// Whether the opening screen is shown over the table.
    opening: bool,
}

impl PointerScene<'_> {
    /// A finger can hold a card or a protected life orb to read its details.
    fn touch_policy(&self, at: Vec2, target: Option<SceneTarget>, pinned: bool) -> TouchPolicy {
        let game = self.screen == Screen::Game;
        let game_card = game && target.is_some_and(|target| matches!(target.node, Node::Card(_)));
        let protected_orb = game
            && !self.sheet
            && target.is_none()
            && super::inspect::protected_orb_at(self.view, self.table, at).is_some();
        TouchPolicy {
            hold: if pinned {
                TouchHold::None
            } else if game_card || protected_orb {
                TouchHold::Quick
            } else {
                TouchHold::None
            },
            delayed_pickup: false,
        }
    }

    pub(super) fn pick(
        &self,
        at: Vec2,
        wheel: Option<(Vec2, f32)>,
        carried: Option<ObjectId>,
    ) -> (Option<SceneTarget>, Option<u32>, Option<PointerTarget>) {
        let picked = kit_scene::hit::pointer(
            self.frame,
            self.layer,
            at,
            self.open,
            wheel,
            |node| available(node, carried),
            |node| {
                tray_grid(node.id)
                    .and_then(|index| self.table.tray_viewport(index))
                    .is_some_and(|viewport| {
                        wheel.is_none_or(|(delta, notch)| {
                            viewport.takes_wheel(delta, notch)
                                || (viewport.axes().x > 0.0 && delta.y != 0.0)
                        })
                    })
            },
        );
        match picked {
            PointerHit::Layer(flat) => {
                let (target, index) = self.screen_target(&flat, carried);
                (Some(target), index, Some(flat))
            }
            PointerHit::Table(index) if !self.sheet => {
                let element = &self.frame.resolved[index as usize];
                (Some(self.table_target(element)), Some(index), None)
            }
            PointerHit::Table(_) | PointerHit::Blocked => (
                Some(Target {
                    node: Node::Blocked,
                    container: None,
                }),
                None,
                None,
            ),
            PointerHit::Empty => (None, None, None),
        }
    }

    fn screen_target(
        &self,
        flat: &PointerTarget,
        carried: Option<ObjectId>,
    ) -> (SceneTarget, Option<u32>) {
        if flat.press.is_none()
            && let Some(object) = flat.shown
            && carried.is_none_or(|card| u32::from(card.0) != object.0)
            && let Some(place) = self.table.objects().card_place(object.0 as usize)
        {
            let target = Target {
                node: Node::Card(object.0 as usize),
                container: Some(place.into()),
            };
            return (target, self.index_of(object, Role::Card));
        }
        let player = flat.role == Role::Player && flat.press.is_none();
        let (node, hit) = if player {
            (Node::Other(flat.id), self.index_of(flat.id, Role::Player))
        } else {
            (Node::Control(flat.id), None)
        };
        (
            Target {
                node,
                container: Some(Place::Layer),
            },
            hit,
        )
    }

    fn index_of(&self, id: ElementId, role: Role) -> Option<u32> {
        let at = self
            .frame
            .resolved
            .iter()
            .position(|node| node.id == id && node.role == role)?;
        u32::try_from(at).ok()
    }
}

impl Client {
    /// The screen-layer element the pointer at `at` would hover and press, as `point` routes
    /// it, or `None` when it would reach the table or nothing. The interface checks compare it
    /// with the frame's own hit test (`kit_probe::agent::pointer_route`).
    #[must_use]
    pub fn pointer_control(&self, at: Vec2) -> Option<ElementId> {
        let (_, _, flat) = self.pointer_scene().pick(at, None, None);
        flat.map(|flat| flat.id)
    }

    /// `pointer_control` at each of `points`, from one walk of the screen layer. The pointer
    /// reaches a screen-layer element exactly where the layer's own pick finds one
    /// (`kit_scene::hit::pointer`), so the table need not be asked.
    #[must_use]
    pub fn pointer_controls(&self, points: &[Vec2]) -> Vec<Option<ElementId>> {
        let scene = self.pointer_scene();
        scene.layer.pointer_target_ids(points, scene.open)
    }

    pub(super) fn pointer_scene(&self) -> PointerScene<'_> {
        PointerScene {
            layer: &self.layer,
            frame: &self.frame,
            table: self.show.table(),
            view: self.show.shown().map(|update| &update.view),
            open: self.features.layer_open || self.console_open(),
            screen: self.features.screen,
            sheet: self.features.sheet.is_some() || self.console_open(),
            opening: self.features.opening.shown,
        }
    }

    pub(super) fn point(&mut self, pointer: Pointer) {
        let screen = self.features.screen;
        let pinned = self.features.inspector().pinned();
        let tuning = &self.show.table().data().pointer;
        let scene = PointerScene {
            layer: &self.layer,
            frame: &self.frame,
            table: self.show.table(),
            view: self.show.shown().map(|update| &update.view),
            open: self.features.layer_open || self.console_open(),
            screen,
            sheet: self.features.sheet.is_some() || self.console_open(),
            opening: self.features.opening.shown,
        };
        let mut flat = None;
        let routed = self
            .routes
            .router
            .route(pointer, self.now, tuning, |source, dragging| {
                let carried = source
                    .filter(|_| dragging)
                    .and_then(|source| match source.node {
                        Node::Card(slot) => u16::try_from(slot).ok().map(ObjectId),
                        _ => None,
                    });
                let wheel = (pointer.phase == PointerPhase::Wheel)
                    .then_some((pointer.wheel, tuning.wheel_notch_points));
                let (target, index, screen_target) = scene.pick(pointer.position, wheel, carried);
                flat = screen_target;
                let policy = sideboard::policy(flat.as_ref())
                    .unwrap_or_else(|| scene.touch_policy(pointer.position, target, pinned));
                (target, index, policy)
            });
        if routed.cancelled {
            self.cancel_interaction();
            self.bug_cancel_selection(pointer);
        }
        // The enlarged card goes once the finger lifts, or as it starts to drag the card.
        let dragging = routed
            .point
            .as_ref()
            .is_some_and(|point| point.drag.is_some());
        if pointer.kind == PointerKind::Touch && dragging {
            self.routes.held_protection = None;
        }
        if self.routes.zoomed_at.is_some()
            && pointer.kind == PointerKind::Touch
            && (routed.cancelled || ends_gesture(&pointer) || dragging)
        {
            self.routes.zoomed_at = None;
            self.features
                .inspect(&game_hud::hud::inspector::Message::Pin(None));
        }
        if let Some(event) = routed.point {
            let point = ScenePoint { event, flat };
            let primary_down =
                pointer.phase == PointerPhase::Down && pointer.button == Button::Primary;
            if primary_down {
                self.end_control();
                self.routes.action = point.action().cloned();
                self.routes.scrolling.cancel();
                self.routes.row_focus = None;
            }
            if primary_down && pinned {
                self.features
                    .inspect(&game_hud::hud::inspector::Message::Pin(None));
                if pointer.kind == PointerKind::Touch {
                    self.routes.router.cancel();
                    return;
                }
            }
            if !self.throw_point(&point, primary_down) {
                self.deliver_point(&point);
            }
            if point.captured && ends_gesture(&pointer) {
                self.end_control();
            }
        }
        if routed.double_tap {
            if self.bug_open() {
                self.bug_take_whole_window();
            } else {
                self.set_sheet(Some(Sheet::BugReport));
            }
        }
    }

    pub(super) fn mouse(&self) -> Option<Vec2> {
        self.routes.router.mouse()
    }

    /// The position used to aim on the table (`pointer_position`). The report still routes its
    /// own pointer events, but the table's pointer keeps the position it had when it opened.
    pub(super) fn table_mouse(&self) -> Option<Vec2> {
        if self.bug_open() {
            self.show.pointer().position()
        } else {
            self.pointer_position()
        }
    }

    pub(super) fn gesture_due(&self) -> Option<u64> {
        self.routes.router.due(&self.data().pointer)
    }

    pub(super) fn advance_gesture(&mut self, now: u64) {
        let Some((source, at)) = self
            .routes
            .router
            .advance(now, &self.show.table().data().pointer)
        else {
            return;
        };
        if self.inspect_copy() {
            self.suppress_press();
            return;
        }
        let handled = if self.features.screen == Screen::Game
            && self.features.sheet.is_none()
            && let Some(Target {
                node: Node::Card(slot),
                ..
            }) = source
            && let Ok(slot) = u16::try_from(slot)
        {
            // A card already raised in the hand needs no second copy. In either case
            // the finger can still drag the card, but lifting it must not play it.
            if self.hand_touch().is_none() {
                self.features
                    .inspect(&game_hud::hud::inspector::Message::Pin(Some(ObjectId(
                        slot,
                    ))));
                self.routes.zoomed_at = Some(at);
            }
            self.routes.router.suppress_press();
            false
        } else {
            if self.features.screen == Screen::Game
                && self.features.sheet.is_none()
                && source.is_none()
            {
                let view = self.show.shown().map(|update| &update.view);
                self.routes.held_protection =
                    super::inspect::protected_orb_at(view, self.show.table(), at);
            }
            false
        };
        if handled {
            self.cancel_interaction();
        }
    }

    /// Delivers the routed event to the feature using the captured node.
    fn throw_point(&mut self, point: &ScenePoint, primary_down: bool) -> bool {
        use game_hud::prompts::throw::{Layout, Message};

        if primary_down
            && let Some(&Message::Grab(grip)) = point.action().and_then(Action::downcast_ref)
        {
            self.routes.control = Control::Throw;
            self.dispatch(&Action::new(Message::Begin(
                grip,
                point.pointer.position,
                self.table_time(self.now),
            )));
            return true;
        }
        if !matches!(self.routes.control, Control::Throw) {
            return false;
        }
        let pointer = point.pointer;
        if point.captured
            && (pointer.phase == PointerPhase::Move
                || (pointer.phase == PointerPhase::Up && pointer.button == Button::Primary))
        {
            let held = self.features.throw_state().held();
            if let Some(mat) = held {
                let layout = Layout::new(
                    self.show.table().profile(),
                    mat,
                    self.data().pointer.throw,
                    self.settings.font_scale.factor(),
                );
                self.dispatch(&Action::new(Message::Sample(
                    pointer,
                    layout,
                    self.table_time(self.now),
                )));
            }
        }
        true
    }

    fn deliver_point(&mut self, point: &ScenePoint) {
        let pointer = point.pointer;
        // A finger that slides off a menu control gives up its press. A mouse press keeps it
        // and clicks if it is released on the control, as a desktop button does after the
        // pointer leaves it and comes back. A macOS host can also show the pointer away from
        // the control just before a release on it: it reads the cursor's live position before
        // it takes a release that is already waiting.
        if self.menu_location().is_some()
            && (pointer.phase == PointerPhase::Wheel
                || (pointer.phase == PointerPhase::Move
                    && pointer.kind != PointerKind::Mouse
                    && point.captured
                    && point.target.map(|target| target.node)
                        != point.pressed.map(|target| target.node)))
        {
            self.suppress_press();
        }
        if self.console_open() {
            self.console_point(point);
            return;
        }
        if self.bug_open() {
            self.bug_point(point);
            return;
        }
        self.show.pointer_mut().observe(&pointer);
        if self.dismiss_phase_drawer(point) {
            return;
        }
        // A press outside an open context menu dismisses it.
        if pointer.phase == PointerPhase::Down
            && pointer.button == Button::Primary
            && self.features.layer_open
            && self.layer.menu_open()
            && !point.flat.as_ref().is_some_and(|target| target.menu)
        {
            self.suppress_press();
            self.dismiss_menu();
            return;
        }
        // A press away from the buttons beside a Room closes them, and nothing is spent.
        if pointer.phase == PointerPhase::Down
            && pointer.button == Button::Primary
            && self.features.screen == Screen::Game
            && self.features.sheet.is_none()
            && self.features.layer_open
            && point.flat.is_none()
            && (self.features.prompts.answerable_prompt())
                .is_some_and(game_hud::prompts::unlocks_beside)
        {
            self.suppress_press();
            self.click(Click::Button {
                button: ButtonId::Decline,
            });
            return;
        }
        let table = self.features.sheet.is_none();
        if self.features.screen == Screen::Game
            && self.features.sheet.is_none()
            && pointer.phase == PointerPhase::Down
            && pointer.button == Button::Secondary
            && let Some(Target {
                node: Node::Card(slot),
                ..
            }) = point.target
            && let Ok(slot) = u16::try_from(slot)
        {
            self.toggle_pin(ObjectId(slot));
            return;
        }
        if self.sideboard_point(point) {
            return;
        }
        // An established card drag keeps its source as it crosses other features.
        if table && self.held_card_point(point) {
            return;
        }
        if self.scroll_pointer(point) {
            return;
        }
        if self.carry_item(point) || self.slide(point) {
            if !matches!(self.routes.control, Control::TouchSlider(_)) {
                self.routes.scrolling.cancel();
            }
        } else {
            if table
                && self.features.screen == Screen::Game
                && !self.features.opening.shown
                && !self.layer.menu_open()
                && self.features.viewer().open().is_none()
                && pointer.phase == PointerPhase::Up
                && pointer.button == Button::Primary
                && point.captured
                && point.drag.is_none()
                && point.pressed.is_none()
                && point.target.is_none()
            {
                self.tap_table(pointer.position);
            }
            self.press_flat(point);
            if table {
                self.card_point(point);
                self.ability_point(point);
                self.pile_point(point);
            }
        }
        self.hover_flat(point);
        self.suggest_payment(Some(point));
    }

    /// Updates visual hover using the same screen node that receives the pointer.
    pub(super) fn hover_flat(&mut self, point: &ScenePoint) {
        let pointer = &point.pointer;
        if self.menu_location().is_some() && self.focus_shown() {
            return;
        }
        let flat = point.flat.as_ref().filter(|_| point.hovering());
        let hovered = flat.filter(|flat| flat.press.is_some()).map(|flat| flat.id);
        let held = match self.routes.control {
            Control::TouchSlider(id) | Control::Slider(id) if !ends_gesture(pointer) => Some(id),
            Control::Order(carry) if carry.lifted => None,
            _ => self
                .routes
                .router
                .pressed()
                .and_then(|target| match target.node {
                    Node::Control(id) => Some(id),
                    _ => None,
                }),
        };
        self.layer.point_at(hovered, held);
        self.layer.hover_target(
            flat.filter(|flat| flat.role == Role::MenuItem)
                .map(|flat| flat.id),
            flat.filter(|_| self.phase_tip_visible(point))
                .and_then(|flat| Some((flat.tooltip?, flat.id))),
        );
    }

    fn slide(&mut self, point: &ScenePoint) -> bool {
        let pointer = &point.pointer;
        if !point.captured {
            return false;
        }
        let (press, rect) = match (pointer.phase, &self.routes.control) {
            (PointerPhase::Down, _) if pointer.button == Button::Primary => {
                let Some(flat) = &point.flat else {
                    return false;
                };
                let (Some(press), Some(rect)) = (point.action().cloned(), flat.slider) else {
                    return false;
                };
                self.layer.focus(Some(flat.id));
                if pointer.kind == PointerKind::Touch && self.layer.card_slider(flat.id) {
                    self.routes.control = Control::TouchSlider(flat.id);
                    return true;
                }
                self.routes.control = Control::Slider(flat.id);
                (press, rect)
            }
            (_, Control::TouchSlider(id)) => {
                let horizontal = matches!(pointer.phase, PointerPhase::Move | PointerPhase::Up)
                    && point.drag.is_some_and(|drag| {
                        drag.direction == kit_scene::input::Direction::Horizontal
                    });
                let tapped =
                    point.drag.is_none() && point.released_by(|target| target.node).is_some();
                if !(tapped || horizontal) {
                    return true;
                }
                let Some(at) = self.layer.slider(*id) else {
                    return true;
                };
                self.routes.control = Control::Slider(*id);
                at
            }
            (PointerPhase::Move, Control::Slider(id)) => match self.layer.slider(*id) {
                Some(at) => at,
                None => return true,
            },
            (_, Control::Slider(_)) => return true,
            _ => return false,
        };
        self.set_slider(&press, rect, pointer.position.x);
        true
    }

    fn flat_focus(&self, point: &ScenePoint) -> Option<ElementId> {
        let flat = point.flat.as_ref()?;
        if flat.focus || (self.menu_location().is_some() && point.action().is_some()) {
            Some(flat.id)
        } else if self.menu_location().is_none() {
            flat.scroller.map(|(id, _)| id)
        } else {
            None
        }
    }

    /// Applies the captured press to the screen control that owns it.
    pub(super) fn press_flat(&mut self, point: &ScenePoint) {
        let pointer = &point.pointer;
        match pointer.phase {
            PointerPhase::Down if pointer.button == Button::Primary => {
                // Keep text-field focus while an enabled control is pressed: moving focus on
                // Down emits `EndTextEntry`, which hides a mobile keyboard and shrinks the
                // bottom safe area before Up arrives, shifting the control away from the finger.
                if self.layer.edited_id().is_some() && point.action().is_some() {
                    return;
                }
                if let Some(id) = self.flat_focus(point) {
                    self.layer.focus(Some(id));
                    if self.layer.edited_id() == Some(id) {
                        self.routes.control = Control::Field(id);
                        self.press_field(pointer);
                    }
                } else if self.layer.edited_id().is_some() {
                    self.layer.focus(None);
                }
            }
            PointerPhase::Move if self.editing_pointer(point) => {
                self.edit(Edit::Move(pointer.position));
            }
            PointerPhase::Up if pointer.button == Button::Primary => {
                if !self.editing_pointer(point)
                    && point.released_by(|target| target.node).is_some()
                    && let Some(action) = point.action()
                    && Some(action) == self.routes.action.as_ref()
                {
                    if let Some(id) = self.flat_focus(point) {
                        self.layer.focus(Some(id));
                    }
                    self.dispatch(action);
                }
            }
            _ => {}
        }
    }

    fn editing_pointer(&self, point: &ScenePoint) -> bool {
        point.captured
            && matches!(self.routes.control, Control::Field(id) if self.layer.edited_id() == Some(id))
    }
}

fn tray_grid(id: ElementId) -> Option<usize> {
    (TRAY_GRID_IDS..TRAY_CARD_BOX_IDS)
        .contains(&id.0)
        .then(|| (id.0 - TRAY_GRID_IDS) as usize)
}

fn on_screen(target: Option<SceneTarget>) -> bool {
    target.is_some_and(|target| matches!(target.node, Node::Control(_) | Node::Blocked))
}

/// Whether `pointer` ends what the primary pointer was doing: the primary button or a finger
/// coming up, Cancel or Leave.
fn ends_gesture(pointer: &Pointer) -> bool {
    match pointer.phase {
        PointerPhase::Up => pointer.button == Button::Primary,
        PointerPhase::Cancel | PointerPhase::Leave => true,
        PointerPhase::Down
        | PointerPhase::Move
        | PointerPhase::Wheel
        | PointerPhase::Magnify
        | PointerPhase::Rotate => false,
    }
}

/// Whether the pointer may land on `node`: not a held card, nor the card it carries.
fn available(node: &Resolved, carried: Option<ObjectId>) -> bool {
    if node.state.has(StateBits::HELD) {
        return false;
    }
    let Some(card) = carried.filter(|_| node.role == Role::Card) else {
        return true;
    };
    let Ok(slot) = u16::try_from(node.id.0).map(ObjectId) else {
        return true;
    };
    slot != card
}
