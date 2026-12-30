//! Documentation for the rule changes about turning a permanent over, suspecting it and crewing with
//! it ([`super::Governed`]).
//!
//! # `TurnFaceUp`
//!
//! Turning these permanents face up, by the special action ([CR 116.2b]) or by an effect
//! ([`crate::Effect::TurnFaceUp`]). With [`crate::When::Never`], "As long as enchanted creature is
//! face down, it can't be turned face up.", as Unable to Scream says of what it enchants
//! ([CR 101.2]). A permanent that is face up can't be turned face up anyway, so the change needs no
//! condition. Of [`crate::Objects::All`], "Permanents your opponents control can't be turned face
//! up", which Karlov Watchdog says during your turn.
//!
//! # `Transform`
//!
//! Transforming these permanents ([CR 701.27a]). With [`crate::When::Never`], "Enchanted creature
//! can't ... transform.": no instruction and no daybound or nightbound ability turns it over
//! ([CR 101.2]). It may still enter the battlefield transformed. Bound by Moonsilver says it.
//! Immerwolf says it of the permanents a filter accepts, read for its controller.
//!
//! # `BecomeSuspected`
//!
//! Becoming suspected ([CR 701.60a]): "Certain spells and abilities instruct a player to suspect a
//! creature." With [`crate::When::Never`], "Enchanted creature ... can't become suspected.": an
//! instruction to suspect it does nothing to it ([CR 101.2]). A creature that is suspected already
//! stays so (see CR 614.17a). Airtight Alibi.
//!
//! # `Crew`
//!
//! Crewing Vehicles with these creatures ([CR 702.122a]). With [`crate::When::Never`], "Enchanted
//! permanent can't ... crew Vehicles.": the creature can't be tapped to pay the cost of a crew
//! ability ([CR 101.2]). It may still saddle a Mount and pay any other cost that taps it.
//! Intercessor's Arrest.
//!
//! # `MorphCost`
//!
//! "All morph costs cost {N} more." ().
//!
//! Increases the cost paid to turn a face-down permanent with morph face up ([CR 702.37e]),
//! including megamorph (see CR 702.37b), by the given mana cost. Unlike a spell cost increase
//! (see CR 601.2f), morph is a special action and does not use the stack. Made with
//! [`crate::When::AsUsual`]. Exiled Doomsayer.
//!
//! # `CycleCards`
//!
//! Activating cycling abilities ([CR 702.29a]), including typecycling (see CR 702.29f). With
//! [`crate::When::Never`], "Players can't cycle cards." ([CR 101.2]). Fluctuator or Stabilizer.
//!
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
//! [CR 116.2b]: https://yawgatog.com/resources/magic-rules/#R1162b
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 701.27a]: https://yawgatog.com/resources/magic-rules/#R70127a
//! [CR 701.60a]: https://yawgatog.com/resources/magic-rules/#R70160a
//! [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a
//! [CR 702.29a]: https://yawgatog.com/resources/magic-rules/#R70229a
//! [CR 702.29f]: https://yawgatog.com/resources/magic-rules/#R70229f
//! [CR 702.37b]: https://yawgatog.com/resources/magic-rules/#R70237b
//! [CR 702.37e]: https://yawgatog.com/resources/magic-rules/#R70237e
//!
//! # `CantPhaseIn`
//!
//! "It can't phase in for as long as you control this.", "Permanents can't phase in." (CR 502.1).
