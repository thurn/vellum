//! Absorb N, the keyword ability that prevents some of the damage each source would deal to its
//! creature.

use crate::continuous::{DamageMatch, Replacement};
use crate::effect::{Objects, Recipients};
use crate::filter::Filter;

use super::Ability;

/// The largest N of [`Ability::absorb`]: no printed card's is above 1.
pub const ABSORB_MOST: u8 = 3;

/// "If a source would deal damage to this creature" (CR 702.64a).
static TO_THIS: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(Objects::This)),
    combat: None,
};

/// Absorb's prevention effects by N, "prevent N of that damage" (CR 702.64a); the entry at 0 is
/// never used.
static ABSORB: [Replacement; ABSORB_MOST as usize + 1] = {
    let mut effects = [Replacement::prevents_some_damage(&TO_THIS, 0); ABSORB_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= ABSORB_MOST {
        effects[n as usize] = Replacement::prevents_some_damage(&TO_THIS, n);
        n += 1;
    }
    effects
};

impl Ability {
    /// Absorb N ([CR 702.64a]): "'Absorb N' means 'If a source would deal damage to this
    /// creature, prevent N of that damage.'" It prevents N of what each source would deal at one
    /// time, and N again each later time ([CR 702.64b]). Each instance applies separately
    /// ([CR 702.64c]). Lymph Sliver grants it.
    ///
    /// # Panics
    ///
    /// If `n` is 0 or above [`ABSORB_MOST`].
    ///
    /// [CR 702.64a]: https://yawgatog.com/resources/magic-rules/#R70264a
    /// [CR 702.64b]: https://yawgatog.com/resources/magic-rules/#R70264b
    /// [CR 702.64c]: https://yawgatog.com/resources/magic-rules/#R70264c
    pub const fn absorb(n: u8) -> Ability {
        assert!(n >= 1 && n <= ABSORB_MOST, "absorb runs from 1 to 3");
        Ability::replacing(&ABSORB[n as usize])
    }

    /// N, when this is [`Ability::absorb`]: its prevention effect is absorb's.
    pub fn absorb_n(&self) -> Option<u8> {
        let replacement = self.replacement()?;
        (1..=ABSORB_MOST).find(|&n| std::ptr::eq(replacement, &raw const ABSORB[n as usize]))
    }
}
