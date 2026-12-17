//! The gallery creates a story player when a player chooses a row.

use super::{Client, Features, Mounted, ViewInputs};
use app_screens::screens::{
    gallery::{self, GalleryScreen},
    tools::Tool,
};
use kit_ui::element::Element;

impl Mounted for GalleryScreen {
    fn mounted_view<'a>(features: &'a mut Features, inputs: ViewInputs<'_>) -> Option<&'a Element> {
        let tool = features.tool()?;
        Some(features.slot::<Self>().view(gallery::Inputs {
            tool,
            compact: inputs.profile.screen_column().is_some(),
            search: inputs.fields.get(gallery::SEARCH),
            window: inputs.window,
            words: inputs.hud.words.clone(),
        }))
    }

    fn command(_: &mut Client, command: Self::Command) {
        match command {}
    }

    fn request(client: &mut Client, request: Self::Request) -> bool {
        match request {
            gallery::Request::Preview(name) => {
                if !client.navigate_menu(Tool::Preview.visit()) {
                    return false;
                }
                client.select_story(&name);
            }
            gallery::Request::Open(name) => client.select_story(&name),
            gallery::Request::Restart => client.restart_story(),
        }
        true
    }
}
