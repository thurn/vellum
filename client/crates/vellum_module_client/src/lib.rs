//! Table contributions that draw from one player's projection of a game.

use vellum_protocol::protocol::{ObjectLabel, TablePlaces};

pub use vellum_messages::{Arg, ModuleMessage, Msg};
pub use vellum_module::ModuleId;
pub use vellum_protocol::protocol::{
    BadgePlacement, CommanderDamage, ObjectId, ObjectView, PlayerState, PlayerView, Players,
    SeatBadge, Side, ZoneName,
};
pub use vellum_words::ModuleWords;

/// The badges for a seat, in display order. Sides are relative to the viewer.
pub type SeatBadgeProvider = fn(&PlayerView, Side) -> Vec<SeatBadge>;

/// The label for an object identified by its slot in the viewer's projection.
pub type ObjectLabelProvider = fn(&PlayerView, ObjectId) -> Option<Msg>;

/// The table places a module can fill when the client selects it for a game.
#[derive(Clone, Copy, Debug)]
pub struct ClientRegistration {
    pub id: ModuleId<'static>,
    /// The mode ids this registration serves. Empty means the module's own id alone.
    pub modes: &'static [&'static str],
    pub seat_badges: Option<SeatBadgeProvider>,
    pub object_label: Option<ObjectLabelProvider>,
    pub words: Option<ModuleWords>,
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
            modes: &[],
            seat_badges: None,
            object_label: None,
            words: None,
        }
    }

    /// Whether a game of the mode `id` uses this registration.
    #[must_use]
    pub fn serves(&self, id: &str) -> bool {
        if self.modes.is_empty() {
            self.id.as_str() == id
        } else {
            self.modes.contains(&id)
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

/// Evaluate only the registrations selected for this game, in their supplied order.
/// Each provider sees the same projection, before any table contributions are added.
pub fn bind_places(view: &mut PlayerView, active: &[ClientRegistration]) {
    view.places = None;
    let mut places = TablePlaces::default();
    for registration in active {
        if let Some(badges) = registration.seat_badges {
            for (side, _) in view.players.sides() {
                for mut badge in badges(view, side) {
                    badge.key = format!("{}:{}", registration.id.as_str(), badge.key);
                    if view.badge_face(&badge).is_none() {
                        badge.card = None;
                    }
                    places.badges.push((side, badge));
                }
            }
        }
        if let Some(label) = registration.object_label {
            for object in &view.objects {
                if let Some(label) = ObjectLabel::for_visible(object, |slot| label(view, slot)) {
                    places.labels.push(label);
                }
            }
        }
    }
    if !places.badges.is_empty() || !places.labels.is_empty() {
        view.places = Some(places.into());
    }
}
