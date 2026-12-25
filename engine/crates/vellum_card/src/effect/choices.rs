//! What [`Effect::Choice`](super::Effect::Choice) holds: the choices a player makes as an
//! instruction is reached that are neither one pick among objects
//! ([`Effect::Choose`](super::Effect::Choose)) nor a value every player learns.
//!
//! The value every player learns is [`Effect::ChooseValue`](super::Effect::ChooseValue)'s:
//! "[Player] chooses a [kind]" as the instruction is reached
//! ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)), kept for "the chosen
//! name": the name of a card of the game or "another card"
//! ([CR 201.4](https://yawgatog.com/resources/magic-rules/#R2014)). Its `among` restricts names
//! to those of cards it accepts as printed and "another card" ("a nonland card name"), or
//! restricts card types ("artifact or land").

use super::{Objects, Players};
use crate::characteristics::Subtype;
use crate::continuous::ChosenKind;
use crate::counter::CounterKind;
use crate::definition::CardDef;
use crate::filter::Filter;
use crate::prompt::Prompt;

/// A choice made as an instruction is reached ([CR 608.2d]): "If an effect of a spell or ability
/// offers any choices other than choices already made as part of casting the spell, activating
/// the ability, or otherwise putting the spell or ability on the stack, the player announces
/// these while applying the effect."
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[derive(Clone, Copy, Debug)]
pub enum ChoiceEffect {
    /// "Then secretly choose Human, Merfolk, or Goblin": the ability's controller chooses one of
    /// `among`, and the source remembers the value and who chose it. No other player learns it
    /// until it is revealed as a cost ([`crate::CostAction::RevealChoice`]), and only the player
    /// who chose it can reveal it. A later secret choice of the same object replaces it. The two
    /// abilities are linked ([CR 607.2d]): "The second ability refers only to a choice made as a
    /// result of the first ability."
    ///
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    ChooseSecretly {
        kind: ChosenKind,
        among: &'static [Subtype],
    },
    /// "For each player, [do something to] up to one [permanent] that player controls": the
    /// ability's controller chooses, for each of `players` in turn order from the active player,
    /// up to one permanent that player controls and `among` accepts. These are no targets. The
    /// next instruction acts on every permanent chosen, at once, as
    /// [`Objects::Those`](super::Objects::Those).
    ChooseForEachPlayer {
        players: Players,
        among: Filter,
        prompt: Prompt,
    },
    /// "Create your choice of a [token], a [token], or a [token]": the ability's controller
    /// chooses one of `tokens` as the instruction is reached ([CR 608.2d]), and creates one.
    /// The card's text has no "choose one", so the ability is not modal ([CR 700.2]) and
    /// nothing is chosen as it is activated. Transmutation Font.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
    CreateOneOf { tokens: &'static [&'static CardDef] },
    /// "Put a lore counter on [permanent] or remove one from it": the ability's controller
    /// chooses as the instruction is reached ([CR 608.2d]), for the one permanent `on` names.
    /// The removal is offered only if it has a counter of `kind`, and with one option nothing
    /// is asked. The text has no "choose one", so the ability is not modal ([CR 700.2]).
    /// Sigurd, Jarl of Ravensthorpe.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
    PutOrRemoveCounter { on: Objects, kind: CounterKind },
}
