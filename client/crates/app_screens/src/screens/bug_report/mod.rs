//! The report's capture, region selection, description and save lifecycle.

mod view;

pub use view::compose;

use game_table::profiles::Profile;
use game_table::table::Window;
use game_table::words::Words;
use glam::Vec2;
use kit_base::data::profiles::BugScreen;
use kit_base::data::profiles::SlotName;
use kit_base::tokens::size;
use kit_frame::frame::Wake;
use kit_scene::{Context, Feature};
use kit_ui::element::Element;
use kit_ui::input::{Button, Insets, Pointer, PointerPhase, Rect, Size};
use kit_ui::widgets::FieldState;

pub const DESCRIPTION: &str = "description";

const CLICK: f32 = size::BUG_CLICK;
const SAVED: u64 = 900_000_000;
// The host reads back one of the first two frames after the report opens, after it sees
// the FreezeFrame request. The client draws both as the frame that was on screen when the
// report opened (`State::holds_picture`), so neither includes the report.
const CAPTURE_FRAMES: u8 = 2;

pub struct BugReport;

#[derive(Clone, Debug, PartialEq)]
pub enum BugStage {
    Capturing {
        drawn: u8,
        whole: bool,
    },
    Select {
        drag: Option<Rect>,
    },
    Describe {
        region: Rect,
        saving: bool,
        error: Option<String>,
    },
    Saved {
        region: Rect,
        close_at: Option<u64>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PanelDrag {
    grab_offset: Vec2,
    size: Size,
}

#[derive(Debug)]
pub struct State {
    pub stage: BugStage,
    pub screen_open: bool,
    ai: bool,
    description: String,
    frozen: Option<u64>,
    behind: u64,
    from: Option<Vec2>,
    panel_origin: Option<Vec2>,
    panel_size: Size,
    panel_drag: Option<PanelDrag>,
    selection_window: Size,
}

impl Default for State {
    fn default() -> Self {
        Self {
            stage: BugStage::Capturing {
                drawn: 0,
                whole: false,
            },
            screen_open: false,
            ai: false,
            description: String::new(),
            frozen: None,
            behind: 0,
            from: None,
            panel_origin: None,
            panel_size: Size::default(),
            panel_drag: None,
            selection_window: Size::default(),
        }
    }
}

impl State {
    /// The table clock pauses while the report is open.
    #[must_use]
    pub fn table_time(&self, now: u64) -> u64 {
        self.frozen.unwrap_or(now.saturating_sub(self.behind))
    }

    #[must_use]
    pub fn frame_time(&self, table: u64) -> u64 {
        table + self.behind
    }

    /// Whether the next frame is one the host may read back for the report's picture, which
    /// shows the screen as it was when the report opened.
    #[must_use]
    pub fn holds_picture(&self) -> bool {
        matches!(self.stage, BugStage::Capturing { drawn, .. } if drawn < CAPTURE_FRAMES)
    }

    /// Whether the player is currently dragging the desktop description panel.
    #[must_use]
    pub fn dragging_panel(&self) -> bool {
        self.panel_drag.is_some()
    }

    #[must_use]
    pub fn wake(&self) -> Wake {
        match self.stage {
            // A save in flight is work that has not finished: a script's `still` must wait for
            // it, because the report cannot be opened again until "Saved" has closed.
            BugStage::Capturing { .. }
            | BugStage::Describe { saving: true, .. }
            | BugStage::Saved { close_at: None, .. } => Wake::Now,
            BugStage::Saved {
                close_at: Some(at), ..
            } => Wake::At(at),
            _ => Wake::Never,
        }
    }

    fn choose(&mut self, region: Rect, window: Rect, context: &mut Effects<'_>) {
        self.selection_window = Size {
            width: window.width,
            height: window.height,
        };
        self.stage = BugStage::Describe {
            region,
            saving: false,
            error: None,
        };
        context.request(Request::FocusDescription);
    }

    fn drag(&mut self, pointer: &Pointer, window: Rect, context: &mut Effects<'_>) -> bool {
        let primary = pointer.button == Button::Primary;
        let at = pointer.position;
        match (pointer.phase, self.from) {
            (PointerPhase::Down, _) if primary => {
                self.from = Some(at);
                self.stage = BugStage::Select {
                    drag: Some(span(at, at)),
                };
            }
            (PointerPhase::Move, Some(from)) => {
                self.stage = BugStage::Select {
                    drag: Some(span(from, at)),
                };
            }
            (PointerPhase::Up, Some(from)) if primary => {
                self.from = None;
                let region = span(from, at);
                let click = region.width < CLICK || region.height < CLICK;
                self.choose(if click { window } else { region }, window, context);
            }
            (PointerPhase::Cancel | PointerPhase::Leave, Some(_)) => {
                self.from = None;
                self.stage = BugStage::Select { drag: None };
            }
            _ => return false,
        }
        true
    }

    fn drag_panel(&mut self, pointer: &Pointer, panel: Option<Rect>, available: Rect) -> bool {
        let primary = pointer.button == Button::Primary;
        let at = pointer.position;
        match (pointer.phase, self.panel_drag) {
            (PointerPhase::Down, _) if primary => {
                let Some(rect) = panel else {
                    return false;
                };
                self.panel_size = Size {
                    width: rect.width,
                    height: rect.height,
                };
                self.panel_drag = Some(PanelDrag {
                    grab_offset: at - Vec2::new(rect.x, rect.y),
                    size: self.panel_size,
                });
                true
            }
            (PointerPhase::Move, Some(drag)) => {
                let raw = at - drag.grab_offset;
                self.panel_origin = Some(clamp_panel_origin(raw, drag.size, available));
                true
            }
            (PointerPhase::Up, Some(_)) if primary => {
                self.panel_drag = None;
                true
            }
            (PointerPhase::Cancel | PointerPhase::Leave, Some(_)) => {
                self.panel_drag = None;
                true
            }
            _ => false,
        }
    }

    fn save(&mut self, context: &mut Effects<'_>) -> bool {
        let BugStage::Describe {
            region,
            saving: false,
            ..
        } = self.stage
        else {
            return false;
        };
        if self.description.trim().is_empty() {
            return false;
        }
        self.stage = BugStage::Describe {
            region,
            saving: true,
            error: None,
        };
        context.request(Request::Save {
            description: self.description.clone(),
            ai: self.ai,
            region,
            window: self.selection_window,
        });
        true
    }

    fn tick(&mut self, now: u64, window: Rect, context: &mut Effects<'_>) -> bool {
        match self.stage {
            BugStage::Capturing { drawn, whole } if drawn < CAPTURE_FRAMES => {
                self.stage = BugStage::Capturing {
                    drawn: drawn + 1,
                    whole,
                };
            }
            BugStage::Capturing { whole, .. } => {
                if whole {
                    self.choose(window, window, context);
                } else {
                    self.stage = BugStage::Select { drag: None };
                }
                return true;
            }
            BugStage::Saved {
                region,
                close_at: None,
            } => {
                self.stage = BugStage::Saved {
                    region,
                    close_at: Some(now + SAVED),
                };
            }
            BugStage::Saved {
                close_at: Some(at), ..
            } if now >= at => {
                context.request(Request::Close);
            }
            _ => {}
        }
        false
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    Open,
    Close,
    Opened {
        now: u64,
        screen_open: bool,
    },
    Closed(u64),
    Tick {
        now: u64,
        window: Rect,
    },
    Drag {
        pointer: Pointer,
        window: Rect,
    },
    DragPanel {
        pointer: Pointer,
        panel: Option<Rect>,
        available: Rect,
    },
    Whole(Rect),
    Ai,
    Description(String),
    Save,
    Saved(Result<(), String>),
}

pub enum Request {
    Open,
    Close,
    FreezeFrame,
    FocusDescription,
    ClearFocus,
    Save {
        description: String,
        ai: bool,
        region: Rect,
        window: Size,
    },
}

type Effects<'a> = Context<'a, std::convert::Infallible, Request>;

/// The resolved profile slots and dimensions used by the report's view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    metrics: Option<BugScreen>,
    hint: Option<Rect>,
    sheet: Option<Rect>,
    tools: Option<Rect>,
    safe_area: Insets,
    target: f32,
}

impl Layout {
    #[must_use]
    pub fn new(profile: Profile<'_>) -> Self {
        Self {
            metrics: profile.data().screen.map(|screen| screen.bug),
            hint: profile.slot(SlotName::BugHint).map(|slot| slot.rect),
            sheet: profile.slot(SlotName::BugSheet).map(|slot| slot.rect),
            tools: profile.slot(SlotName::BugTools).map(|slot| slot.rect),
            safe_area: profile.window().visible_insets(),
            target: profile.data().checks.target_points,
        }
    }

    /// Whether the current profile lays out the bug report as a phone bottom sheet rather than
    /// a movable desktop panel.
    #[must_use]
    pub fn is_sheet(&self) -> bool {
        self.sheet.is_some() && self.metrics.is_some()
    }

    /// The area of `window` clear of top and bottom safe insets (such as a camera notch or
    /// on-screen keyboard) where the panel may stand.
    #[must_use]
    pub fn available(&self, window: Rect) -> Rect {
        let safe = self.safe_area;
        Rect {
            x: 0.0,
            y: safe.top,
            width: window.width,
            height: (window.height - safe.top - safe.bottom).max(0.0),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Inputs {
    pub window: Window,
    /// Turns the report's messages into text.
    pub words: Words,
    pub layout: Layout,
    pub description: FieldState,
}

impl Feature for BugReport {
    const SOURCE: &'static str = file!();

    type State = State;
    type Message = Message;
    type Inputs<'a> = Inputs;
    type ViewKey = Inputs;
    type Command = std::convert::Infallible;
    type Request = Request;

    fn update(state: &mut State, message: &Message, context: &mut Effects<'_>) -> bool {
        match message {
            Message::Open => context.request(Request::Open),
            Message::Close => context.request(Request::Close),
            Message::Opened { now, screen_open } => {
                *state = State {
                    screen_open: *screen_open,
                    frozen: Some(state.table_time(*now)),
                    behind: state.behind,
                    ..State::default()
                };
                context.request(Request::FreezeFrame);
                return true;
            }
            Message::Closed(now) => {
                state.panel_drag = None;
                if let Some(frozen) = state.frozen.take() {
                    state.behind = now.saturating_sub(frozen);
                }
            }
            Message::Tick { now, window } => return state.tick(*now, *window, context),
            Message::Drag { pointer, window } => return state.drag(pointer, *window, context),
            Message::DragPanel {
                pointer,
                panel,
                available,
            } => return state.drag_panel(pointer, *panel, *available),
            Message::Whole(window) => match state.stage {
                BugStage::Capturing { ref mut whole, .. } => *whole = true,
                BugStage::Select { .. } => {
                    state.choose(*window, *window, context);
                    return true;
                }
                _ => {}
            },
            Message::Ai => {
                state.ai = !state.ai;
                return true;
            }
            Message::Description(text) => state.description.clone_from(text),
            Message::Save => return state.save(context),
            Message::Saved(result) => {
                let BugStage::Describe {
                    region,
                    saving: true,
                    ..
                } = state.stage
                else {
                    return false;
                };
                state.stage = match result {
                    Ok(()) => {
                        state.panel_drag = None;
                        context.request(Request::ClearFocus);
                        BugStage::Saved {
                            region,
                            close_at: None,
                        }
                    }
                    Err(error) => BugStage::Describe {
                        region,
                        saving: false,
                        error: Some(error.clone()),
                    },
                };
                return true;
            }
        }
        false
    }

    fn view_key(_: &State, inputs: &Inputs) -> Inputs {
        inputs.clone()
    }

    fn view(state: &State, inputs: Inputs) -> Element {
        view::overlay(state, inputs)
    }
}

#[must_use]
pub fn whole_window(size: Size) -> Rect {
    Rect {
        x: 0.0,
        y: 0.0,
        width: size.width,
        height: size.height,
    }
}

pub(super) fn clamp_panel_origin(origin: Vec2, size: Size, available: Rect) -> Vec2 {
    let max_x = (available.right() - size.width).max(available.x);
    let max_y = (available.bottom() - size.height).max(available.y);
    Vec2::new(
        origin.x.clamp(available.x, max_x),
        origin.y.clamp(available.y, max_y),
    )
}

fn span(a: Vec2, b: Vec2) -> Rect {
    let (low, high) = (a.min(b), a.max(b));
    Rect {
        x: low.x,
        y: low.y,
        width: high.x - low.x,
        height: high.y - low.y,
    }
}
