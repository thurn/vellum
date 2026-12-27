//! How a creature assigns its combat damage, when not by its power ([`Assigns`]).

/// How the creatures a [`super::Governed::AssignsCombatDamage`] names assign combat damage,
/// in place of [CR 510.1a]'s "Each attacking creature and each blocking creature assigns
/// combat damage equal to its power."
///
/// [CR 510.1a]: https://yawgatog.com/resources/magic-rules/#R5101a
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assigns {
    /// "Assigns combat damage equal to its toughness rather than its power": Doran, the Siege
    /// Tower (each creature), Belligerent Brontodon (each creature you control). Its power
    /// stays what it is.
    Toughness,
    /// "Assigns no combat damage": Ophidian ("this turn", after it draws), Spitting Slug.
    /// Wins over [`Assigns::Toughness`].
    Nothing,
    /// "You may have [it] assign its combat damage as though it weren't blocked": Rhox, Thorn
    /// Elemental, Lone Wolf. Asked of its controller in each combat damage step in which it
    /// assigns damage while blocked: yes assigns all of it to what it attacks.
    AsThoughUnblocked,
}

impl Assigns {
    /// [`super::RuleChange::words`] of a rule about how creatures assign their combat damage.
    pub(super) const fn words(self) -> &'static str {
        match self {
            Assigns::Toughness => {
                "with creatures that assign combat damage equal to their toughness"
            }
            Assigns::Nothing => "with creatures that assign no combat damage",
            Assigns::AsThoughUnblocked => {
                "with creatures that may assign combat damage as though unblocked"
            }
        }
    }
}
