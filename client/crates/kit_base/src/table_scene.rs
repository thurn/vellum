//! The finished gameplay backgrounds, by stable name.
//!
//! The renderer builds one scene per name (`vellum_render`), the client draws one per game
//! (`TableScenes` in `app_client`), and the developer console lists and selects them by the same
//! names. A name never changes once a scene ships, because a game's draw and a console command
//! refer to it.

/// One registered gameplay background, named by its stable key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TableScene(&'static str);

impl TableScene {
    /// The clockwork observatory table (`vellum_render/src/enhanced/observatory.rs`).
    pub const OBSERVATORY: Self = Self("observatory");

    /// A background named `name`. Only the entries of [`TABLE_SCENES`] render; tests build others
    /// to exercise selection over a catalog of their own.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    /// The stable key the console and saves use.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.0
    }

    /// The entry of `catalog` named `name`, if any.
    #[must_use]
    pub fn named(catalog: &[Self], name: &str) -> Option<Self> {
        catalog.iter().copied().find(|scene| scene.0 == name)
    }

    /// The entry of `catalog` drawn for the game called `identity`: a hash of the name, so the
    /// same game always gets the same background and the draw takes nothing from the game's
    /// own random numbers. A game without a name (a recording, a story, a guest's view of a
    /// hosted game) gets the first entry, so headless views stay the same from run to run.
    ///
    /// # Panics
    ///
    /// When `catalog` is empty.
    #[must_use]
    pub fn draw(catalog: &[Self], identity: Option<&str>) -> Self {
        let Some(identity) = identity else {
            return catalog[0];
        };
        // FNV-1a, which is stable across Rust versions and platforms, unlike `DefaultHasher`.
        let hash = identity
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
            });
        let len = catalog.len() as u64;
        catalog[usize::try_from(hash % len).unwrap_or(0)]
    }
}

impl Default for TableScene {
    fn default() -> Self {
        TABLE_SCENES[0]
    }
}

/// Every gameplay background the renderer can draw, in the order the console lists them. A
/// game draws among all of them.
pub const TABLE_SCENES: &[TableScene] = &[TableScene::OBSERVATORY];
