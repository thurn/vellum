//! A player's Attraction deck: face-down cards of the command zone that nobody sees
//! ([CR 718.2](https://yawgatog.com/resources/magic-rules/#R7182)). No view lists them, so the pile
//! is drawn from its count alone: a card back with the rims of the cards under it, and the count
//! badge that a group of identical permanents wears.

use kit_base::pose::Pose;
use kit_frame::frame::{Band, Draw, ElementId, FrameBuilder, NameRef, Resolved, Role, StateBits};
use kit_space::arrange::Pile;
use kit_ui::input::FaceSize;
use vellum_protocol::protocol::{Side, ZoneName};

use super::super::badges::On;
use super::super::look::Dress;
use super::super::place::Placement;
use super::super::scene::{Motion, Table};
use super::super::{Camera, Layout};
use super::{PILE_IDS, PileShown, PilesNow, bottom_pose, facing, fit, pile_place, write_side};

/// Stands `side`'s Attraction deck of `count` cards in `placement`.
pub(in crate::table) fn lay_deck(
    placement: &mut Placement,
    side: Side,
    count: u8,
    (layout, camera): (&Layout, &Camera),
) {
    let (at, zone) = (Some(side), ZoneName::AttractionDeck);
    placement.piles[PileShown::index(at, zone)] = if count == 0 {
        PileShown::default()
    } else {
        fit(layout, camera, (at, zone), (count.into(), None))
    };
}

impl Layout {
    /// Whether an Attraction deck shares its junkyard's place: in a game that is also played for
    /// ante, there is no room for both piles beside the ante.
    fn deck_under_junkyard(&self) -> bool {
        self.attraction_piles
            .is_some_and(|past_ante| past_ante > 0.0)
    }

    /// How far past the exile pile the junkyard stands without an ante, in steps from pile to
    /// pile. Beside an ante it stands where the Attraction deck would.
    pub(in crate::table) fn junkyard_place(&self) -> f32 {
        if self.deck_under_junkyard() {
            self.pile.attractions.deck
        } else {
            self.pile.attractions.junkyard
        }
    }
}

impl PilesNow {
    /// Takes off each Attraction deck the cards that `motion` has begun to open.
    pub(super) fn open_decks(&mut self, motion: Motion<'_>) {
        for side in (motion.zones.iter())
            .filter(|change| change.at <= motion.t)
            .filter_map(|change| change.opened_by)
        {
            self.left[PileShown::index(Some(side), ZoneName::AttractionDeck)] += 1;
        }
    }
}

impl Table {
    /// Whether `side`'s junkyard shows a card where its Attraction deck would stand, so the deck
    /// is its count badge on that card. With no card there, the deck's card back stands in the
    /// place.
    pub(super) fn junkyard_covers_deck(&self, side: Side, now: &PilesNow) -> bool {
        let zone = ZoneName::Junkyard;
        let index = PileShown::index(Some(side), zone);
        let pile = &self.objects.piles[index];
        self.layout().deck_under_junkyard()
            && pile.count > now.left[index]
            && pile.top.map(|top| usize::from(top.0)).is_some_and(|top| {
                !self.in_box(top) && !self.in_tray(top) && self.lies_in(top, Some(side), zone)
            })
    }

    /// Writes the count of `side`'s Attraction deck on `top`, its junkyard's top card.
    pub(super) fn write_deck_count(
        &self,
        (side, top): (Side, Pose),
        now: &PilesNow,
        dress: &Dress<'_>,
        builder: &mut FrameBuilder,
    ) {
        if !self.junkyard_covers_deck(side, now) {
            return;
        }
        let index = PileShown::index(Some(side), ZoneName::AttractionDeck);
        let count = self.objects.piles[index]
            .count
            .saturating_sub(now.left[index]);
        dress
            .badges
            .write_total(count as u64, &on_pile(top), builder);
    }

    /// Writes the Attraction deck `pile` as the pile element at `index`, if it holds a card.
    pub(super) fn write_deck(
        &self,
        (index, pile): (usize, &PileShown),
        dress: &Dress<'_>,
        back: u16,
        builder: &mut FrameBuilder,
    ) {
        if pile.count == 0 {
            return;
        }
        let (side, zone) = PileShown::of_index(index);
        let (layout, camera) = (self.layout(), self.camera());
        if layout.style.show_pile_sides {
            write_side(builder, (layout, camera), pile, facing(layout, side));
        }
        let card = camera.data.card;
        let bottom = bottom_pose(card, pile.base, pile.scale, pile.tilt, pile.skew);
        let top: Pose = Pile::vertical(card).pose(bottom, pile.count - 1);
        let transform = top.transform();
        let element = builder.resolved(
            &dress.pile_names[index],
            Resolved {
                id: ElementId(PILE_IDS + u32::try_from(index).expect("a few pile slots")),
                parent: u32::MAX,
                role: Role::Pile,
                name: NameRef::default(),
                place: pile_place(side, zone).into(),
                pose: Some(top),
                corners: camera.card_corners(transform),
                depth: camera.depth(top.position),
                opacity: 1.0,
                clip: None,
                interactive: false,
                state: StateBits(StateBits::FACE_DOWN),
                face: None,
                count: pile.count as u64,
                annotations: Default::default(),
            },
        );
        let draw = Draw::card(transform, [255; 4], FaceSize::Board, back, back, 0.0, 0.0);
        builder.draw_card(element, Band::Opaque, draw);
        dress
            .badges
            .write_copies(pile.count as u64, &on_pile(top), builder);
    }
}

/// A count badge on the pile card at `pose`.
fn on_pile(pose: Pose) -> On {
    On {
        pose,
        band: Band::TableMarks,
        opacity: 1.0,
        show_copy_label: false,
    }
}
