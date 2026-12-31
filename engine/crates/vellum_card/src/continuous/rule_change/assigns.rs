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
    /// "If [its] power is negative, [it] assigns combat damage as though [its] power were positive":
    /// Loot, the Anomaly. A creature with power -4 assigns 4 damage. Its power stays what it is, so
    /// anything else that reads the power finds a negative number (see CR 107.1b).
    /// [`Assigns::Toughness`] wins over it, as Loot's ruling says.
    PositivePower,
    /// "Assigns no combat damage": Ophidian ("this turn", after it draws), Spitting Slug.
    /// Wins over [`Assigns::Toughness`].
    Nothing,
    /// "You may have [it] assign its combat damage as though it weren't blocked": Rhox, Thorn
    /// Elemental, Lone Wolf. Asked of its controller in each combat damage step in which it
    /// assigns damage while blocked: yes assigns all of it to what it attacks.
    AsThoughUnblocked,
    /// "You may assign this creature's combat damage divided as you choose among defending player
    /// and/or any number of creatures they control": Butcher Orgg. Asked as
    /// [`Assigns::AsThoughUnblocked`] is, whether or not the creature is blocked. Butcher Orgg's
    /// ruling: "If it is blocked but then all of its blockers are removed before combat damage is
    /// assigned, then it won't be able to deal combat damage and you won't be able to use its
    /// ability."
    DividedAmongDefendingAndCreatures,
    /// [`Assigns::AsThoughUnblocked`] with no choice left: each blocked attacker among these
    /// assigns all of its combat damage to what it attacks. A resolving effect whose one choice was
    /// made as it resolved starts it: "You may have creatures you control assign their combat
    /// damage this turn as though they weren't blocked." Predatory Focus.
    AlwaysAsThoughUnblocked,
    /// "Rather than the attacking player, you assign the combat damage of each creature attacking
    /// you. You can divide that creature's combat damage as you choose among any of the creatures
    /// blocking it": the controller of the ability assigns it for each blocked attacker among
    /// these, in place of the attacker's controller ([CR 510.1c]): it "assigns its combat damage to
    /// those creatures divided as its controller chooses among them." All of it goes to
    /// creatures blocking the attacker, even of an attacker with trample. The filter says which
    /// attackers, as [`crate::Filter::AttackingPlayer`] of "you" leaves out those attacking a
    /// planeswalker. Defensive Formation.
    ///
    /// [CR 510.1c]: https://yawgatog.com/resources/magic-rules/#R5101c
    DividedByYou,
    /// "If [it] is unblocked, you may have it assign its combat damage to a creature defending
    /// player controls": Cunning Giant. Asked of whoever assigns its damage in each combat damage
    /// step in which it assigns damage unblocked, among the creatures the player it attacks
    /// controls, none of which is targeted. All of its combat damage goes to the one chosen, in place
    /// of what [CR 510.1b] gives an unblocked creature: "An unblocked creature assigns its combat
    /// damage to the player, planeswalker, or battle it's attacking."
    ///
    /// [CR 510.1b]: https://yawgatog.com/resources/magic-rules/#R5101b
    ToOneDefendingCreature,
}

impl Assigns {
    /// [`super::RuleChange::words`] of a rule about how creatures assign their combat damage.
    pub(super) const fn words(self) -> &'static str {
        match self {
            Assigns::Toughness => {
                "with creatures that assign combat damage equal to their toughness"
            }
            Assigns::PositivePower => {
                "with creatures that assign combat damage as though their power were positive"
            }
            Assigns::Nothing => "with creatures that assign no combat damage",
            Assigns::AsThoughUnblocked => {
                "with creatures that may assign combat damage as though unblocked"
            }
            Assigns::DividedAmongDefendingAndCreatures => {
                "with creatures that may divide combat damage among defending player and creatures"
            }
            Assigns::AlwaysAsThoughUnblocked => {
                "with creatures that assign combat damage as though unblocked"
            }
            Assigns::DividedByYou => "who assign the combat damage of some attackers",
            Assigns::ToOneDefendingCreature => {
                "with creatures that may assign combat damage to a defending creature"
            }
        }
    }
}
