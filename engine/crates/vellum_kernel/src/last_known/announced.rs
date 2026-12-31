//! The modes, or the creature type for its targets, chosen as a departed spell was cast.
//!
//! Implements: none. The parent module keeps what is known of departed objects.

use vellum_card::{ChosenKind, ModePicks};

use crate::chosen::ChosenValue;
use crate::ids::Seat;
use crate::layout::Layout;

/// The modes chosen for a spell and the opponent who chose them, if one did, or the creature type
/// chosen for its targets, in two bytes so that a row of [`super::DepartedSpell`] keeps its size. No
/// spell has modes and a creature type: the definition check
/// refuses a modal spell whose targets have a chosen type. The modes are the bits of [`ModePicks`],
/// the highest of which is never set ([`ModePicks::most_by_x`]). A creature type is its number in the low byte with
/// every bit of the high byte set, as no modes have. An opponent chooses one mode
/// ([`vellum_card::Ability::opponent_chooses_mode`]), whose bit is in the low byte, so the high byte
/// then has its highest bit set and that player's seat below it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Announced(u16);

/// The high byte that marks a creature type.
const TYPE: u16 = 0xFF00;

/// The bit that marks an opponent's choice of the mode, where the high byte is not [`TYPE`].
const CHOOSER: u16 = 0x8000;

impl Announced {
    pub(super) fn of<L: Layout>(modes: ModePicks, chosen: Option<ChosenValue<L>>) -> Announced {
        match chosen {
            Some(value @ ChosenValue::CreatureType(_)) => {
                debug_assert!(modes.is_empty(), "a modal spell chooses no creature type");
                Announced(TYPE | value.number())
            }
            Some(ChosenValue::Player(chooser)) if modes.len() == 1 => {
                debug_assert!(modes.bits() <= 0xFF, "one mode is a bit of the low byte");
                Announced(CHOOSER | (chooser as u16) << 8 | modes.bits())
            }
            _ => Announced(modes.bits()),
        }
    }

    /// The modes chosen, if any were.
    pub fn modes(self) -> ModePicks {
        if self.0 & TYPE == TYPE {
            ModePicks::default()
        } else if self.0 & CHOOSER != 0 {
            ModePicks::of_bits(self.0 & 0xFF)
        } else {
            ModePicks::of_bits(self.0)
        }
    }

    /// The opponent who chose the mode, if one did.
    pub fn mode_chooser(self) -> Option<Seat> {
        let [_, high] = self.0.to_le_bytes();
        (self.0 & CHOOSER != 0 && high != u8::MAX)
            .then(|| Seat::try_new(high & 0x7F))
            .flatten()
    }

    /// The creature type chosen, if one was.
    pub fn chosen_type<L: Layout>(self) -> Option<ChosenValue<L>> {
        let [number, high] = self.0.to_le_bytes();
        (high == u8::MAX)
            .then(|| ChosenValue::of_number(ChosenKind::CreatureType, number.into()))
            .flatten()
    }
}

/// Modes hash as [`ModePicks`] do.
impl std::hash::Hash for Announced {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.modes().hash(h);
        if self.0 & CHOOSER != 0 {
            self.0.hash(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chosen::{ANOTHER, NONE_CHOSEN};
    use crate::layout::Small;
    use vellum_card::ModeIx;

    #[test]
    fn modes_and_creature_types_are_told_apart() {
        let mut modes = ModePicks::default();
        for _ in 0..ModePicks::MAX_PICKS {
            modes = modes.with(ModeIx::new(7));
            let kept = Announced::of::<Small>(modes, None);
            assert_eq!(kept.modes(), modes);
            assert_eq!(kept.chosen_type::<Small>(), None);
        }
        // A spell that chooses X modes may have more of them.
        for last in 0..ModePicks::MAX_MODES {
            let most = ModePicks::most_by_x(last + 1);
            let last = ModeIx::new(u8::try_from(last).unwrap());
            let modes = (0..most).fold(ModePicks::default(), |modes, _| modes.with(last));
            assert_eq!(modes.count(last), most);
            let kept = Announced::of::<Small>(modes, None);
            assert_eq!(kept.modes(), modes);
            assert_eq!(kept.chosen_type::<Small>(), None);
        }
        // An opponent who chose the one mode is kept with it.
        for mode in 0..8 {
            for seat in 0..6 {
                let modes = ModePicks::default().with(ModeIx::new(mode));
                let chooser = Seat::try_new(seat).unwrap();
                let kept = Announced::of::<Small>(modes, Some(ChosenValue::Player(chooser)));
                assert_eq!(kept.modes(), modes);
                assert_eq!(kept.mode_chooser(), Some(chooser));
                assert_eq!(kept.chosen_type::<Small>(), None);
                assert_eq!(Announced::of::<Small>(modes, None).mode_chooser(), None);
            }
        }
        for number in (0..NONE_CHOSEN).chain([ANOTHER]) {
            let chosen = ChosenValue::<Small>::of_number(ChosenKind::CreatureType, number.into());
            let kept = Announced::of(ModePicks::default(), chosen);
            assert_eq!(kept.chosen_type(), chosen);
            assert!(kept.modes().is_empty());
            assert_eq!(kept.mode_chooser(), None);
        }
    }
}
