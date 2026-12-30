//! When a rule change has something done ([`When`]).

/// When a [`RuleChange`](crate::RuleChange) has what it governs done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum When {
    /// "Only any time they could cast a sorcery": a restriction, which beats a permission
    /// ([CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012)): "When a rule or
    /// effect allows or directs something to happen, and another effect states that it
    /// can't happen, the 'can't' effect takes precedence."
    OnlyAsSorcery,
    /// "Only during their own turns": a restriction on the player who would act, who may do it only
    /// while they are the active player ([CR 102.1]): "The active player is the player whose turn
    /// it is." Whose turn it is is read as they would act, so with several players one change
    /// stops everyone but that player. [`CastSpells`](crate::Governed::CastSpells) takes it, and
    /// so does [`ActivateAbilities`](crate::Governed::ActivateAbilities) of every source with its
    /// mana abilities: then the other players can't activate any ability, wherever its source
    /// is, while their triggered abilities and special actions are as usual. Dosan the Falling
    /// Leaf, City of Solitude.
    ///
    /// [CR 102.1]: https://yawgatog.com/resources/magic-rules/#R1021
    OnlyOnOwnTurn,
    /// "Any time they could cast an instant", "as though it had flash"
    /// ([CR 702.8a](https://yawgatog.com/resources/magic-rules/#R7028a)): "'Flash' means
    /// 'You may play this card any time you could cast an instant.'" A permission.
    AsInstant,
    /// "Can't": never, a restriction that beats any permission (CR 101.2), as "This
    /// creature can't block." is.
    Never,
    /// When the rules already have it done: the change is to something else about it, as a
    /// [`SpellCosts`](crate::Governed::SpellCosts) is to what a spell costs.
    AsUsual,
    /// When the player chooses: the player may choose not to follow the rule, as "You may
    /// choose not to untap this artifact during your untap step." says of the untap. Amber
    /// Prison, Rubinia Soulsinger, Rust Tick. Only
    /// [`UntapInUntapStep`](crate::Governed::UntapInUntapStep) of the permanent itself takes it.
    Optionally,
}
