//! Documentation for opponent-controlled rule restrictions and hexproof bypasses
//! ([`super::Governed`]).
//!
//! # `CantSearchLibraryByOpponents`
//!
//! "Spells and abilities your opponents control can't cause their controller to search their
//! library." ([CR 701.23], [CR 101.2]). Made with [`crate::When::Never`] for
//! [`crate::Players::EachOpponent`]. When a resolving spell or ability's controller is affected
//! and would search their own library, the search is skipped and does not trigger "whenever a
//! player searches their library" abilities; subsequent non-search instructions such as shuffling
//! still resolve. Ashiok, Dream Render says it.
//!
//! # `CantCauseDiscardOrSacrifice`
//!
//! "Spells and abilities your opponents control can't cause you to discard cards or sacrifice
//! permanents." ([CR 701.9], [CR 701.21], [CR 101.2]). Made with [`crate::When::Never`] for
//! [`crate::Players::You`]. Blocks both mandatory and optional discards and sacrifices caused by
//! resolving spells and abilities an opponent controls, without blocking costs, the player's own
//! spells or abilities, cleanup discards, or state-based actions. Tamiyo, Collector of Tales says
//! it.
//!
//! # `CantBeTargetedByOpponents`
//!
//! "Lands on the battlefield and land cards in graveyards can't be the targets of spells or
//! abilities your opponents control." ([CR 115.1], [CR 101.2]). Made with [`crate::When::Never`]
//! for [`crate::Players::You`]. Applies to matching battlefield permanents and graveyard cards,
//! and is not hexproof so effects that ignore hexproof do not bypass it. Tomik, Distinguished
//! Advokist says it.
//!
//! # `IgnoreOpponentHexproof`
//!
//! "Your opponents and permanents your opponents control with hexproof can be the targets of
//! spells and abilities you control as though they didn't have hexproof." ([CR 702.11]). Made
//! with [`crate::When::AsUsual`] for [`crate::Players::You`]. Covers opponent players with
//! hexproof (including hexproof from a color) and hexproof permanents they control, without
//! bypassing shroud or protection. Kaya, Bane of the Dead says it.
//!
//! # `IgnoreOpponentHexproofFor`
//!
//! "Until end of turn, your opponents and creatures your opponents control with hexproof can be
//! the targets of spells and abilities you control as though they didn't have hexproof."
//! ([CR 702.11]). Made with [`crate::When::AsUsual`] for [`crate::Players::You`] by a spell or
//! ability that resolves. Covers what `IgnoreOpponentHexproof` does for opponents, but only the
//! permanents that the filter accepts as targets are chosen and again as the spell or ability
//! resolves, so a land that stops being a creature is protected again. Detection Tower says it.
//!
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
//! [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
//! [CR 701.9]: https://yawgatog.com/resources/magic-rules/#R7019
//! [CR 701.21]: https://yawgatog.com/resources/magic-rules/#R70121
//! [CR 701.23]: https://yawgatog.com/resources/magic-rules/#R70123
//! [CR 702.11]: https://yawgatog.com/resources/magic-rules/#R70211
