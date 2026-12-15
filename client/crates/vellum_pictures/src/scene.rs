//! Adapts the inspector's scenes to the offscreen host's asset interface.

use std::ops::{Deref, DerefMut};

use kit_base::data::lighting::Lighting;
use kit_frame::frame::Frame;
use vellum_host::{Assets, Headless, HeadlessPage};
use vellum_inspect::scene::Scene;
use vellum_render::Renderer;

pub(crate) type SceneHost = Headless<PictureScene>;

pub(crate) struct PictureScene {
    scene: Scene,
}

impl PictureScene {
    pub(crate) fn new(scene: Scene) -> Self {
        Self { scene }
    }
}

impl Deref for PictureScene {
    type Target = Scene;

    fn deref(&self) -> &Scene {
        &self.scene
    }
}

impl DerefMut for PictureScene {
    fn deref_mut(&mut self) -> &mut Scene {
        &mut self.scene
    }
}

impl HeadlessPage for PictureScene {
    fn with_host_atlas(self) -> Self {
        Self::new(self.scene.with_host_atlas())
    }

    fn scale(&self) -> f32 {
        self.scene.scale()
    }

    fn lighting(&self) -> Lighting {
        self.scene.data().lighting
    }

    fn replay_font(&self) -> Option<std::sync::Arc<Vec<u8>>> {
        self.scene.replay_font()
    }

    fn frame(&mut self) -> &Frame {
        self.scene.frame()
    }

    fn prepare_assets(&mut self, assets: &mut Assets, renderer: &mut Renderer) {
        match &mut self.scene {
            Scene::Recording(page) => page.prepare_assets(assets, renderer),
            story @ Scene::Story(_) => {
                let data = story.story_data().cloned().expect("a story has its tuning");
                let (scale, wanted) = (story.scale(), story.wanted_glyphs());
                assets.settle_glyphs(renderer, &data, scale, wanted, |ready| {
                    story.give_glyphs(ready);
                });
            }
        }
    }
}
