//! Ripple ([CR 702.60]): a triggered ability of a spell that reveals the top cards of its
//! controller's library and lets them cast those with the spell's name for nothing.
//!
//! [CR 702.60]: https://yawgatog.com/resources/magic-rules/#R70260

use crate::effect::build::{if_then, if_you_do, may, put_into_library, reveal, top_of_library};
use crate::effect::{CastFace, CastTerms, Effect, LibraryPosition, Objects, Players};
use crate::filter::Filter;
use crate::trigger::{Trigger, TriggerEvent};

use super::Ability;

/// The largest N of [`Ability::ripple`]. Every printed card has 4.
pub const RIPPLE_MOST: u8 = 10;

/// The cards ripple revealed. Each instruction replaces "those", so after the casts "those"
/// would be the spells just cast.
const REVEALED: Objects = Objects::RevealedBy(&Players::You);

/// "You may cast any of those cards with the same name as this spell without paying their mana
/// costs, then put all revealed cards not cast this way on the bottom of your library in any
/// order." A card that was cast is a new object on the stack, so it is no longer among the
/// revealed cards.
static CAST_THEN_BOTTOM: Effect = Effect::Sequence(&[
    Effect::MayCast {
        player: Players::You,
        card: Objects::Matching(&REVEALED, Filter::SameNameAs(&Objects::This)),
        terms: &CastTerms::FREE,
        free_below: None,
        copy: false,
        face: CastFace::Up,
        within_x: false,
        any_number: true,
        instead: None,
    },
    put_into_library(REVEALED, LibraryPosition::BottomAnyOrder),
]);

/// "Reveal the top N cards of your library", by N. A const fn cannot make a static of its
/// argument, so each N has its entry in this table and the two after it; the entries at 0 are
/// never used.
static REVEALS: [Effect; RIPPLE_MOST as usize + 1] = {
    let mut reveals = [reveal(top_of_library(&Players::You, 0)); RIPPLE_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= RIPPLE_MOST {
        reveals[n as usize] = reveal(top_of_library(&Players::You, n));
        n += 1;
    }
    reveals
};

/// Ripple's two instructions, by N: the reveal the player may make, and what follows it.
static STEPS: [[Effect; 2]; RIPPLE_MOST as usize + 1] = {
    const fn steps(n: usize) -> [Effect; 2] {
        [
            may(Players::You, &REVEALS[n]),
            if_then(if_you_do(), &CAST_THEN_BOTTOM),
        ]
    }
    let mut all = [steps(0); RIPPLE_MOST as usize + 1];
    let mut n = 1;
    while n <= RIPPLE_MOST as usize {
        all[n] = steps(n);
        n += 1;
    }
    all
};

/// Ripple's effects, by N.
static RIPPLE: [Effect; RIPPLE_MOST as usize + 1] = {
    let mut effects = [Effect::Sequence(&STEPS[0]); RIPPLE_MOST as usize + 1];
    let mut n = 1;
    while n <= RIPPLE_MOST as usize {
        effects[n] = Effect::Sequence(&STEPS[n]);
        n += 1;
    }
    effects
};

impl Ability {
    /// Ripple N ([CR 702.60a]): "Ripple is a triggered ability that functions only while the card
    /// with ripple is on the stack. “Ripple N” means “When you cast this spell, you may reveal
    /// the top N cards of your library, or, if there are fewer than N cards in your library, you
    /// may reveal all the cards in your library. If you reveal cards from your library this way,
    /// you may cast any of those cards with the same name as this spell without paying their mana
    /// costs, then put all revealed cards not cast this way on the bottom of your library in any
    /// order.”" N runs from 1 to [`RIPPLE_MOST`]; a larger N fails to build. Surging Flame has it,
    /// and Thrumming Stone gives it to spells.
    ///
    /// [CR 702.60a]: https://yawgatog.com/resources/magic-rules/#R70260a
    pub const fn ripple(n: u8) -> Ability {
        assert!(n >= 1 && n <= RIPPLE_MOST, "ripple runs from 1 to 10");
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&RIPPLE[n as usize])
    }

    /// The N of a ripple ability ([`Ability::ripple`]), or `None` for any other.
    pub fn ripple_count(&self) -> Option<u8> {
        let crate::Behavior::Data(effect) = self.body() else {
            return None;
        };
        let n = RIPPLE.iter().position(|e| std::ptr::eq(e, effect))?;
        let n = u8::try_from(n).ok().filter(|&n| n >= 1)?;
        self.trigger()
            .is_some_and(|trigger| trigger.is_this(TriggerEvent::Casts))
            .then_some(n)
    }
}
