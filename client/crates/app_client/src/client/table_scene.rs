//! Which gameplay background the table is drawn in.
//!
//! Each game draws one entry of the catalog when it starts (`Input::GameStarted`), from the
//! game's saved name, so resuming the game draws the same one again and nothing else (a resize,
//! a lost device, a tier change, a new frame) draws again. The console's `background <name>`
//! overrides the draw for the rest of the client session, and `background auto` drops the
//! override, which shows the drawn background again.

use kit_base::table_scene::{TABLE_SCENES, TableScene};

use super::Client;

/// The catalog the client draws from, the background drawn for the current game, and the one the
/// console chose over it.
#[derive(Clone, Copy, Debug)]
pub(super) struct TableScenes {
    catalog: &'static [TableScene],
    drawn: TableScene,
    chosen: Option<TableScene>,
    wheels: [Wheel; 2],
    last_tap: Option<u64>,
    sound: Option<&'static str>,
}

impl Default for TableScenes {
    fn default() -> Self {
        Self::of(TABLE_SCENES)
    }
}

impl TableScenes {
    fn of(catalog: &'static [TableScene]) -> Self {
        Self {
            catalog,
            drawn: TableScene::draw(catalog, None),
            chosen: None,
            wheels: [Wheel::default(); 2],
            last_tap: None,
            sound: None,
        }
    }

    /// The background the table is drawn in now.
    pub(super) fn active(&self) -> TableScene {
        self.chosen.unwrap_or(self.drawn)
    }
}

impl Client {
    /// The same client drawing its backgrounds from `catalog` instead of every registered one,
    /// so that tests can name scenes the renderer does not have.
    ///
    /// # Panics
    ///
    /// When `catalog` is empty.
    #[must_use]
    pub fn with_table_scenes(mut self, catalog: &'static [TableScene]) -> Self {
        self.table_scenes = TableScenes::of(catalog);
        self.show_table_scene();
        self
    }

    /// The background the table is drawn in now: the console's choice, or else the one drawn
    /// for the game.
    #[must_use]
    pub fn table_scene(&self) -> TableScene {
        self.table_scenes.active()
    }

    /// The background drawn for the current game, whatever the console chose.
    #[must_use]
    pub fn drawn_table_scene(&self) -> TableScene {
        self.table_scenes.drawn
    }

    /// The backgrounds the client draws from.
    #[must_use]
    pub fn table_scene_catalog(&self) -> &'static [TableScene] {
        self.table_scenes.catalog
    }

    /// Draws the background for the game called `game` (`Input::GameStarted`).
    pub(super) fn draw_table_scene(&mut self, game: Option<&str>) {
        self.table_scenes.wheels = [Wheel::default(); 2];
        self.table_scenes.sound = None;
        self.table_scenes.last_tap = None;
        self.table_scenes.drawn = TableScene::draw(self.table_scenes.catalog, game);
        self.show_table_scene();
    }

    /// Shows `scene` until told otherwise, or with `None` the background drawn for the game.
    /// A scene outside the catalog changes nothing.
    pub(super) fn choose_table_scene(&mut self, scene: Option<TableScene>) {
        match scene {
            Some(scene) if !self.table_scenes.catalog.contains(&scene) => {}
            chosen => self.table_scenes.chosen = chosen,
        }
        self.show_table_scene();
    }

    /// Puts the active background in the frame, which keeps it from one frame to the next.
    fn show_table_scene(&mut self) {
        self.frame.table_scene = self.table_scenes.active();
    }
}

/// A tap adds a bounded amount of travel. Friction consumes the remaining
/// travel exponentially, independently of how often the host draws.
#[derive(Clone, Copy, Debug, Default)]
struct Wheel {
    at: u64,
    angle: f32,
    remaining: f32,
}

impl Wheel {
    fn advance(&mut self, now: u64) {
        let elapsed = core::time::Duration::from_nanos(now.saturating_sub(self.at));
        self.at = now;
        let left = self.remaining * (-4. * elapsed.as_secs_f32()).exp();
        self.angle = (self.angle + (self.remaining - left)) % std::f32::consts::TAU;
        self.remaining = if left < 0.001 { 0. } else { left };
    }
}

impl Client {
    /// Called only for a press the game and the flat controls left unused.
    pub(super) fn tap_table(&mut self, point: glam::Vec2) {
        let scene = &mut self.table_scenes;
        if scene.active() != TableScene::OBSERVATORY
            || scene
                .last_tap
                .is_some_and(|at| self.now.saturating_sub(at) < 100_000_000)
        {
            return;
        }
        let Some(floor) = self.frame.draws[..self.frame.opaque as usize]
            .iter()
            .find(|d| d.is_tabletop())
        else {
            return;
        };
        scene.last_tap = Some(self.now);
        let table = self.show.table();
        let camera = table.camera();
        let (scale, shift, _) = kit_frame::frame::clockwork_fit(camera.view_projection);
        let z = floor.model[11];
        let p = camera.on_plane(point, z).truncate();
        let hub = glam::Vec2::new(
            p.x.signum() * (kit_frame::frame::CLOCKWORK_AXLE + shift) * scale,
            0.,
        );
        let shared = floor.cradle();
        if p.distance(hub) <= 62. * scale && shared.is_none_or(|c| c.x.signum() != p.x.signum()) {
            scene.sound = Some("chip");
            if !self.frame.reduced_motion() {
                let wheel = &mut scene.wheels[usize::from(p.x > 0.)];
                wheel.advance(self.now);
                wheel.remaining = (wheel.remaining + 1.6).min(3.);
            }
        } else {
            scene.sound = Some("tap");
        }
    }
}

impl TableScenes {
    pub(super) fn write(&mut self, now: u64, builder: &mut kit_frame::frame::FrameBuilder) {
        if let Some(name) = self.sound.take() {
            builder.sound(kit_frame::frame::Sound {
                id: game_play::sound::id(name),
                theirs: false,
            });
        }
        for wheel in &mut self.wheels {
            if builder.reduced_motion() {
                wheel.remaining = 0.;
            } else if wheel.remaining > 0. {
                wheel.advance(now);
                builder.animate_ambient();
            }
        }
        builder.winding(self.wheels.map(|w| w.angle));
    }
}
