//! The value a permanent chose as it entered, as a row of last-known information keeps it.
//!
//! Implements: none. The parent module keeps what is known of departed objects.

use vellum_card::{ChosenKind, Colors};

use crate::chosen::ChosenValue;
use crate::layout::Layout;

/// A chosen value, or none, in two bytes, where an `Option` of the value would take four of a
/// row: one more than the place of its kind in [`KINDS`], or 0 for none, and the number of the
/// value ([`ChosenValue::number`]), or for a color its bits, which may be two colors or none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct KnownChoice {
    kind: u8,
    number: u8,
}

/// Every kind that [`ChosenValue::kind`] gives. A test checks that each comes back.
const KINDS: [ChosenKind; 11] = [
    ChosenKind::Color,
    ChosenKind::CreatureType,
    ChosenKind::PlaneswalkerType,
    ChosenKind::CardName,
    ChosenKind::Word,
    ChosenKind::Player,
    ChosenKind::BasicLandType,
    ChosenKind::CardType,
    ChosenKind::Parity,
    ChosenKind::Anchor,
    ChosenKind::ANY_NUMBER,
];

impl KnownChoice {
    pub(super) fn of<L: Layout>(chosen: Option<ChosenValue<L>>) -> KnownChoice {
        let Some(value) = chosen else {
            return KnownChoice::default();
        };
        let kind = (1..)
            .zip(KINDS)
            .find_map(|(place, kind)| (kind == value.kind()).then_some(place))
            .expect("the list has every kind of a chosen value");
        KnownChoice {
            kind,
            number: if let ChosenValue::Color(colors) = value {
                colors.0
            } else {
                value.number()
            },
        }
    }

    pub(crate) fn value<L: Layout>(self) -> Option<ChosenValue<L>> {
        let kind = *KINDS.get(usize::from(self.kind.checked_sub(1)?))?;
        if kind == ChosenKind::Color {
            return Some(ChosenValue::Color(Colors(self.number)));
        }
        ChosenValue::of_number(kind, self.number)
    }

    pub(super) fn is_none(self) -> bool {
        self.kind == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::Seat;
    use crate::layout::Small;

    #[test]
    fn every_kind_of_value_comes_back() {
        assert_eq!(size_of::<KnownChoice>(), 2);
        let values: [ChosenValue<Small>; 17] = [
            ChosenValue::Color(Colors::NONE),
            ChosenValue::Color(Colors::GREEN),
            ChosenValue::Color(Colors::RED.union(Colors::WHITE)),
            ChosenValue::CreatureType(None),
            ChosenValue::CreatureType(Some(3)),
            ChosenValue::PlaneswalkerType(None),
            ChosenValue::PlaneswalkerType(Some(3)),
            ChosenValue::Name(None),
            ChosenValue::Word(9),
            ChosenValue::Player(Seat::P0),
            ChosenValue::Player(Seat::P1),
            ChosenValue::BasicLandType(4),
            ChosenValue::CardType(8),
            ChosenValue::Parity(1),
            ChosenValue::Anchor(2),
            ChosenValue::Number(0),
            ChosenValue::Number(20),
        ];
        for value in values {
            assert_eq!(KnownChoice::of(Some(value)).value(), Some(value));
        }
        let none = KnownChoice::of::<Small>(None);
        assert!(none.is_none());
        assert_eq!(none.value::<Small>(), None);
    }
}
