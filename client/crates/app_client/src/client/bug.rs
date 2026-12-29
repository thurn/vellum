//! Connects the report's messages and paused clock to the table and input routing.

use super::features::BUG_REPORT;
use super::menu::Location;
use super::{Client, input::ScenePoint};
use app_screens::screens::Sheet;
use app_screens::screens::bug_report::{BugStage, Layout, Message, whole_window};
use glam::Vec2;
use kit_frame::frame::Wake;
use kit_scene::input::KeyResponse;
use kit_ui::input::{Button, Key, KeyCode, KeyPhase, Modifiers, Pointer, PointerPhase, Rect};

impl Client {
    /// Whether the bug report is open.
    pub(super) fn bug_open(&self) -> bool {
        self.features.sheet == Some(Sheet::BugReport)
    }

    /// Whether the table's floats (life totals, pile counts, notices and the gear) show.
    /// The report captures the frozen table. Consent comes before play,
    /// so the life totals and gear must wait with the opening hand.
    pub(super) fn table_shown(&self) -> bool {
        matches!(self.features.sheet, None | Some(Sheet::BugReport))
    }

    /// Whether the prompt's marks and the screen show as the table stands: as they stood when
    /// the report froze it, while it is open.
    pub(super) fn table_open(&self) -> bool {
        if self.bug_open() {
            self.features.bug().screen_open
        } else if self.console_open() {
            self.features.console().screen_open
        } else {
            self.features.layer_open
        }
    }

    /// Whether the report froze the table while a script played, so that the screen's prompt,
    /// which waits for the table, was not drawn. The rest of the screen, such as the life orbs
    /// and the step icons, still shows under the report, as it did in the frozen frame
    /// (`table_open`). Such a screen takes no keys while the report is open.
    pub(super) fn bug_froze_closed_screen(&self) -> bool {
        self.bug_open() && !self.features.bug().screen_open
    }

    /// While the report takes its picture, the client gives the host the frame that was on
    /// screen when the report opened, unchanged, instead of building a new one. Opening the
    /// report clears focus and hover and freezes the table, so a frame built afterwards could
    /// lose a highlight, a tooltip or a popup that the player was reporting. The host reads
    /// back one of these frames for the report's picture and keeps its element tree. Their
    /// sounds already played, so they are dropped. Says whether the frame was held. With the
    /// last of them, the held frame is kept beneath the frames to come
    /// (`keep_bug_picture_under`).
    pub(super) fn hold_bug_picture(&mut self, now: u64) -> bool {
        if !self.bug_open() || !self.features.bug().holds_picture() || now < self.now {
            return false;
        }
        self.now = now;
        self.update_bug(&Message::Tick {
            now,
            window: whole_window(self.window.size),
        });
        self.frame.sounds.clear();
        if !self.features.bug().holds_picture() {
            self.keep_bug_picture_under();
        }
        true
    }

    /// Keeps the frame the report's picture was taken of, the client's last one, beneath the
    /// frames to come (`Frame::under`), so that the report's overlay is drawn over exactly what
    /// the picture shows while it is open. A frame that still waits for
    /// glyphs or icons (`Frame::undrawn`) is not held, and the report draws over the table
    /// built afresh as before: held, it would lack them for as long as the report is open. Only
    /// a page whose host has not delivered assets yet (such as a client test with no host) opens
    /// the report over such a frame.
    fn keep_bug_picture_under(&mut self) {
        if !self.frame.draws.is_empty() && self.frame.undrawn.is_empty() {
            let mut held = self.frame.clone();
            held.sounds.clear();
            held.under = None;
            self.frame.under = Some(Box::new(held));
        }
    }

    /// Opens `sheet` over the screen, or closes the open one. Opening the bug report freezes
    /// the table and asks the host for its picture; closing it lets the table play on and
    /// brings back the Settings sheet it opened over. Cmd+B while the report is open does
    /// nothing.
    pub(super) fn set_sheet(&mut self, sheet: Option<Sheet>) {
        if self.change_sheet(sheet) {
            self.show_screen();
        }
    }

    /// Changes the route before the caller composes the new screen. The Analytics prompt
    /// only closes, except for the bug report, which opens over it and closes back to it: no
    /// other sheet takes its place before it is answered.
    pub(super) fn change_sheet(&mut self, sheet: Option<Sheet>) -> bool {
        let was = self.bug_open();
        let opening = sheet == Some(Sheet::BugReport);
        let asking = self.features.sheet == Some(Sheet::Analytics);
        if (was && opening) || (asking && sheet.is_some() && !opening) {
            return false;
        }
        let mut sheet = sheet;
        if was {
            self.cancel_menu_press();
            self.update_bug(&Message::Closed(self.now));
            self.layer.focus(None);
            self.features.bug_inspected = None;
            self.frame.under = None;
            if sheet.is_none() {
                sheet = self.features.bug_over.take();
            }
            self.features.bug_over = None;
        }
        if opening {
            // The report captures Settings, the game menu or the Analytics prompt as they stand and closes
            // back to them.
            self.features.bug_over = self.features.sheet.filter(|open| {
                matches!(open, Sheet::Settings | Sheet::Analytics | Sheet::GameMenu)
            });
        }
        if sheet.is_none() && matches!(self.menu_location(), Some(Location::Game(_))) {
            // The game menu and Settings borrow the Start menu's navigation while they are open
            // over a game. Left in place under the table, it kept taking the table's presses.
            self.cancel_menu_press();
            self.features.menu = None;
        }
        self.features.sheet = sheet;
        // Closing or changing the sheet closes the settings' lists and the game menu's
        // question, unless the report opens over a sheet or closes back to it.
        let kept = opening || (was && matches!(sheet, Some(Sheet::Settings | Sheet::GameMenu)));
        if !kept {
            self.features.reset_sheet();
            self.clear_input_section();
        }
        if opening {
            self.on_bug_report_opened();
            self.features.bug_inspected = self.hovered_slot();
            // The menu records the opener just before mounting the report.
            if self.menu_location().is_none() {
                self.layer.focus(None);
            }
            self.update_bug(&Message::Opened {
                now: self.now,
                screen_open: self.features.layer_open,
            });
        }
        true
    }

    /// Advances report capture or dismissal and returns the paused table clock.
    pub(super) fn bug_frame(&mut self, now: u64) -> u64 {
        if self.bug_open()
            && self.update_bug(&Message::Tick {
                now,
                window: whole_window(self.window.size),
            })
        {
            self.show_screen();
        }
        self.features.bug().table_time(now)
    }

    /// When the next frame is needed for the table, whose time is `table`, and for the report:
    /// at once while the picture is being taken, never for a frozen table, and when "Saved"
    /// closes.
    pub(super) fn bug_wake(&self, table: u64) -> Wake {
        if self.bug_open() {
            return self.features.bug().wake();
        }
        if self.console_open() {
            return Wake::Never;
        }
        match self.show.wake(table) {
            Wake::At(at) => Wake::At(
                self.features
                    .console()
                    .frame_time(self.features.bug().frame_time(at)),
            ),
            wake => wake,
        }
    }

    /// When the next thing that waits for a time acts, with nothing animating: the bug report's
    /// own (`bug_wake`), a tooltip waiting for the pointer to rest, a finger held still or
    /// waiting to pick a card up, and the word a refused click put under a permanent going.
    pub(super) fn timed_wake(&self, table: u64) -> Wake {
        let wake = self.bug_wake(table).or_at(self.layer.tip_due());
        let table_due = if self.bug_open() || self.console_open() {
            None
        } else {
            self.features
                .opening
                .spin_due()
                .into_iter()
                .chain(self.features.result_intro.due())
                .min()
                .map(|at| {
                    self.features
                        .console()
                        .frame_time(self.features.bug().frame_time(at))
                })
        };
        wake.or_at(self.gesture_due())
            .or_at(self.features.inspector().notice_until())
            .or_at(table_due)
            .or_at(self.update_notice_due())
    }

    /// A pointer event while the report is open: nothing reaches the table. While a region is
    /// being chosen, a drag outside the tools draws it, and a release chooses it (a click, the
    /// whole window); while the bug is described on desktop, dragging the panel's chrome moves
    /// it within the window bounds; otherwise the pointer presses the report's controls.
    pub(super) fn bug_point(&mut self, point: &ScenePoint) {
        match self.features.bug().stage {
            BugStage::Capturing { .. } => return,
            BugStage::Select { .. } => {
                if !self.drag_region(point) {
                    self.press_flat(point);
                }
            }
            BugStage::Describe { .. } => {
                if self.features.bug().dragging_panel() {
                    self.drag_panel(point);
                    return;
                }
                if !self.scroll_pointer(point) && !self.drag_panel(point) {
                    self.press_flat(point);
                }
            }
            BugStage::Saved { .. } => {
                if !self.scroll_pointer(point) {
                    self.press_flat(point);
                }
            }
        }
        self.hover_flat(point);
    }

    /// Repositions the desktop description panel while dragged by its non-interactive chrome.
    /// Returns whether the pointer event was claimed by the panel drag.
    fn drag_panel(&mut self, point: &ScenePoint) -> bool {
        let layout = Layout::new(self.show.table().profile());
        if layout.is_sheet() {
            return false;
        }
        let pointer = &point.pointer;
        let panel = if self.features.bug().dragging_panel() {
            None
        } else {
            if pointer.phase != PointerPhase::Down || pointer.button != Button::Primary {
                return false;
            }
            if point
                .flat
                .as_ref()
                .is_some_and(|target| target.press.is_some() || target.focus)
            {
                return false;
            }
            let Some(rect) = self.bug_panel_rect() else {
                return false;
            };
            if !rect.contains(pointer.position) {
                return false;
            }
            Some(rect)
        };
        let available = layout.available(whole_window(self.window.size));
        if !self.update_bug(&Message::DragPanel {
            pointer: *pointer,
            panel,
            available,
        }) {
            return false;
        }
        self.layer.point_at(None, None);
        self.show_screen();
        true
    }

    /// The screen-space bounds of the report's dialog panel in the current resolved frame.
    fn bug_panel_rect(&self) -> Option<Rect> {
        let bug_index = self
            .frame
            .resolved
            .iter()
            .rposition(|element| self.frame.name(element.name) == "bug report")?
            as u32;
        let container_index = self.frame.resolved.iter().position(|element| {
            element.parent == bug_index && self.frame.name(element.name) == "panel"
        })? as u32;
        let panel = self
            .frame
            .resolved
            .iter()
            .find(|element| element.parent == container_index)?;
        let min = panel
            .corners
            .into_iter()
            .reduce(Vec2::min)
            .unwrap_or(Vec2::ZERO);
        let max = panel
            .corners
            .into_iter()
            .reduce(Vec2::max)
            .unwrap_or(Vec2::ZERO);
        Some(Rect {
            x: min.x,
            y: min.y,
            width: max.x - min.x,
            height: max.y - min.y,
        })
    }

    /// Draws or chooses the region `pointer` drags out, unless it went down on a tool.
    /// Returns whether it did.
    fn drag_region(&mut self, point: &ScenePoint) -> bool {
        let pointer = &point.pointer;
        if pointer.phase == PointerPhase::Down
            && pointer.button == Button::Primary
            && point
                .flat
                .as_ref()
                .is_some_and(|target| target.press.is_some())
        {
            return false;
        }
        self.update_region_drag(*pointer)
    }

    /// Drops the selection started by the first finger when a second finger cancels its press.
    pub(super) fn bug_cancel_selection(&mut self, pointer: Pointer) {
        if self.bug_open()
            && matches!(
                self.features.bug().stage,
                BugStage::Select { drag: Some(_) }
            )
        {
            self.update_region_drag(Pointer {
                phase: PointerPhase::Cancel,
                ..pointer
            });
        }
    }

    fn update_region_drag(&mut self, pointer: Pointer) -> bool {
        if !self.update_bug(&Message::Drag {
            pointer,
            window: whole_window(self.window.size),
        }) {
            return false;
        }
        self.show_screen();
        true
    }

    /// Chooses the whole window, waiting for the frozen picture if capture is still in progress.
    pub(super) fn bug_take_whole_window(&mut self) {
        if self.update_bug(&Message::Whole(whole_window(self.window.size))) {
            self.show_screen();
        }
    }

    /// A key while the report is open. Escape closes it. While the picture is taken or a region
    /// chosen, Space or Return takes the whole window and every other key is swallowed. While
    /// the bug is described, Cmd+Return submits, Tab and Return move the focus and press as
    /// usual, the description field takes what it types, and every other key is swallowed, so
    /// that none reaches the screen under the report. Returns whether the key means nothing
    /// else.
    pub(super) fn bug_key(&mut self, key: Key) -> bool {
        if !self.bug_open() {
            return false;
        }
        let first = key.phase == KeyPhase::Down;
        if key.code == KeyCode::Escape {
            if first {
                self.set_sheet(None);
            }
            return true;
        }
        match self.features.bug().stage {
            BugStage::Capturing { .. } | BugStage::Select { .. } => {
                let plain = key.modifiers == Modifiers::default();
                if first && plain && matches!(key.code, KeyCode::Space | KeyCode::Enter) {
                    self.bug_take_whole_window();
                }
                true
            }
            BugStage::Describe { .. } => {
                // The report's own keys (Cmd+Return saves it) come first.
                if let Some(response) = self.feature_shortcut(BUG_REPORT, key) {
                    if let KeyResponse::Action(action) = response {
                        self.dispatch(&action);
                    }
                    return true;
                }
                // Enter in the description sends the report, as the send button does (and does
                // nothing while that button is disabled). Shift+Enter breaks the line, which the
                // field does itself. Enter while an input method composes commits the composition.
                if key.code == KeyCode::Enter
                    && !key.modifiers.shift
                    && self.layer.edited_id().is_some()
                    && !self.layer.editing_composing()
                {
                    if first {
                        self.update_bug(&Message::Save);
                        self.show_screen();
                    }
                    return true;
                }
                if self.layer.edited_id().is_some() && key.code != KeyCode::Tab {
                    self.field_key(key);
                    return true;
                }
                match key.code {
                    KeyCode::Tab => self
                        .layer
                        .move_focus(!key.modifiers.shift, self.features.layer_open),
                    KeyCode::Enter if first => {
                        if let Some(press) = self.layer.focused_press(self.features.layer_open) {
                            self.dispatch(&press);
                        }
                    }
                    _ => {
                        self.scroll_key(key);
                    }
                }
                true
            }
            BugStage::Saved { .. } => true,
        }
    }
}
