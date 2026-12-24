//! The cards a view names that the face list has no record of. The table draws such a card as
//! the card back, with no error and no loading shimmer, so a host that fed the client a view
//! without first giving it the view's records (`Input::Cards`) shows a table of card backs.

use vellum_protocol::protocol::{ObjectView, PlayerView};

use super::FaceList;

impl FaceList {
    /// The names of the objects in `view` that name a card (`ObjectView::name`, which keys the
    /// card's record) and that no face of this list shows, in the view's order. A name may be
    /// listed more than once. Every path that feeds the client views must give it the records
    /// of every name they carry first, so a name listed here is a host's bug. Allocates
    /// nothing.
    pub fn faceless<'a>(&'a self, view: &'a PlayerView) -> impl Iterator<Item = &'a str> + 'a {
        (view.objects.iter())
            .filter(|object| self.faceless_object(object))
            .filter_map(|object| object.name.as_deref())
    }

    /// Whether `object` names a card that no face of this list shows, so that the table would
    /// draw it as the card back. Allocates nothing.
    #[must_use]
    pub fn faceless_object(&self, object: &ObjectView) -> bool {
        object.printed_name().is_some() && self.find_printed_object(object).is_none()
    }
}
