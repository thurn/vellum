//! Builders for tokens, copies and emblems.

use crate::definition::CardDef;
use crate::effect::{Amount, Arrival, BlockingTokens, Effect, Objects, Players};
use crate::index::ExceptIx;

/// [`Effect::CreateTokens`]: "[player] creates [count] [token] tokens"
/// ([CR 701.7a](https://yawgatog.com/resources/magic-rules/#R7017a)): "To create one or
/// more tokens with certain characteristics, put the specified number of tokens with the
/// specified characteristics onto the battlefield."
/// [CR 111.2](https://yawgatog.com/resources/magic-rules/#R1112): "The player who creates
/// a token is its owner. The token enters the battlefield under that player's control."
/// The token's definition is its text
/// ([CR 111.3](https://yawgatog.com/resources/magic-rules/#R1113)).
pub const fn create_tokens(player: Players, token: &'static CardDef, count: u8) -> Effect {
    create_tokens_arriving(player, token, Amount::Fixed(count), Arrival::NONE)
}

/// Creates the specified numbers of different kinds of token in one event (CR 701.7a).
pub const fn create_tokens_together(
    player: Players,
    kinds: &'static [(&'static CardDef, u8)],
) -> Effect {
    Effect::CreateTokensTogether(player, kinds)
}

/// "Create X [first] tokens and X [second] tokens": `count` tokens of each kind in one event, as
/// Farmer Cotton's Halflings and Food. [`create_tokens_together`] takes printed numbers.
pub const fn create_tokens_of_each(
    player: Players,
    tokens: &'static [&'static CardDef],
    count: Amount,
) -> Effect {
    Effect::CreateTokensOfEach {
        player,
        tokens,
        count,
    }
}

/// [`Effect::CreateTokens`] arriving as `arrival` says: "[player] creates [count] tapped
/// [token] tokens", "... that are tapped and attacking", or "... with [n] [kind] counters on
/// them". Tokens that enter tapped never became tapped
/// ([CR 603.2e](https://yawgatog.com/resources/magic-rules/#R6032e)): "An ability that
/// triggers when a permanent “becomes tapped” or “becomes untapped” doesn't trigger if the
/// permanent enters the battlefield in that state."
pub const fn create_tokens_arriving(
    player: Players,
    token: &'static CardDef,
    count: Amount,
    arrival: Arrival,
) -> Effect {
    Effect::CreateTokens {
        player,
        token,
        count,
        arrival,
    }
}

/// [`Effect::CreateTokens`]: "[player] creates [count] tapped [token] tokens", which
/// enter the battlefield tapped (see CR 701.7a). Baloth Prime's Beast and Magda, the
/// Hoardmaster's Treasure.
pub const fn create_tapped_tokens(player: Players, token: &'static CardDef, count: u8) -> Effect {
    create_tokens_arriving(player, token, Amount::Fixed(count), Arrival::TAPPED)
}

/// [`Effect::CreateTokens`]: "[player] creates [count] [token] tokens that are tapped
/// and attacking [attacking] or a planeswalker they control"
/// ([CR 508.4](https://yawgatog.com/resources/magic-rules/#R5084)):
/// "If a creature is put onto the battlefield attacking, its controller chooses which defending
/// player, planeswalker a defending player controls, or battle a defending player protects it's
/// attacking as it enters the battlefield (unless the effect that put it onto the battlefield
/// specifies what it's attacking)." A token whose controller is not attacking one of those
/// players enters tapped and attacks nothing (CR 506.3b, CR 506.3c).
pub const fn create_attacking_tokens(
    player: Players,
    token: &'static CardDef,
    count: u8,
    attacking: Players,
) -> Effect {
    let arrival = Arrival::attacking(attacking);
    create_tokens_arriving(player, token, Amount::Fixed(count), arrival)
}

/// [`Bring::CopiesBlocking`](super::Bring::CopiesBlocking): "For each of these attackers, create a token that's a copy
/// of it and that's blocking it" ([CR 509.4]): "A creature put onto the battlefield this way is
/// “blocking” but, for the purposes of trigger events and effects, it never “blocked.”" Mirror
/// Match.
///
/// [CR 509.4]: https://yawgatog.com/resources/magic-rules/#R5094
pub const fn create_copies_blocking(player: Players, attackers: Objects) -> Effect {
    Effect::Bring(crate::Bring::CopiesBlocking(player, attackers))
}

/// [`Effect::CreateTokensBlocking`]: "[player] creates [count] [token] tokens that are blocking
/// [blocking]" ([CR 509.4]): "A creature put onto the battlefield this way is “blocking” but, for
/// the purposes of trigger events and effects, it never “blocked.”" Brimaz, King of Oreskos.
///
/// [CR 509.4]: https://yawgatog.com/resources/magic-rules/#R5094
pub const fn create_tokens_blocking(
    player: Players,
    token: &'static CardDef,
    count: Amount,
    blocking: Objects,
) -> Effect {
    Effect::CreateTokensBlocking(BlockingTokens {
        player,
        token,
        count,
        blocking,
    })
}

/// [`Effect::CreateTokensAttachedToPlayer`]: "[controller] creates [amount] [token] tokens
/// attached to `[attached_to]`" (CR 303.4i, CR 701.7a).
pub const fn create_tokens_attached_to_player(
    controller: Players,
    token: &'static CardDef,
    amount: Amount,
    attached_to: Players,
) -> Effect {
    Effect::CreateTokensAttachedToPlayer {
        controller,
        token,
        amount,
        attached_to,
    }
}

/// [`Effect::CreateCopies`] of one exact copy: "[player] creates a token that's a copy of
/// [object]"
/// ([CR 707.2](https://yawgatog.com/resources/magic-rules/#R7072)): "When copying an object,
/// the copy acquires the copiable values of the original object's characteristics".
/// A target the effect has moved is copied as it last was
/// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "the effect uses
/// the object's last known information."
pub const fn create_copy(player: Players, of: Objects) -> Effect {
    create_copies_arriving(player, of, Amount::Fixed(1), None, &Arrival::NONE)
}

/// [`Effect::CreateCopies`] of one copy made with the exception at `except` among those the
/// ability's face lists: "[player] creates a token that's a copy of [object], except ...".
pub const fn create_copy_except(player: Players, of: Objects, except: ExceptIx) -> Effect {
    create_copies_arriving(player, of, Amount::Fixed(1), Some(except), &Arrival::NONE)
}

/// [`Effect::CreateCopies`] arriving as `arrival` says: "[player] creates [count] tokens that
/// are copies of [object][, except ...][, tapped and attacking]". Flamerush Rider's "create a
/// token that's a copy of another target attacking creature and that's tapped and attacking"
/// and myriad's copies, "tapped and attacking that player" (see CR 702.116a).
pub const fn create_copies_arriving(
    player: Players,
    of: Objects,
    count: Amount,
    except: Option<ExceptIx>,
    arrival: &'static Arrival,
) -> Effect {
    Effect::CreateCopies {
        player,
        of,
        count,
        except,
        arrival,
    }
}

/// [`Effect::BecomeCopy`] with no exceptions, lasting for `duration`: "[objects] becomes a copy
/// of [of] [duration]" (Shapesharer, Mirrorweave). `of` may be a target card in a graveyard or in
/// exile (Shifting Woodland).
///
/// Each permanent takes the copiable values of the one it copies ([CR 707.2]): "When copying an
/// object, the copy acquires the copiable values of the original object's characteristics".
/// Becoming a copy is not entering the battlefield: the permanent keeps its counters, its status
/// and what it remembers. When `duration` ends, the permanent returns to its previous copiable
/// values (an earlier copy effect still on it, or its own printed values) while keeping its
/// counters, damage and non-copy effects.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
pub const fn become_copy(
    objects: Objects,
    of: Objects,
    duration: crate::continuous::Duration,
) -> Effect {
    Effect::BecomeCopy {
        objects,
        of,
        except: None,
        duration,
    }
}

/// [`Effect::BecomeCopy`] with the exception at `except` among those the ability's face lists:
/// "[objects] becomes a copy of [object], except ...".
///
/// Each permanent takes the copiable values of the one it copies, with the exception at `except` of the ability's own face ([`crate::Face::excepts`])
/// after them ([CR 707.2]): "When copying an object, the copy acquires the copiable values of
/// the original object's characteristics". Those values are what is printed on it, as other
/// copy effects modify them, not what other effects make it ([CR 707.2]). Becoming a copy is
/// not entering the battlefield: the permanent keeps its counters, its status and what it
/// remembers, and nothing that happens as an object enters applies (a permanent that becomes a
/// copy of Dark Depths has no ice counters). The copy effect lasts until the permanent leaves
/// the battlefield or a later copy effect overrides it ([CR 613.2a]), as a copy effect without
/// a duration does. Nothing happens if what it copies has left the battlefield.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
/// [CR 613.2a]: https://yawgatog.com/resources/magic-rules/#R6132a
pub const fn become_copy_except(objects: Objects, of: Objects, except: ExceptIx) -> Effect {
    Effect::BecomeCopy {
        objects,
        of,
        except: Some(except),
        duration: crate::continuous::Duration::Indefinite,
    }
}

/// [`Effect::CopySpell`] of one copy made with the exception at `except` among those the
/// ability's face lists, for which its controller may choose new targets: "Copy [spell], except
/// .... You may choose new targets for the copy."
///
/// "Copy [spells][ [count] times][, except ...]. You may choose new targets for the copy"
/// ([CR 707.10]): "To copy a spell, activated ability, or triggered ability means to put a
/// copy of it onto the stack; a copy of a spell isn't cast ... A copy of a spell or ability
/// copies both the characteristics of the spell or ability and all decisions made for it,
/// including modes, targets, the value of X, and additional or alternative costs." The
/// ability's controller controls and owns the copies. `except` names an exception of the
/// ability's own face ([`crate::Face::excepts`]), as Fork's "except that the copy is red".
/// With `new_targets`, the controller may choose new targets for each copy as it is made
/// ([CR 707.10c]): "The player may leave any number of the targets unchanged, even if those
/// targets would be illegal. If the player chooses to change some or all of the targets,
/// the new targets must be legal." A spell that has left the stack is not copied, except
/// the ability's own spell ([`Objects::This`], as storm's), copied as it last existed there.
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
/// [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c
pub const fn copy_spell_except(spells: Objects, except: ExceptIx) -> Effect {
    Effect::CopySpell {
        spells,
        count: Amount::Fixed(1),
        except: Some(except),
        new_targets: true,
        controller: Players::You,
    }
}

/// [`Effect::CopySpell`] of one copy, for which its controller may choose new targets: "Copy
/// [spell]. You may choose new targets for the copy", as conspire's and demonstrate's copy
/// ([`copy_spell_except`] has the rules).
pub const fn copy_spell(spells: Objects) -> Effect {
    copy_spell_for(Players::You, spells)
}

/// "Double the value of X", of a spell on the stack
/// ([`StackEffect::DoubleX`](crate::StackEffect::DoubleX)).
pub const fn double_x(spell: Objects) -> Effect {
    Effect::OnStack(crate::StackEffect::DoubleX(spell))
}

/// "Have the value of X become [value]", of a spell or activated ability on the stack
/// ([`StackEffect::SetX`](crate::StackEffect::SetX)).
pub const fn set_x(target: Objects, value: u8) -> Effect {
    Effect::OnStack(crate::StackEffect::SetX { target, value })
}

/// [`Effect::CopySpell`] of one copy with no choice of new targets: "Copy [spell]."
pub const fn copy_spell_keeping_targets(spells: Objects) -> Effect {
    Effect::CopySpell {
        spells,
        count: Amount::Fixed(1),
        except: None,
        new_targets: false,
        controller: Players::You,
    }
}

/// [`Effect::CopySpell`] of `count` copies, for each of which its controller may choose new
/// targets: "Copy [spell or ability] X times. You may choose new targets for the copies."
pub const fn copy_spell_times(spells: Objects, count: Amount) -> Effect {
    Effect::CopySpell {
        spells,
        count,
        except: None,
        new_targets: true,
        controller: Players::You,
    }
}

/// [`Effect::CopySpell`] of one copy that `controller` puts on the stack and controls, and for
/// which they may choose new targets: demonstrate's "That player copies the spell and may
/// choose new targets for that copy" ([CR 702.144a]), where `controller` is the opponent
/// chosen ([`Players::Chosen`]). A copy of a spell is owned and controlled by the player who
/// put it on the stack ([CR 707.10]).
///
/// [CR 702.144a]: https://yawgatog.com/resources/magic-rules/#R702144a
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
pub const fn copy_spell_for(controller: Players, spells: Objects) -> Effect {
    Effect::CopySpell {
        spells,
        count: Amount::Fixed(1),
        except: None,
        new_targets: true,
        controller,
    }
}

/// [`Effect::CopySpell`] of one copy made with the exception at `except` among those the
/// ability's face lists, with no choice of new targets: "Copy [spell], except ...."
pub const fn copy_spell_except_keeping_targets(spells: Objects, except: ExceptIx) -> Effect {
    Effect::CopySpell {
        spells,
        count: Amount::Fixed(1),
        except: Some(except),
        new_targets: false,
        controller: Players::You,
    }
}

/// [`Effect::GetEmblem`]: "[player] gets an emblem with [abilities]"
/// ([CR 114.2](https://yawgatog.com/resources/magic-rules/#R1142)): "This means that
/// [player] puts an emblem with [ability] into the command zone. The emblem is both
/// owned and controlled by that player." Its card lists it in [`CardDef::tokens`].
pub const fn get_emblem(player: Players, emblem: &'static CardDef) -> Effect {
    Effect::GetEmblem { player, emblem }
}

/// [`ChoiceEffect::CreateCopiesForControllers`](crate::ChoiceEffect::CreateCopiesForControllers):
/// "for each of [objects], its controller creates a token that's a copy of it".
pub const fn create_copies_for_controllers(of: Objects) -> Effect {
    Effect::Choice(crate::ChoiceEffect::CreateCopiesForControllers { of })
}

/// [`ChoiceEffect::CreateCopyOfOne`](crate::ChoiceEffect::CreateCopyOfOne): "create a token that's a
/// copy of one of them", where the permanents are those that a "one or more ... enter" ability
/// triggered on ([`Objects::Carried`]). The ability's controller chooses one of `among` as the
/// instruction is reached (see CR 608.2d) and creates the token. One that has left the battlefield
/// since the ability triggered is offered too, and is copied as it last existed there
/// ([CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
/// information." The outcome is the token.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const fn create_copy_of_one(among: Objects) -> Effect {
    Effect::Choice(crate::ChoiceEffect::CreateCopyOfOne { among })
}

/// [`ChoiceEffect::MayCopyCardThatLeft`](crate::ChoiceEffect::MayCopyCardThatLeft): "you may have
/// [`objects`] become a copy of [`matching`] card from among those cards [`duration`]", where the
/// cards are the printed cards carried by a "one or more cards leave a graveyard" trigger. The
/// ability's controller may choose one of them, filtered by `matching` on its characteristics in a
/// graveyard (its front face, or both halves of a split card), and `objects` become a copy of it
/// with its printed copiable values ([CR 707.2]). Skipped when no carried card matches or no
/// permanent in `objects` is on the battlefield.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
pub const fn may_copy_card_that_left(
    objects: Objects,
    matching: crate::Filter,
    duration: crate::Duration,
) -> Effect {
    Effect::Choice(crate::ChoiceEffect::MayCopyCardThatLeft {
        objects,
        matching,
        duration,
    })
}
