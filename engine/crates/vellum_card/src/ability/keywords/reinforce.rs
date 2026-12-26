//! Reinforce, an activated ability of a card in the hand that puts +1/+1 counters on a creature
//! ([CR 702.77a]).
//!
//! [CR 702.77a]: https://yawgatog.com/resources/magic-rules/#R70277a

use crate::counter::CounterKind;
use crate::effect::{Amount, Effect, Objects};
use crate::index::SpecIx;
use crate::target::TargetSpec;
use crate::{Ability, Behavior};

/// The largest N of [`Ability::reinforce`]: no printed number is above 5.
pub const REINFORCE_MOST: u8 = 10;

/// "Put N +1/+1 counters on target creature", by N. The entry at 0 is never used.
static REINFORCE_PUTS: [Effect; REINFORCE_MOST as usize + 1] = {
    const PUT_NONE: Effect = put(0);
    let mut puts = [PUT_NONE; REINFORCE_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= REINFORCE_MOST {
        puts[n as usize] = put(n);
        n += 1;
    }
    puts
};

const fn put(n: u8) -> Effect {
    Effect::AddCounters {
        objects: Objects::Target(SpecIx::new(0)),
        kind: CounterKind::PlusOne,
        count: Amount::Fixed(n),
    }
}

static CREATURE: TargetSpec = TargetSpec::creature();

/// "Put X +1/+1 counters on target creature."
static REINFORCE_PUTS_X: Effect = Effect::AddCounters {
    objects: Objects::Target(SpecIx::new(0)),
    kind: CounterKind::PlusOne,
    count: Amount::X,
};

impl Ability {
    /// Reinforce N—[cost] ([CR 702.77a]): "“Reinforce N—[cost]” means “[Cost], Discard this
    /// card: Put N +1/+1 counters on target creature.”" It is neither cycling nor casting. N
    /// runs from 1 to [`REINFORCE_MOST`]; "Reinforce X" is
    /// [`Ability::reinforce_x`]. Fowl Strike.
    ///
    /// [CR 702.77a]: https://yawgatog.com/resources/magic-rules/#R70277a
    pub const fn reinforce(n: u8, mana: crate::ManaCost) -> Ability {
        assert!(n >= 1 && n <= REINFORCE_MOST, "reinforce runs from 1 to 10");
        Ability::activated(crate::Cost::of(mana, &[crate::CostPart::DISCARD]))
            .in_hand()
            .target(&CREATURE)
            .effect(&REINFORCE_PUTS[n as usize])
    }

    /// Reinforce X—[cost] (see CR 702.77a), whose cost has the {X} that says how many counters:
    /// Wren's Run Hydra's "Reinforce X—{X}{G}{G}".
    pub const fn reinforce_x(mana: crate::ManaCost) -> Ability {
        assert!(mana.x > 0, "the cost of reinforce X has an X");
        Ability::activated(crate::Cost::of(mana, &[crate::CostPart::DISCARD]))
            .in_hand()
            .target(&CREATURE)
            .effect(&REINFORCE_PUTS_X)
    }

    /// Whether this is a reinforce X ability ([`Ability::reinforce_x`]).
    pub fn is_reinforce_x(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const REINFORCE_PUTS_X))
    }

    /// The N of a reinforce ability ([`Ability::reinforce`]), or `None` for any other.
    pub fn is_reinforce(&self) -> Option<u8> {
        let Behavior::Data(effect) = self.body() else {
            return None;
        };
        let n = REINFORCE_PUTS
            .iter()
            .position(|e| std::ptr::eq(e, effect))?;
        u8::try_from(n).ok().filter(|&n| n >= 1)
    }
}
