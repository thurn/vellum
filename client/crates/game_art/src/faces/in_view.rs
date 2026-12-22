//! The faces of the cards a player can see now, whose scans the host downloads first.

use kit_ui::input::FaceId;
use vellum_protocol::protocol::{PlayerView, ZoneName};

use super::FaceList;

impl FaceList {
    /// The faces of the cards `view` shows in the hands, on the stack and on the battlefield,
    /// in that order. A face may be listed more than once, and a card whose name the viewer
    /// does not know, such as one in an opponent's hand, lists none. Allocates nothing.
    pub fn in_view<'a>(&'a self, view: &'a PlayerView) -> impl Iterator<Item = FaceId> + 'a {
        [ZoneName::Hand, ZoneName::Stack, ZoneName::Battlefield]
            .into_iter()
            .flat_map(move |zone| {
                (view.objects.iter())
                    .filter(move |object| object.zone == zone)
                    .filter_map(|object| self.find_object_in_view(object, view))
            })
    }
}
