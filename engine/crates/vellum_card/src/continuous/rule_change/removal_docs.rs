//! Documentation for the rule changes about removing a permanent ([`super::Governed`]).
//!
//! # `BeSacrificed`
//!
//! Sacrificing this permanent ([CR 701.21a]): "To sacrifice a permanent, its controller moves
//! it from the battlefield directly to its owner's graveyard." With [`crate::When::Never`], "This
//! token can't be sacrificed.": no effect sacrifices it or offers it for a sacrifice, and no
//! cost that sacrifices it can be paid ([CR 101.2]): "When a rule or effect allows or directs
//! something to happen, and another effect states that it can't happen, the "can't" effect
//! takes precedence." Zurgo, Thunder's Decree gives it to tokens.
//!
//! It may also be about the permanents on the battlefield that a filter accepts, read for the
//! controller of the permanent that says it. Only its controller sacrifices a permanent, so "You
//! can't sacrifice Treasure tokens." is a ban on the Treasure tokens you control
//! ([`crate::phrases::you_cant_sacrifice`]). An instruction to sacrifice an artifact takes one of
//! the others, if there is one. Quark, Humble Proprietor.
//!
//! # `Regenerate`
//!
//! With [`crate::When::Never`], "It can't be regenerated this turn." ([CR 701.19c]): such effects
//! "cause regeneration shields to not be applied." Rage of Purphoros.
//!
//! # `LegendRule`
//!
//! The "legend rule" ([CR 704.5j]): "If two or more legendary permanents with the same name
//! are controlled by the same player, that player chooses one of them, and the rest are put
//! into their owners' graveyards. This is called the 'legend rule.'" With [`crate::When::Never`] it
//! doesn't apply to the permanents the expression names, which are neither put away nor
//! counted among the others with their name. Spider-Verse says it of Spiders you control,
//! Mirror Gallery of every permanent.
//!
//! # `RemoveDamageInCleanup`
//!
//! Removing the damage marked on this permanent as the cleanup step does ([CR 514.2]): "all
//! damage marked on permanents (including phased-out permanents) is removed". With
//! [`crate::When::Never`], "Damage isn't removed from this creature during cleanup steps." It is
//! still removed as the creature regenerates (see CR 120.6). Ancient Adamantoise.
//!
//! [CR 704.5j]: https://yawgatog.com/resources/magic-rules/#R7045j
//! [CR 514.2]: https://yawgatog.com/resources/magic-rules/#R5142
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
//! [CR 701.19c]: https://yawgatog.com/resources/magic-rules/#R70119c
//! [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
