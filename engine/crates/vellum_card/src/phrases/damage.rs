//! Phrases of replacement effects that change how much damage a source deals.

use crate::continuous::{DamageMatch, Replaced, Replacement, Rewrite};
use crate::effect::Amount;

/// "If [a source the match accepts] would deal damage [to the recipients it accepts], it deals
/// that much damage plus N instead" ([`Replaced::Damage`] with [`Rewrite::Plus`]), as Torbran,
/// Thane of Red Fell's "If a red source you control would deal damage to an opponent or a
/// permanent an opponent controls, it deals that much damage plus 2 instead." and Artist's
/// Talent's third level's "noncombat damage" say. Each recipient of divided or combat damage
/// gets its own N.
pub const fn damage_plus(matching: &'static DamageMatch, n: u8) -> Replacement {
    Replacement {
        replaces: Replaced::Damage(matching),
        rewrite: Rewrite::Plus(n),
    }
}

/// "If [a source] would deal an amount of damage less than [amount] to [a recipient], that source
/// deals damage equal to [amount] instead" ([`Rewrite::AtLeast`]), the amount read for the
/// permanent with the ability. Ojer Axonil, Deepest Might's is its power.
pub const fn damage_at_least(
    matching: &'static DamageMatch,
    least: &'static Amount,
) -> Replacement {
    Replacement {
        replaces: Replaced::Damage(matching),
        rewrite: Rewrite::AtLeast(least),
    }
}

/// "If [a source the match accepts] would deal damage to [the recipients it accepts], it deals
/// double (triple) that damage to that permanent or player instead" ([`Replaced::Damage`] with
/// [`Rewrite::Multiply`]), as Fiery Emancipation's "If a source you control would deal damage
/// to a permanent or player, it deals triple that damage to that permanent or player instead."
/// and Twinflame Tyrant's and City on Fire's say. Furnace of Rath's, of any source, is
/// [`Replacement::multiplies_damage`].
pub const fn damage_times(matching: &'static DamageMatch, n: u8) -> Replacement {
    Replacement {
        replaces: Replaced::Damage(matching),
        rewrite: Rewrite::Multiply(n),
    }
}
