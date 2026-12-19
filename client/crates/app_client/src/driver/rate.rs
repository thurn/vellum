//! Drawing a recording at fewer instants: the check pass draws a frame only at its check
//! times, once each, and relies on the client's frame being a function of the clock and the
//! inputs alone (docs/vellum-3d.md, "Determinism"). [`Page::drawing_rate_differences`] tests that
//! property on one recording.

use kit_frame::frame::Frame;

use super::{Mode, Page};

/// The most times `Page::frame_once` draws again with glyphs the frame asked for.
const GLYPH_DRAWS: usize = 3;

impl Page {
    /// The frame at `self.now`, drawn once: the frame `render` drew, with the stub glyphs it
    /// asked for given and drawn again only while it asks for more, as text that the glyphs
    /// let it lay out can ask for others.
    pub(super) fn frame_once(&mut self) -> &Frame {
        self.render();
        for _ in 0..GLYPH_DRAWS {
            if !(self.stub_atlas && self.deliver_stub_glyphs()) {
                break;
            }
            let _ = self.client.frame(self.now);
        }
        self.render_state = super::RenderState::Clean;
        self.client.last_frame()
    }

    /// Plays the recording twice to its end and compares the frames at every time the check
    /// pass draws: once drawn at every tick of the clock and twice at each instant, as a
    /// player's display draws it, and once drawn only at those times, once each. Returns a line
    /// for each element that differs, empty when the client's frame depends only on its clock
    /// and inputs.
    #[must_use]
    pub fn drawing_rate_differences(&self) -> Vec<String> {
        let (played, end) = self.played();
        let times = self.check_schedule(&played, end, Mode::AtCheckTimes).all;
        let mut every = self.fresh(true);
        every.set_looking(true);
        let mut sparse = self.fresh(true);
        sparse.set_looking(true);
        sparse.stops = super::Stops::Events;
        let mut differences = Vec::new();
        for &t in &times {
            every.advance_to(t);
            sparse.advance_to(t);
            let a = every.frame().clone();
            let b = sparse.frame_once();
            compare(t, &a, b, &mut differences);
        }
        differences
    }
}

/// Adds a line to `out` for each element of `a` and `b` that differs, matched by id.
fn compare(at: u64, a: &Frame, b: &Frame, out: &mut Vec<String>) {
    let ms = at as f64 / 1e6;
    if a.resolved.len() != b.resolved.len() {
        out.push(format!(
            "{ms:.1} ms: {} elements against {}",
            a.resolved.len(),
            b.resolved.len()
        ));
    }
    for x in &a.resolved {
        let name = a.name(x.name);
        let Some(y) = b.resolved.iter().find(|y| y.id == x.id) else {
            out.push(format!("{ms:.1} ms: {name} only when drawn at every tick"));
            continue;
        };
        let mut fields = Vec::new();
        if x.state != y.state {
            fields.push(format!("state {:?} against {:?}", x.state, y.state));
        }
        if (x.opacity - y.opacity).abs() > 1e-6 {
            fields.push(format!("opacity {} against {}", x.opacity, y.opacity));
        }
        if x.corners != y.corners {
            fields.push(format!("corners {:?} against {:?}", x.corners, y.corners));
        }
        if x.pose != y.pose || x.clip != y.clip || (x.depth - y.depth).abs() > 1e-6 {
            fields.push("pose, clip or depth".to_owned());
        }
        if x.interactive != y.interactive || x.face != y.face || x.count != y.count {
            fields.push("interactive, face or count".to_owned());
        }
        if a.name(x.name) != b.name(y.name) || x.role != y.role || x.place != y.place {
            fields.push(format!("name or place: {}", b.name(y.name)));
        }
        if !fields.is_empty() {
            out.push(format!("{ms:.1} ms: {name}: {}", fields.join("; ")));
        }
    }
}
