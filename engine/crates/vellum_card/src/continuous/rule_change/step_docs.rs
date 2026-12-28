//! Documentation for the rule changes about what happens in a step ([`super::Governed`]).
//!
//! # `DrawDuringDrawStepOf`
//!
//! "You draw a card during each opponent's draw step.": the player draws one card in the draw
//! step of each of these players, right after that player's own draw and before anyone receives
//! priority. It is no triggered ability, as the ruling on the emblem of Teferi, Who Slows the
//! Sunset says, so nothing goes on the stack ([CR 504.1]): "First, the active player draws a
//! card. This turn-based action doesn't use the stack." Each object that says it makes a draw of
//! its own. Made with [`crate::When::AsUsual`] for "you", whom the players are read for.
//!
//! [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041
