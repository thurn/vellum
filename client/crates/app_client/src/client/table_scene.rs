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
