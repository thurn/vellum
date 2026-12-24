//! The index of the Effects store by kind of payload.
//!
//! Implements: none. Names the bit of each kind of [`super::Payload`].

/// The kinds of payload among a store's entries: its index by kind, so that a reader of a
/// kind with nothing live stops at one AND.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Kinds(pub(super) u16);

impl Kinds {
    pub(super) const LAYER: u16 = 1 << 0;
    pub(super) const MOVE: u16 = 1 << 1;
    pub(super) const RULE: u16 = 1 << 2;
    pub(super) const CAST: u16 = 1 << 3;
    pub(super) const COST: u16 = 1 << 4;
    pub(super) const REGENERATION: u16 = 1 << 5;
    pub(super) const PREVENTION: u16 = 1 << 6;
    pub(super) const COPY: u16 = 1 << 7;
    pub(super) const TEXT: u16 = 1 << 8;
    pub(super) const CONTROL: u16 = 1 << 9;
    pub(super) const EXTRA_TURN: u16 = 1 << 10;
    pub(super) const MANA: u16 = 1 << 11;
    pub(super) const IN_PHASE: u16 = 1 << 12;
    pub(super) const DAMAGE: u16 = 1 << 13;
    pub(super) const ENTERS_WITH: u16 = 1 << 14;
    pub(super) const REPLACING: u16 = 1 << 15;
}
