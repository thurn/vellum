//! Table contributions that draw from one player's projection of a game.

pub use vellum_messages::{Arg, ModuleMessage, Msg};
pub use vellum_module::ModuleId;
pub use vellum_protocol::protocol::{
    CommanderDamage, ObjectId, ObjectView, PlayerState, PlayerView, Players, Side, ZoneName,
};

/// A plate beside a seat. The client chooses its layout and visual treatment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatBadge {
    /// Stable across views and unique among the module's badges for this seat.
    pub key: String,
    /// A card in the projection whose face the client may show on the plate.
    pub card: Option<ObjectId>,
    pub text: Msg,
    pub tip: Msg,
    pub warning: bool,
}

/// The badges for a seat, in display order. Sides are relative to the viewer.
pub type SeatBadgeProvider = fn(&PlayerView, Side) -> Vec<SeatBadge>;

/// The label for an object identified by its slot in the viewer's projection.
pub type ObjectLabelProvider = fn(&PlayerView, ObjectId) -> Option<Msg>;

/// The table places a module can fill when the client selects it for a game.
#[derive(Clone, Copy, Debug)]
pub struct ClientRegistration {
    pub id: ModuleId<'static>,
    pub seat_badges: Option<SeatBadgeProvider>,
    pub object_label: Option<ObjectLabelProvider>,
}

impl ClientRegistration {
    /// A registration with no table contributions.
    ///
    /// # Panics
    ///
    /// If the id is invalid or reserved.
    pub const fn new(id: &'static str) -> Self {
        let Ok(id) = ModuleId::parse(id) else {
            panic!("invalid or reserved module id");
        };
        Self {
            id,
            seat_badges: None,
            object_label: None,
        }
    }

    /// Collect the badges for a seated player in this view.
    #[must_use]
    pub fn seat_badges(&self, view: &PlayerView, side: Side) -> Vec<SeatBadge> {
        self.seat_badges
            .map_or_else(Vec::new, |provide| provide(view, side))
    }

    /// Ask for a label for an object's slot in this view.
    #[must_use]
    pub fn object_label(&self, view: &PlayerView, slot: ObjectId) -> Option<Msg> {
        (self.object_label?)(view, slot)
    }
}
