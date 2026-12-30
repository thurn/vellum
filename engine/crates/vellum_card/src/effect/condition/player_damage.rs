//! What damage a player was dealt earlier in the turn or the game
//! ([`crate::Condition::DamageHistory`]).

use crate::Filter;
use crate::effect::{Condition, Players};

/// What [`Condition::DamageHistory`] asks about the damage "you" were dealt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayerDamage {
    /// "It has dealt damage to [you] this game": the ability's source dealt it, as the object it is
    /// now, in combat or not and whoever controlled it then. The source forgets it as it leaves the
    /// battlefield ([CR 400.7]) and remembers it while phased out.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    ByThis,
    /// "You were dealt damage this turn by a [red instant or sorcery] spell": a spell that the filter
    /// accepts as it deals the damage. A permanent or an ability is no spell. Suffocation.
    BySpellThisTurn(&'static Filter),
    /// "You are the controller of the last [red instant or sorcery] spell that dealt damage to [the
    /// controller of this effect] this turn": the player who controlled that spell as it dealt the
    /// damage. Only [`Players::Who`] reads it, as the players an instruction names, where "you" is
    /// each of them. Suffocation.
    ControlledLastSpell(&'static Filter),
}

impl PlayerDamage {
    /// The spells it asks about, if it does.
    pub const fn spells(self) -> Option<&'static Filter> {
        match self {
            PlayerDamage::BySpellThisTurn(spells) | PlayerDamage::ControlledLastSpell(spells) => {
                Some(spells)
            }
            PlayerDamage::ByThis => None,
        }
    }
}

#[allow(non_upper_case_globals, reason = "card files name it as a variant")]
impl Players {
    /// "Each opponent it has dealt damage to this game", "opponent previously dealt damage by it":
    /// those of your opponents now to whom the ability's source dealt damage
    /// ([`PlayerDamage::ByThis`]). The Fallen, Diseased Vermin.
    pub const DealtDamageByThis: Players = Players::Who(
        &Players::EachOpponent,
        &Condition::DamageHistory(PlayerDamage::ByThis),
    );
}
