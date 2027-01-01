//! The rule changes about equip abilities ([`super::Governed::Equip`]).

/// What a rule change says of the equip abilities a player activates, whatever each names
/// ([CR 702.6c]): "These equip abilities may legally target only a creature that's controlled by
/// the player activating the ability and that has the chosen quality." Reconfigure is no equip
/// ability. Forge Anew says both.
///
/// [CR 702.6c]: https://yawgatog.com/resources/magic-rules/#R7026c
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EquipRule {
    /// "You may activate equip abilities any time you could cast an instant." The rule it
    /// changes is equip's own ([CR 702.6a]): "“Equip [cost]” means “[Cost]: Attach this
    /// permanent to target creature you control. Activate only as a sorcery.”" Made with
    /// [`super::When::AsInstant`]. "During your turn" is the condition of the static ability.
    ///
    /// [CR 702.6a]: https://yawgatog.com/resources/magic-rules/#R7026a
    Timing,
    /// "You may pay {0} rather than pay the equip cost of the first equip ability you activate
    /// during each of your turns.": {0} instead of the whole cost, one that is not mana too, with
    /// any cost increase still added ([CR 118.9d]): "If an alternative cost is being paid to
    /// cast a spell, any additional costs, cost increases, and cost reductions that affect that
    /// spell are applied to that alternative cost." An equip ability activated earlier in the
    /// turn was the first, even before this permanent arrived, and two such permanents still
    /// give one. The player is asked only where they could want the printed cost: it has a part other
    /// than mana, or an ability waits to see the mana spent on an activation. Made with
    /// [`super::When::AsUsual`], and read during the player's own turn alone, so the static
    /// ability needs no condition.
    ///
    /// [CR 118.9d]: https://yawgatog.com/resources/magic-rules/#R1189d
    FirstIsFree,
    /// "You may pay {0} rather than pay the equip cost of the first equip ability you activate each
    /// turn.": [`EquipRule::FirstIsFree`] in every player's turn, for a player who may activate
    /// equip abilities in another's. Bruenor Battlehammer.
    FirstEachTurnIsFree,
}
