//! The scene objects of a view: each card, and each ability on the stack, at its resting place,
//! with the cards lying on the table that contact shadows fall on (`Floors`).

use glam::Vec2;
use vellum_protocol::protocol::{PlayerView, StackItem, ZoneName};

use crate::table::Camera;
use crate::table::stack::card_bounds;

use super::{Objects, Place, SceneObject, Table};
use crate::table::place::{Placement, Rest};
use crate::table::shadows::Floors;

impl Objects {
    /// Ability numbers in the view's stack order, including items outside the window.
    #[must_use]
    pub fn ability_numbers(&self) -> &[u32] {
        &self.numbers
    }

    pub(crate) fn visible_stack_bounds(&self, camera: &Camera) -> Option<(Vec2, Vec2)> {
        let mut bounds = self
            .cards
            .iter()
            .flatten()
            .chain(self.abilities.iter().map(|(_, object)| object))
            .filter(|object| {
                object.visible
                    && matches!(
                        object.place,
                        Place::Card {
                            zone: ZoneName::Stack,
                            ..
                        }
                    )
            })
            .map(|object| {
                let rect = card_bounds(camera, object.pose);
                (
                    Vec2::new(rect.x, rect.y),
                    Vec2::new(rect.right(), rect.bottom()),
                )
            });
        let first = bounds.next()?;
        Some(bounds.fold(first, |(low, high), (a, b)| (low.min(a), high.max(b))))
    }

    /// Calls `with` with the slot of each card on the table that pointing at the card in `slot`
    /// outlines too: the creature it is paired with by soulbond, each permanent it holds while
    /// it stays tapped, and each tapped source that holds it.
    pub fn related(&self, slot: usize, with: &mut dyn FnMut(usize)) {
        let card = |other: u16| {
            let other = usize::from(other);
            self.cards.get(other)?.as_ref().map(|_| other)
        };
        let partner = self
            .cards
            .get(slot)
            .and_then(|object| object.as_ref()?.partner);
        partner.and_then(card).into_iter().for_each(&mut *with);
        for &(source, held) in &self.holds {
            let other = if usize::from(source) == slot {
                held
            } else if usize::from(held) == slot {
                source
            } else {
                continue;
            };
            card(other).into_iter().for_each(&mut *with);
        }
    }

    /// The table container of a card, including when a screen box shows it.
    #[must_use]
    pub fn card_place(&self, slot: usize) -> Option<Place> {
        Some(self.cards.get(slot)?.as_ref()?.place)
    }
}

impl Table {
    /// The scene objects of `view`, whose stack's abilities `numbers` numbers, each at its
    /// resting place in `placement`.
    pub fn objects_for(
        &self,
        view: &PlayerView,
        numbers: Vec<u32>,
        placement: &Placement,
    ) -> Objects {
        let mut abilities = Vec::with_capacity(placement.abilities.len());
        let stack = view
            .stack_with_resolving()
            .enumerate()
            .filter(|(_, item)| matches!(item, StackItem::Ability { .. }));
        for ((index, _), &id) in stack.zip(&numbers) {
            let Some(rest) = placement.ability(id) else {
                continue;
            };
            abilities.push((
                id,
                SceneObject {
                    pose: rest.pose,
                    place: rest.place,
                    visible: rest.visible,
                    tapped: false,
                    copies: rest.copies,
                    overlapped: false,
                    view_index: u32::try_from(index).expect("a stack holds fewer than 2^32 items"),
                    partner: None,
                },
            ));
        }
        abilities.sort_unstable_by_key(|(id, _)| *id);
        let cards = Self::cards_for(view, placement);
        let holds = view.objects.iter().flat_map(|object| {
            let source = object.slot.0;
            object.holds.iter().map(move |held| (source, held.0))
        });
        Objects {
            floors: Floors::of(&cards, self.camera().data.card),
            cards,
            holds: holds.collect(),
            abilities,
            numbers,
            piles: placement.piles,
            rows: placement.rows,
        }
    }

    /// The scene objects of `view`'s cards, each at its resting place in `placement`, by slot. A
    /// card in no zone has none there, and rests hidden until a prompt's tray holds it up.
    fn cards_for(view: &PlayerView, placement: &Placement) -> Vec<Option<SceneObject>> {
        let mut objects = Vec::new();
        for (index, object) in view.objects.iter().enumerate() {
            let nowhere =
                (object.zone == ZoneName::Nowhere).then(|| Rest::in_no_zone(object.owner));
            let Some(rest) = placement.get(object.slot).copied().or(nowhere) else {
                continue;
            };
            let slot = usize::from(object.slot.0);
            if objects.len() <= slot {
                objects.resize(slot + 1, None);
            }
            objects[slot] = Some(SceneObject {
                pose: rest.pose,
                place: rest.place,
                visible: rest.visible,
                tapped: object.tapped,
                copies: rest.copies,
                overlapped: rest.overlapped,
                view_index: u32::try_from(index).expect("a view holds fewer than 2^32 objects"),
                partner: object.paired_with.map(|partner| partner.0),
            });
        }
        objects
    }
}
