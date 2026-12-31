//! Builders for continuous effects, control changes and a permanent's status: tapped,
//! phased out, attached, prepared or regenerating.

use crate::continuous::{Duration, Governed, ManaChange, Modification, RuleChange, When};
use crate::effect::{
    Amount, ByChoice, ChoiceEffect, Effect, KeywordEffect, Objects, Players, RegenerateThen,
};
use crate::filter::Filter;
use crate::index::AbilityIx;

/// [`Effect::Modify`]: "[objects] get, gain or become [modifications] [duration]", the
/// parts of one effect that begin together.
///
/// "[Objects] get, gain or become [modifications] [duration]": a continuous effect from a
/// resolving spell or ability ([CR
/// 611.2a](https://yawgatog.com/resources/magic-rules/#R6112a)): it "lasts as long as stated by
/// the spell or ability creating it (such as 'until end of turn')." What it affects is settled
/// as it begins ([CR 611.2c](https://yawgatog.com/resources/magic-rules/#R6112c)): "the set of
/// objects it affects is determined when that continuous effect begins. After that point, the
/// set won't change." Its modifications are the parts of one effect, which begin together with
/// one timestamp and each apply in their own layer ([CR
/// 613.6](https://yawgatog.com/resources/magic-rules/#R6136)): "If an effect should be applied
/// in different layers and/or sublayers, the parts of the effect each apply in their
/// appropriate ones."
pub const fn modify(
    objects: Objects,
    modifications: &'static [Modification],
    duration: Duration,
) -> Effect {
    Effect::Modify {
        objects,
        modifications,
        duration,
    }
}

/// [`Effect::ChangeText`]: "change the text of [objects] by replacing all instances of
/// [words] [duration]", such as "one basic land type with another"
/// ([`crate::TextWords::LandTypes`]).
///
/// "Change the text of [objects] by replacing all instances of [words] [duration]", where the
/// words are "one color word with another or one basic land type with another" or one half of
/// that ([`crate::TextWords`]): a text-changing effect ([CR 612.1]): "Some continuous effects
/// change an object’s text. This can apply to any words or symbols printed on that object". Its
/// controller chooses the two words as it resolves (CR 608.2d), and the effect is on each
/// object, a spell or a permanent, as it is then. Only the object's own text changes
/// ([CR 612.3]): "any abilities that are granted to an object can't be modified by
/// text-changing effects that affect that object".
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
/// [CR 612.3]: https://yawgatog.com/resources/magic-rules/#R6123
pub const fn change_text(objects: Objects, words: crate::TextWords, duration: Duration) -> Effect {
    Effect::ChangeText {
        objects,
        words,
        duration,
    }
}

/// [`Effect::ExchangeControl`]: "exchange control of [first] and [second]". Each gets the other's controller,
/// together, for the rest of the game, unless one side names nothing to exchange
/// ([CR 701.12a](https://yawgatog.com/resources/magic-rules/#R70112a)): "if the entire
/// exchange can't be completed, no part of the exchange occurs."
///
/// One side may be a spell on the stack, whose controller changes for as long as it is there:
/// "exchange control of this creature and that spell". Perplexing Chimera.
///
/// The same operand twice is one of two permanents, which exchange with each other: "exchange
/// control of two target permanents".
pub const fn exchange_control(first: Objects, second: Objects) -> Effect {
    Effect::ExchangeControl(first, second)
}

/// [`Effect::ExchangeRulesText`]: "[duration], exchange the text boxes of [first] and [second]". Each
/// permanent loses its rules text and has the rules text the other had, abilities and keywords
/// alike, and nothing else of it changes. The texts are those of the moment of the exchange, and
/// neither changes when only one of the permanents is still there
/// ([CR 701.12a](https://yawgatog.com/resources/magic-rules/#R70112a)): "if the entire
/// exchange can't be completed, no part of the exchange occurs." One of the two leaving later does
/// not end the effect on the other. Exchange of Words.
///
/// The same operand twice is one of two permanents, as in [`exchange_control`].
pub const fn exchange_rules_text(first: Objects, second: Objects, duration: Duration) -> Effect {
    Effect::ExchangeRulesText(first, second, duration)
}

/// [`Effect::ExchangeLife`]: "exchange life totals with [player]", of the controller and that player
/// ([CR 701.12c]): "When life totals are exchanged, each player gains or loses the amount of
/// life necessary to equal the other player's previous life total." Nothing happens when
/// one of them can't gain or lose that life ([CR 119.7], [CR 119.8]). What it did is the
/// life its controller lost, so [`crate::Condition::Did`] after it is "if you lost life this
/// way" and [`crate::Amount::ThatMany`] is how much. Mister Negative.
///
/// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
/// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
/// [CR 701.12c]: https://yawgatog.com/resources/magic-rules/#R70112c
pub const fn exchange_life(with: Players) -> Effect {
    Effect::ExchangeLife { with }
}

/// [`Effect::ExchangeLifeAndPower`]: "exchange [player]'s life total with [object]'s power"
/// ([CR 701.12g]): "each value becomes equal to the previous value of the other. If either of
/// those values is a life total, the affected player gains or loses the amount of life necessary
/// to equal the other value." The creature's base power becomes the previous life total for as
/// long as it is on the battlefield, so its counters and other changes of its power still apply
/// to the new base. Nothing happens when the player can't gain or lose that life, or when the
/// object is no creature on the battlefield ([CR 701.12a]). Evra, Halcyon Witness.
///
/// [CR 701.12a]: https://yawgatog.com/resources/magic-rules/#R70112a
/// [CR 701.12g]: https://yawgatog.com/resources/magic-rules/#R70112g
pub const fn exchange_life_and_power(player: Players, object: Objects) -> Effect {
    Effect::ExchangeLifeAndPower { player, object }
}

/// [`Effect::ExchangeLifeAndToughness`]: "exchange [player]'s life total with [object]'s
/// toughness", as [`exchange_life_and_power`] does with power (see CR 701.12g). Tree of
/// Perdition.
pub const fn exchange_life_and_toughness(player: Players, object: Objects) -> Effect {
    Effect::ExchangeLifeAndToughness { player, object }
}

/// [`Effect::ChangeRule`]: "[rule change] [duration]".
pub const fn change_rule(rule: &'static RuleChange, duration: Duration) -> Effect {
    Effect::ChangeRule { rule, duration }
}

/// [`Effect::Goad`]: "goad [objects]".
pub const fn goad(objects: Objects) -> Effect {
    Effect::Goad(objects)
}

/// "They're goaded for the rest of the game", of [`Objects::Those`]: [`Governed::GoadedMatching`]
/// with no duration (see CR 611.2a), by the controller of what resolves. Dack Fayden, Helping Hand.
pub const fn goad_those_for_the_game() -> Effect {
    static GOADED: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::GoadedMatching(Objects::Those),
        when: When::AsUsual,
    };
    change_rule(&GOADED, Duration::Indefinite)
}

/// [`ChoiceEffect::ClaimFromNext`]: "starting with you and proceeding in the chosen direction,
/// each player chooses a creature controlled by the next player in that direction. Each player
/// gains control of the creature they chose", to the left, or to the right where `left` is false.
pub const fn claim_from_next(left: bool, among: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::ClaimFromNext { left, among })
}

/// [`ChoiceEffect::EachChoosesByType`]: "starting with you, each player chooses an artifact, a
/// creature, and a land from among the permanents controlled by" `of`, who is read for each
/// chooser as "that player".
pub const fn each_chooses_by_type(types: &'static [crate::Types], of: &'static Players) -> Effect {
    Effect::Choice(ChoiceEffect::EachChoosesByType { types, of })
}

/// [`ChoiceEffect::RotateNonlands`]: "each player gains control of all nonland permanents other than
/// [this] controlled by the next player" to the left, or to the right where `left` is false.
pub const fn rotate_nonlands(left: bool) -> Effect {
    Effect::Choice(ChoiceEffect::RotateNonlands(left))
}

/// [`ChoiceEffect::EachTakesFromRight`]: "each player gains control of a [permanent] of your choice
/// controlled by the player to their right".
pub const fn each_takes_from_right(filter: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::EachTakesFromRight { filter })
}

/// [`ChoiceEffect::DistributeControlToOpponents`]: "for each of [permanents], choose a different
/// opponent. Each opponent gains control of the permanent for which they were chosen".
pub const fn distribute_control_to_opponents(permanents: Objects) -> Effect {
    Effect::Choice(ChoiceEffect::DistributeControlToOpponents(permanents))
}

/// [`KeywordEffect::NoteManaSpent`]: "note the type of mana spent to pay this activation cost".
pub const fn note_mana_spent() -> Effect {
    Effect::Keyword(&KeywordEffect::NoteManaSpent)
}

/// [`KeywordEffect::NoteManaAmountSpent`]: "note the type and amount of mana spent to pay this
/// activation cost".
pub const fn note_mana_amount_spent() -> Effect {
    Effect::Keyword(&KeywordEffect::NoteManaAmountSpent)
}

/// [`Effect::ChangeMana`]: "[duration], whenever a player taps ... for mana, that player adds
/// an additional ...".
pub const fn change_mana(change: &'static ManaChange, duration: Duration) -> Effect {
    Effect::ChangeMana { change, duration }
}

/// [`Effect::SetPrepared`]: "[permanents] become prepared."
pub const fn prepare(objects: Objects) -> Effect {
    Effect::SetPrepared {
        objects,
        prepared: true,
    }
}

/// [`Effect::SetPrepared`]: "[permanents] become unprepared."
pub const fn unprepare(objects: Objects) -> Effect {
    Effect::SetPrepared {
        objects,
        prepared: false,
    }
}

/// [`Effect::PhaseOut`]: "[permanents] phase out" ([CR 702.26b]): "If a permanent phases out, its status changes to
/// “phased out.” Except for rules and effects that specifically mention phased-out
/// permanents, a phased-out permanent is treated as though it does not exist." Attachments go
/// too (CR 702.26g), and all phase in as their controller untaps ([CR 502.1]).
///
/// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
/// [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021
pub const fn phase_out(objects: Objects) -> Effect {
    Effect::PhaseOut(objects)
}

/// [`crate::KeywordEffect::PhaseSwap`]: "Simultaneously, all phased-out [matching permanents] phase in
/// and all [matching permanents] with phasing phase out."
pub const fn phase_swap(filter: &'static Filter) -> crate::KeywordEffect {
    crate::KeywordEffect::PhaseSwap { filter }
}

/// [`Effect::PhaseOutUntilThisLeaves`]: "[permanents] phase out until this leaves the
/// battlefield". What the instruction acted on, as `those()` and "that many", is the permanents
/// it phased out.
pub const fn phase_out_until_this_leaves(objects: Objects) -> Effect {
    Effect::PhaseOutUntilThisLeaves {
        objects,
        tapped: false,
    }
}

/// [`phase_out_until_this_leaves`], with "Tap that creature as it phases in this way." It is tapped
/// as it phases in, so nothing sees it untapped and no "becomes tapped" ability triggers. Oubliette.
pub const fn phase_out_until_this_leaves_tapped(objects: Objects) -> Effect {
    Effect::PhaseOutUntilThisLeaves {
        objects,
        tapped: true,
    }
}

/// [`KeywordEffect::PhaseOutUntilVisitRoll`]: "[permanents] phase out until you roll a [most] or
/// less while rolling to visit your Attractions". Ferris Wheel.
pub const fn phase_out_until_visit_roll(objects: Objects, most: u8) -> KeywordEffect {
    KeywordEffect::PhaseOutUntilVisitRoll { objects, most }
}

/// [`Effect::Regenerate`]: "regenerate [permanents]" ([CR 701.19a]): "If the effect of a resolving
/// spell or ability regenerates a permanent, it creates a replacement effect that protects the
/// permanent the next time it would be destroyed this turn."
///
/// [CR 701.19a]: https://yawgatog.com/resources/magic-rules/#R70119a
pub const fn regenerate(objects: Objects) -> Effect {
    Effect::Regenerate(objects)
}

/// [`Effect::RegenerateThen`]: "Regenerate [permanents]", and what follows when this shield is used.
/// `then` is the place on the face of the ability that says it. One written with
/// [`crate::Trigger::REFLEXIVE`] is "When it regenerates this way, [effect]", which uses the stack
/// (see CR 603.12). One written with [`crate::Replacement::IF_REGENERATED`] is "[effect] if it
/// regenerates this way", which happens as the permanent is tapped, as part of the replacement (see
/// CR 614.6), and names that permanent as [`Objects::Carried`]. Each shield has its own: two
/// activations make two shields, another shield does nothing more, and one that expires unused does
/// nothing. Skeleton Scavengers, Debt of Loyalty.
pub const fn regenerate_then(objects: Objects, then: u8) -> Effect {
    Effect::RegenerateThen(RegenerateThen {
        objects,
        then: AbilityIx::new(then),
        player: None,
    })
}

/// [`regenerate_then`] whose shield keeps `player`, settled as this instruction is reached (see
/// [CR 608.2h]), as in "Choose target opponent. Regenerate this creature. When it regenerates this
/// way, that player may draw a card." The ability at `then` names that player as
/// [`Players::ThatPlayer`]. Each activation makes a shield with a player of its own. Soldevi Sentry.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const fn regenerate_then_for(objects: Objects, then: u8, player: Players) -> Effect {
    Effect::RegenerateThen(RegenerateThen {
        objects,
        then: AbilityIx::new(then),
        player: Some(player),
    })
}

/// [`Effect::RemoveAllDamage`]: "all damage already dealt to [permanents] is healed", the removal
/// of all damage marked on them. Unlike regeneration it taps nothing and removes nothing from
/// combat, and it leaves no shield. Damage from a source with deathtouch no longer counts either.
pub const fn remove_all_damage(objects: Objects) -> Effect {
    Effect::RemoveAllDamage(objects)
}

/// [`Effect::Attach`]: "attach [objects] to [host]".
pub const fn attach(objects: Objects, to: Objects) -> Effect {
    Effect::Attach { objects, to }
}

/// [`Effect::PutOntoAttachedToPlayer`]: "return [cards] to the battlefield attached to
/// [player]" (see [CR 303.4f](https://yawgatog.com/resources/magic-rules/#R3034f)). A card that
/// can't enchant that player stays where it is. Lynde, Cheerful Tormentor.
pub const fn put_onto_attached_to_player(cards: Objects, player: Players) -> Effect {
    Effect::PutOntoAttachedToPlayer { cards, player }
}

/// [`Effect::AttachToPlayer`]: "attach [aura] to [player]". The Aura stays where it is if it
/// can't enchant that player, which is asked as the instruction is carried out and targets
/// nobody.
pub const fn attach_to_player(aura: Objects, player: Players) -> Effect {
    Effect::AttachToPlayer { aura, player }
}

/// [`Effect::ReattachAura`]: "attach [aura] to another permanent it can enchant".
pub const fn reattach_aura(aura: Objects) -> Effect {
    Effect::ReattachAura { aura }
}

/// [`Effect::ReattachEachToChosenOpponent`]: "for each [Aura], attach it to an opponent of your
/// choice". The controller of the effect chooses an opponent for each Aura apart from the others,
/// so several may go to one opponent, and targets nobody. Only an opponent the Aura can enchant
/// may be chosen ([CR 608.2d]): "The player can’t choose an option that’s illegal or impossible".
/// An Aura that can enchant none of them stays where it is. Then all of them move. The outcome is
/// the Auras that moved. The Unluckiest Planeswalker.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub const fn reattach_each_to_chosen_opponent(auras: Objects) -> Effect {
    Effect::ReattachEachToChosenOpponent(auras)
}

/// [`Effect::UntapUpTo`]: "[player] untaps up to [count] [permanents]", of their choice as the
/// instruction is reached
/// ([CR 701.26b](https://yawgatog.com/resources/magic-rules/#R70126b)): "To untap a permanent,
/// rotate it back to the upright position from a sideways position. Only tapped permanents can
/// be untapped." The permanents are any the expression names, whoever controls them.
pub const fn untap_up_to(player: Players, count: u8, permanents: Objects) -> Effect {
    Effect::UntapUpTo {
        player,
        count: Amount::Fixed(count),
        permanents,
    }
}

/// [`Effect::ModifyByChoice`]: "[objects] gain your choice of [keyword] or [keyword]
/// [duration]" ([`ByChoice`]).
pub const fn modify_by_choice(
    objects: Objects,
    choices: &'static [Modification],
    duration: Duration,
) -> Effect {
    Effect::ModifyByChoice(ByChoice {
        objects,
        choices,
        duration,
    })
}

/// [`Effect::BecomeBlocked`]: "[creatures] becomes blocked", though no creature blocks it.
pub const fn become_blocked(attackers: Objects) -> Effect {
    Effect::BecomeBlocked(attackers)
}

/// [`ChoiceEffect::ExchangeChosenControl`](crate::ChoiceEffect::ExchangeChosenControl): "choose
/// any number of [permanents] one of [the two players] controls and the same number the other
/// controls. Those players exchange control of them".
pub const fn exchange_chosen_control(between: Players, among: Filter) -> Effect {
    Effect::Choice(crate::ChoiceEffect::ExchangeChosenControl { between, among })
}
