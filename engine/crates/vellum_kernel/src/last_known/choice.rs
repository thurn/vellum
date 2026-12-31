//! The values a permanent chose as it entered, as a row of last-known information keeps them.
//!
//! Implements: none. The parent module keeps what is known of departed objects.

use vellum_card::{ChosenKind, Colors};

use crate::chosen::ChosenValue;
use crate::ids::Seat;
use crate::layout::{Layout, index};

/// A chosen player and one chosen value of another kind, either or neither, in two bytes in
/// `Small`: a row keeps them for every permanent. A color and a creature type together are one value, and of a card
/// name and a creature type, which only a static ability of the permanent reads, the row keeps one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct KnownChoices<L: Layout> {
    /// In the low four bits one more than the place of the other value's kind in [`KINDS`], and in
    /// the high four one more than the chosen player's seat. 0 for none of either.
    kind_and_player: u8,
    /// The number of the other value ([`ChosenValue::number`]), or for a color its bits, which may
    /// be two colors or none. A card name's may be past what a byte holds in `Large`.
    number: L::Index,
}

/// Every kind that [`ChosenValue::kind`] gives but a player, two players and
/// [`ChosenKind::ColorAndCreatureType`], whose places follow these
/// ([`KnownChoices::OF_A_COLOR`]). A test checks that each comes back.
const KINDS: [ChosenKind; 10] = [
    ChosenKind::Color,
    ChosenKind::CreatureType,
    ChosenKind::PlaneswalkerType,
    ChosenKind::CardName,
    ChosenKind::Word,
    ChosenKind::BasicLandType,
    ChosenKind::CardType,
    ChosenKind::Parity,
    ChosenKind::Anchor,
    ChosenKind::ANY_NUMBER,
];

impl<L: Layout> KnownChoices<L> {
    /// The kind of a color and a creature type whose color is the first of [`Colors::EACH`]. The
    /// other colors follow it, up to the last number that four bits hold.
    #[expect(clippy::cast_possible_truncation, reason = "a handful of kinds")]
    const OF_A_COLOR: u8 = KINDS.len() as u8 + 1;

    /// What takes the place of one chosen player's seat where the choice was of two players, whose
    /// seats are the bits of `number`. No seat is this high, and no card chooses a third player or
    /// a value of another kind beside them.
    const TWO_PLAYERS: u8 = 0xf0;

    pub(super) fn of(chosen: impl Iterator<Item = ChosenValue<L>>) -> KnownChoices<L> {
        const {
            assert!(Self::OF_A_COLOR + 4 <= 0xf);
        }
        let mut known = KnownChoices::default();
        for value in chosen {
            // Only a static ability reads the words the players chose, and a permanent that has left
            // has none.
            // The same is true of keywords, of a direction and of a land type a permanent chose, and
            // of the second of two basic land types.
            if matches!(
                value.kind(),
                ChosenKind::WordOfEach
                    | ChosenKind::Keywords
                    | ChosenKind::Direction
                    | ChosenKind::LandType
                    | ChosenKind::SecondBasicLandType
            ) {
                continue;
            }
            if let ChosenValue::Player(seat) = value {
                known.kind_and_player |= (seat.get() + 1) << 4;
                continue;
            }
            if value.kind() == ChosenKind::TwoPlayers {
                known.kind_and_player = Self::TWO_PLAYERS;
                known.number = index::<L>(value.number().into());
                continue;
            }
            // Of several card names this is the first, and the row keeps the others beside it
            // ([`super::LastKnown::other_names`]). Of a card name and a creature type only the name is
            // kept, which is chosen first: no ability reads the type once the permanent has left.
            if known.kind_and_player & 0xf != 0 {
                let first = KINDS.get(usize::from(known.kind_and_player & 0xf) - 1);
                debug_assert!(
                    value.kind() == ChosenKind::CardName
                        || value.kind() == ChosenKind::CreatureType
                            && first == Some(&ChosenKind::CardName),
                    "one value of a kind"
                );
                continue;
            }
            if let ChosenValue::ColorAndCreatureType {
                color,
                creature_type,
            } = value
            {
                let place = (0..).zip(Colors::EACH).find(|&(_, c)| c == color);
                known.kind_and_player |= Self::OF_A_COLOR + place.map_or(0, |(place, _)| place);
                known.number = index::<L>(creature_type.into());
                continue;
            }
            known.kind_and_player |= (1..)
                .zip(KINDS)
                .find_map(|(place, kind)| (kind == value.kind()).then_some(place))
                .expect("the list has every kind of a chosen value");
            known.number = index::<L>(if let ChosenValue::Color(colors) = value {
                colors.0.into()
            } else {
                value.number().into()
            });
        }
        known
    }

    pub(super) fn is_none(self) -> bool {
        self.kind_and_player == 0
    }

    /// Keeps the card name numbered `name` where no value but a player is kept yet. Whether it did.
    pub(super) fn keep_name(&mut self, name: u16) -> bool {
        if self.kind_and_player & 0xf != 0 || self.kind_and_player == Self::TWO_PLAYERS {
            return false;
        }
        let place = (1..)
            .zip(KINDS)
            .find(|&(_, kind)| kind == ChosenKind::CardName);
        self.kind_and_player |= place.expect("the list has card names").0;
        self.number = index::<L>(name.into());
        true
    }

    fn player(self) -> Option<Seat> {
        Seat::try_new((self.kind_and_player >> 4).checked_sub(1)?)
    }

    fn value_of(self, kind: ChosenKind) -> Option<ChosenValue<L>> {
        let number: u16 = self.number.into();
        if kind == ChosenKind::Player {
            return self.player().map(ChosenValue::Player);
        }
        if kind == ChosenKind::TwoPlayers {
            return (self.kind_and_player == Self::TWO_PLAYERS)
                .then(|| ChosenValue::of_number(kind, number))?;
        }
        if kind == ChosenKind::ColorAndCreatureType {
            let place = (self.kind_and_player & 0xf).checked_sub(Self::OF_A_COLOR)?;
            return Some(ChosenValue::ColorAndCreatureType {
                color: *Colors::EACH.get(usize::from(place))?,
                creature_type: u8::try_from(number).ok()?,
            });
        }
        let place = usize::from((self.kind_and_player & 0xf).checked_sub(1)?);
        if *KINDS.get(place)? != kind {
            return None;
        }
        if kind == ChosenKind::Color {
            return Some(ChosenValue::Color(Colors(u8::try_from(number).ok()?)));
        }
        ChosenValue::of_number(kind, number)
    }
}

impl<L: Layout> KnownChoices<L> {
    pub(crate) fn relayout<M: Layout>(self) -> KnownChoices<M> {
        KnownChoices {
            kind_and_player: self.kind_and_player,
            number: index::<M>(self.number.into()),
        }
    }
}

impl<L: Layout> super::LastKnown<L> {
    /// The value of `kind` ([`ChosenValue::kind`]) it had chosen as it entered.
    pub fn chosen_of(&self, kind: ChosenKind) -> Option<ChosenValue<L>> {
        self.chosen.value_of(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PlayerSet;
    use crate::chosen::ANOTHER;
    use crate::ids::{CardId as _, LargeCardIx};
    use crate::layout::{Large, Small};

    #[test]
    fn every_kind_of_value_comes_back() {
        assert_eq!(size_of::<KnownChoices<Small>>(), 2);
        let values: [ChosenValue<Small>; 21] = [
            ChosenValue::TwoPlayers(PlayerSet::of([Seat::P0, Seat::P1])),
            ChosenValue::TwoPlayers(PlayerSet::of([Seat::P1, Seat::try_new(5).unwrap()])),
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
            ChosenValue::ColorAndCreatureType {
                color: Colors::WHITE,
                creature_type: 0,
            },
            ChosenValue::ColorAndCreatureType {
                color: Colors::GREEN,
                creature_type: ANOTHER,
            },
        ];
        for value in values {
            let known = KnownChoices::of([value].into_iter());
            assert!(!known.is_none());
            assert_eq!(known.value_of(value.kind()), Some(value));
        }
        let none = KnownChoices::<Small>::default();
        assert!(none.is_none());
        assert_eq!(none.value_of(ChosenKind::Player), None);
        assert_eq!(none.value_of(ChosenKind::CardName), None);
    }

    #[test]
    fn a_land_type_that_only_a_static_ability_reads_is_not_kept() {
        let types = [
            ChosenValue::<Small>::BasicLandType(4),
            ChosenValue::SecondBasicLandType(2),
        ];
        let known = KnownChoices::of(types.into_iter());
        assert_eq!(known.value_of(ChosenKind::BasicLandType), Some(types[0]));
        assert!(KnownChoices::of([ChosenValue::<Small>::LandType(7)].into_iter()).is_none());
    }

    #[test]
    fn a_card_name_past_a_byte_comes_back_in_large() {
        for place in [253, 254, 255, 256, 65_533] {
            let name = ChosenValue::<Large>::Name(LargeCardIx::try_from_index(place));
            assert_ne!(name.number(), u16::from(ANOTHER), "that is another card");
            let known = KnownChoices::of([name].into_iter());
            assert_eq!(known.value_of(ChosenKind::CardName), Some(name));
        }
        let another = ChosenValue::<Large>::Name(None);
        let known = KnownChoices::of([another].into_iter());
        assert_eq!(known.value_of(ChosenKind::CardName), Some(another));
    }

    #[test]
    fn a_player_is_kept_beside_another_value() {
        let (player, name) = (ChosenValue::Player(Seat::P1), ChosenValue::Name(None));
        for two in [[player, name], [name, player]] {
            let known = KnownChoices::<Small>::of(two.into_iter());
            assert_eq!(known.value_of(ChosenKind::Player), Some(player));
            assert_eq!(known.value_of(ChosenKind::CardName), Some(name));
            assert_eq!(known.value_of(ChosenKind::Color), None);
        }
    }
}
