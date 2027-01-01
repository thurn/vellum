//! [`OwnRecipient`]: whom each source of an [`crate::DamageInstruction::DealDamageByEach`] deals damage.

/// The recipient that belongs to each source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OwnRecipient {
    /// "Each enchantment deals 2 damage to its controller."
    Controller,
    /// "Each Aura attached to a creature deals 2 damage to the creature it's attached to." A
    /// source attached to no permanent deals none.
    Host,
}
