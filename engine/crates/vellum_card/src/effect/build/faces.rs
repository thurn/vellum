//! Builders for effects that turn or reveal cards.

use crate::counter::CounterKind;
use crate::effect::{
    Amount, ChoiceEffect, Condition, DoorChange, Effect, Objects, Players, Recipients,
    RevealCapped, Revealed, TransformedAttached,
};
use crate::filter::Filter;

/// [`Effect::Transform`]: turn a transforming permanent to its other face.
pub const fn transform(objects: Objects) -> Effect {
    Effect::Transform(objects)
}

/// [`Effect::Flip`]: change a permanent's status to flipped.
pub const fn flip(objects: Objects) -> Effect {
    Effect::Flip(objects)
}

/// [`Effect::ReturnFlipped`]: "return [cards] to the battlefield flipped", under their owners'
/// control. A card that isn't a flip card returns unflipped.
pub const fn return_flipped(cards: Objects) -> Effect {
    Effect::ReturnFlipped(cards)
}

/// [`Effect::TurnFaceUp`]: "turn [objects] face up", with nothing paid, as Hauntwoods Shrieker
/// says. Only a face-down permanent that a card represents is turned up, and one represented by
/// an instant or sorcery card is revealed and stays face down ([CR 701.40g]): "If a manifested
/// permanent that’s represented by an instant or sorcery card would turn face up, its controller
/// reveals it and leaves it face down. Abilities that trigger whenever a permanent is turned
/// face up won’t trigger." A face-down card in exile is turned up whatever card it is, and every
/// player may look at it from then on, as The Creation of Avacyn's "Turn the exiled card face up."
/// says.
///
/// [CR 701.40g]: https://yawgatog.com/resources/magic-rules/#R70140g
pub const fn turn_face_up(objects: Objects) -> Effect {
    Effect::TurnFaceUp(objects)
}

/// [`Effect::TurnFaceDown`]: "turn [objects] face down", as Ixidron says. Each becomes a 2/2
/// creature ([CR 708.2a]): "If a face-up permanent is turned face down by a spell or ability that
/// doesn’t list any characteristics for that object, it becomes a 2/2 face-down creature with no
/// text, no name, no subtypes, and no mana cost." Nothing happens to one that is face down
/// already or is double-faced ([CR 708.2b], [CR 712.13]).
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
/// [CR 708.2b]: https://yawgatog.com/resources/magic-rules/#R7082b
/// [CR 712.13]: https://yawgatog.com/resources/magic-rules/#R71213
pub const fn turn_face_down(objects: Objects) -> Effect {
    Effect::TurnFaceDown(objects)
}

/// [`Effect::Doors`]: "unlock a locked door of [Room]", as Ghostly Keybearer says. The
/// controller of the ability chooses one locked door in all among the doors of `rooms`, as it
/// resolves, and pays nothing. Abilities that trigger on the door or on a full unlock trigger
/// as they do when a player pays ([CR 709.5h]): "These abilities trigger when that permanent is
/// given the appropriate unlocked designation". With no locked door there is no question and
/// nothing happens (see CR 609.3).
///
/// [CR 709.5h]: https://yawgatog.com/resources/magic-rules/#R7095h
pub const fn unlock_a_door(rooms: Objects) -> Effect {
    Effect::Doors {
        rooms,
        how: DoorChange::Unlock,
    }
}

/// [`Effect::Doors`]: "lock or unlock a door of [Room]", as Keys to the House says: an unlocked
/// door is locked and a locked one is unlocked, whichever the controller of the ability
/// chooses. Locking a door triggers nothing.
pub const fn lock_or_unlock_a_door(rooms: Objects) -> Effect {
    Effect::Doors {
        rooms,
        how: DoorChange::LockOrUnlock,
    }
}

/// [`Effect::Reveal`]: show cards to every player.
pub const fn reveal(objects: Objects) -> Effect {
    Effect::Reveal(objects)
}

/// [`Effect::RevealUntil`]: "[player] reveals cards from the top of their library until they
/// reveal a [filter] card", one card at a time, stopping after the first card the filter
/// accepts. With no such card the whole library is revealed (CR 609.3, quoted on [`Effect`]).
/// The cards stay in the library. The outcome, [`Objects::Those`], is every card revealed, and
/// [`Objects::LastOfThose`] is the one the filter accepted.
pub const fn reveal_until(player: Players, filter: Filter) -> Effect {
    Effect::RevealUntil {
        player,
        filter,
        then: None,
    }
}

/// [`Effect::RevealUntil`] that also moves the cards: "[player] reveals cards from the top of
/// their library until they reveal a [filter] card. Put that card [found] and all other cards
/// revealed this way [rest]", as Hermit Druid says. With no such card, every card revealed
/// goes where `rest` names (see CR 609.3). The outcome is every card revealed, and
/// [`Objects::LastOfThose`] is the one the filter accepted.
pub const fn reveal_until_then(player: Players, filter: Filter, then: &'static Revealed) -> Effect {
    Effect::RevealUntil {
        player,
        filter,
        then: Some(then),
    }
}

/// [`ChoiceEffect::RevealUntilCapped`]: [`reveal_until_then`] that also stops once `cards` cards
/// have been revealed, as Thought Dissector's "until an artifact card or X cards are revealed,
/// whichever comes first" does.
pub const fn reveal_until_at_most(
    player: Players,
    filter: Filter,
    cards: Amount,
    then: &'static Revealed,
) -> Effect {
    Effect::Choice(ChoiceEffect::RevealUntilCapped(RevealCapped {
        player,
        filter,
        cards,
        then,
    }))
}

/// [`Effect::ReturnTransformed`]: "return [cards] to the battlefield transformed under their
/// owners' control".
/// ([CR 712.11a](https://yawgatog.com/resources/magic-rules/#R71211a)): "If a spell or
/// ability puts a double-faced card onto the battlefield 'transformed' or 'converted,' it
/// enters the battlefield with its back face up. If a player is instructed to put a card
/// that isn't a double-faced card onto the battlefield transformed or converted, that
/// card stays in its current zone."
pub const fn return_transformed(cards: Objects) -> Effect {
    Effect::ReturnTransformed {
        cards,
        tapped: false,
        under: None,
        counters: None,
    }
}

/// [`Effect::ReturnTransformed`]: "put [cards] onto the battlefield transformed under their
/// owners' control with [count] [kind] counters on them". The counters are on each permanent
/// as it enters, with any its own text or a rule gives it, such as a Saga's lore counter
/// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)). Esper Origins.
pub const fn return_transformed_with(cards: Objects, kind: CounterKind, count: u8) -> Effect {
    Effect::ReturnTransformed {
        cards,
        tapped: false,
        under: None,
        counters: Some((kind, count)),
    }
}

/// [`Effect::ReturnTransformed`]: "return [cards] to the battlefield tapped and transformed under
/// their owners' control", as the Gods of Ixalan say of themselves when they die. A card that
/// isn't double-faced stays where it is ([CR 712.11a]): "If a player is instructed to put a card
/// that isn't a double-faced card onto the battlefield transformed or converted, that card stays
/// in its current zone."
///
/// [CR 712.11a]: https://yawgatog.com/resources/magic-rules/#R71211a
pub const fn return_transformed_tapped(cards: Objects) -> Effect {
    Effect::ReturnTransformed {
        cards,
        tapped: true,
        under: None,
        counters: None,
    }
}

/// [`Effect::ReturnTransformed`]: [`return_transformed_tapped`] "with [count] [kind] counters on"
/// each, placed as it enters (see CR 614.12).
pub const fn return_transformed_tapped_with(
    cards: Objects,
    kind: CounterKind,
    count: u8,
) -> Effect {
    Effect::ReturnTransformed {
        cards,
        tapped: true,
        under: None,
        counters: Some((kind, count)),
    }
}

/// [`Effect::ReturnTransformed`]: "return [cards] to the battlefield transformed
/// under [player's] control".
pub const fn return_transformed_under(cards: Objects, controller: Players) -> Effect {
    Effect::ReturnTransformed {
        cards,
        tapped: false,
        under: Some(controller),
        counters: None,
    }
}

/// [`Effect::ReturnTransformedAttached`]: "return [cards] to the battlefield transformed under
/// [player's] control attached to [host]". An Aura that can't enchant the host stays where it is
/// (see CR 303.4i). Radiant Grace.
pub const fn return_transformed_attached(cards: Objects, under: Players, to: Recipients) -> Effect {
    Effect::ReturnTransformedAttached(TransformedAttached { cards, under, to })
}

/// [`Effect::Meld`]: "exile them, then meld them into [result]", where the partner is a
/// permanent `partner` accepts.
pub const fn meld(partner: Filter) -> Effect {
    Effect::Meld(partner)
}

/// [`Effect::MeldAttacking`]: [`meld`], and "it enters tapped and attacking".
pub const fn meld_attacking(partner: Filter) -> Effect {
    Effect::MeldAttacking(partner)
}

/// [`Condition::MeldPair`]: "if you both own and control this and a [filter] named [its
/// partner]".
pub const fn own_and_control_meld_pair(partner: Filter) -> Condition {
    Condition::MeldPair(partner)
}
