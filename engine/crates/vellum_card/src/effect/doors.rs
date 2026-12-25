//! The doors of Rooms an effect unlocks or locks ([`crate::Effect::Doors`]).

/// What an effect may do to the door its controller chooses. Nothing is paid either way: only
/// a player who takes the special action pays the mana cost of a half ([CR 116.2m]).
///
/// [CR 116.2m]: https://yawgatog.com/resources/magic-rules/#R1162m
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorChange {
    /// "Unlock a locked door of [Room]" ([CR 709.5f]): "To unlock half of a permanent, a player
    /// chooses a locked half of that permanent, and that permanent is given the appropriate
    /// unlocked designation."
    ///
    /// [CR 709.5f]: https://yawgatog.com/resources/magic-rules/#R7095f
    Unlock,
    /// "Lock or unlock a door of [Room]" ([CR 709.5g]): "To lock half of a permanent, a player
    /// chooses an unlocked half of that permanent, and that permanent loses the appropriate
    /// unlocked designation."
    ///
    /// [CR 709.5g]: https://yawgatog.com/resources/magic-rules/#R7095g
    LockOrUnlock,
}
