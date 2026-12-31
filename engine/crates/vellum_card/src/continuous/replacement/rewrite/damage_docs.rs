//! The full rules of the variants of [`Rewrite`](super::Rewrite)
//! about damage, prevention and destruction,
//! one section for each variant. The module holds no code.
//!
//! # `Instead`
//!
//! The ability's [`body`](crate::Ability::body) happens instead: of a draw
//! ([`Replacement::draws`]), a destruction ([`Replacement::if_destroyed`]) or the loss of the
//! game ([`Replacement::IF_YOU_WOULD_LOSE`]).
//!
//! # `PreventAndAddCounters`
//!
//! Prevents all of the damage ([`Replaced::DamageToThis`]) and puts that many counters of
//! this kind on the permanent with the ability ([CR 615.5]): "Some prevention effects also
//! include an additional effect, which may refer to the amount of damage that was prevented.
//! The prevention takes place at the time the original event would have happened; the rest
//! of the effect takes place immediately afterward." Damage that several sources deal at the
//! same time is prevented as one event, so one total of counters is put. Damage that can't
//! be prevented is dealt, and the counters are put all the same (see CR 615.12).
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
//!
//! # `PreventAndPutCounter`
//!
//! [`Rewrite::PreventAndAddCounters`] with one counter for each source that would deal damage,
//! however much, of damage to a player ([`Replaced::DamageTo`]), to this permanent
//! ([`Replaced::DamageToThis`]), or matching [`Replaced::Damage`]. Damage that can't be
//! prevented puts one too (see CR 615.12). Nine Lives, Ironscale Hydra.
//!
//! # `PreventOnePerCounterRemoved`
//!
//! "For each 1 damage, if it has such a counter, remove one and prevent that 1 damage": damage
//! beyond the counters is dealt. Sources that deal damage at the same time share the counters,
//! which come off once all of it has been replaced (see CR 510.2). Damage that can't be
//! prevented is dealt and removes them all the same (see CR 615.12). Rock Hydra.
//!
//! # `PreventAndRemoveOneCounter`
//!
//! While this permanent has a counter of this kind, prevent all damage to it and remove
//! one such counter per simultaneous damage event (see CR 615.5). Damage that can't be
//! prevented is dealt and still removes one counter (see CR 615.12).
//!
//! # `PreventAndTrigger`
//!
//! Prevents all of the damage ([`Replaced::DamageToThis`]), and the ability of the face at this
//! place, one written with [`crate::Trigger::REFLEXIVE`], triggers and carries the amount
//! prevented ([`Amount::Carried`]): "When damage is prevented this way, this creature deals
//! that much damage to any other target." ([CR 603.12]) Damage that several sources deal at
//! the same time is prevented as one event, so the ability triggers once for all of it.
//! Damage that can't be prevented is dealt and triggers nothing.
//!
//! [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
//!
//! # `PreventAndMill`
//!
//! Prevents all of the damage ([`Replaced::Damage`]), and these players each mill that many
//! cards, "you" being the controller of the permanent with the ability: "prevent that damage
//! and each opponent mills that many cards" ([`Replacement::prevents_damage_to_mill`]). As
//! with [`Rewrite::PreventAndAddCounters`], the mill takes place immediately after the damage
//! would have been dealt (see CR 615.5), once for all the damage dealt at that time, and
//! also for damage that can't be prevented (see CR 615.12), which is dealt.
//!
//! # `PreventAndExileTop`
//!
//! "Prevent that damage and exile that many cards from the top of your library" ([CR 615.5]):
//! as [`Rewrite::PreventAndMill`], but the controller of the permanent with the ability exiles
//! the cards instead. Damage that can't be prevented is dealt, and the cards are exiled all
//! the same ([CR 615.12]). Gloom Surgeon.
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
//! [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
//!
//! # `PreventAndGainLife`
//!
//! "Prevent that damage. You gain life equal to the damage prevented this way", "you" being the
//! controller of the permanent with the ability ([`Replacement::prevents_damage_to_gain_life`]).
//! As with [`Rewrite::PreventAndAddCounters`], the life is gained immediately after the damage
//! would have been dealt (see CR 615.5), once for all the damage dealt at that time. Damage
//! that can't be prevented is dealt, and gains no life, as none of it was "prevented this way".
//!
//! # `PreventAndAddCountersToDamaged`
//!
//! "Prevent that damage. Put a [kind] counter on that creature for each 1 damage prevented
//! this way": on the permanent that would be dealt the damage, not the one with the ability
//! ([`Replacement::prevents_damage_for_counters_on_damaged`]). When and for which damage is as
//! [`Rewrite::PreventAndGainLife`] says.
//!
//! # `PreventAndCreateTokens`
//!
//! "Prevent that damage. Create a [token] for each 1 damage prevented this way", under the
//! control of the controller of the permanent with the ability
//! ([`Replacement::prevents_damage_for_tokens`]). When and for which damage is as
//! [`Rewrite::PreventAndGainLife`] says.
//!
//! # `ExileAndMayPlayFree`
//!
//! "Instead exile that spell and you may play that card without paying its mana cost"
//! ([`Replaced::CounteredByYou`]). The controller of the permanent with the ability is offered
//! the card at once, while what would have countered the spell is still resolving, whatever the
//! card's timing. A card not played stays in exile.
//!
//! # `PreventAndBothDrawHalf`
//!
//! Prevents all of the damage ([`Replaced::Damage`]) that the permanent with the ability would
//! deal to a player, and its controller and that player each draw half that many cards,
//! rounded down ([`Replacement::prevents_damage_and_both_draw_half`]). As with
//! [`Rewrite::PreventAndMill`], the cards are drawn immediately after the damage would have
//! been dealt (see CR 615.5), and also for damage that can't be prevented (see CR 615.12).
//!
//! # `PreventAndSourceControllerDraws`
//!
//! Prevents all of the damage ([`Replaced::DamageToThis`]), and the controller of the source that
//! would deal it draws that many cards
//! ([`Replacement::prevents_damage_and_source_controller_draws`]). As with
//! [`Rewrite::PreventAndMill`], the cards are drawn immediately after the damage would have been
//! dealt (see CR 615.5). They are as many as the damage "prevented this way", so damage that
//! can't be prevented is dealt and draws none.
//!
//! # `PreventAndGiveToOpponent`
//!
//! "Prevent this damage and have the controller choose an opponent to gain control": all of the
//! damage ([`Replaced::DamageToThis`]) is prevented, and the controller of the permanent chooses
//! an opponent, who gains control of it for the rest of the game
//! ([`Replacement::prevents_damage_and_gives_to_opponent`]). Damage that several sources deal at
//! the same time is one event and gives it away once. Damage that can't be prevented is dealt,
//! and the permanent changes hands all the same (see CR 615.12).
//!
//! # `InsteadDamagedPlayerExiles`
//!
//! "That player exiles that many cards from the top of their library instead" ([CR 614.1a]):
//! Crumbling Sanctuary. It is no prevention effect, so it replaces damage that can't be
//! prevented too.
//!
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//!
//! # `CountersOnThisAndDamagedPlayerMills`
//!
//! [`Rewrite::InsteadDamagedPlayerMills`], and that many of these counters go on the permanent
//! with the ability, which would deal the damage
//! ([`Replacement::damage_to_player_for_counters_and_mill`]).
//!
//! # `PreventHalfRoundedUp`
//!
//! "Prevent half that damage, rounded up" ([CR 615.1]): of the damage as it is when this is
//! applied ([CR 616.1]), so doubling it first and halving it first differ. Damage that can't
//! be prevented is dealt in full. Gisela, Blade of Goldnight.
//!
//! [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
//!
//! # `HalveRoundedDown`
//!
//! Halves the replaced number of counters ([`Replaced::Counters`]), rounded down: "half that
//! many of each of those kinds of counters ... rounded down". One counter becomes none.
//! Of damage ([`Replacement::halves_damage_matching`]), 1 becomes none too. That prevents
//! nothing, so it halves damage that can't be prevented.
//!
//! # `DealtTo`
//!
//! Deals the damage ([`Replaced::DamageTo`], [`Replaced::Damage`]) to this permanent instead, a redirection effect
//! ([CR 614.9]): "Some effects replace damage dealt to one battle, creature, planeswalker, or
//! player with the same damage dealt to another battle, creature, planeswalker, or player;
//! such effects are called redirection effects." It is not prevention, so damage that can't
//! be prevented is redirected too. With no such permanent on the battlefield it does
//! nothing. The engine reads [`Objects::AttachedTo`] and [`Objects::This`]. A resolved
//! [`crate::Effect::ReplaceDamage`] also has a target or a chosen permanent dealt it, among
//! others the damage to the permanent with the ability: "all damage that would be dealt to
//! it this turn is dealt to target creature instead" (Karona's Zealot).
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//!
//! # `DealtToItsController`
//!
//! Deals the damage to that permanent's controller instead ([CR 614.9]), of a static ability about
//! the damage to a permanent: "All damage that would be dealt to enchanted creature is dealt to
//! its controller instead." The player is the permanent's controller as the damage would be dealt.
//! The source stays the same, combat damage stays combat damage, and damage that can't be
//! prevented is redirected too. Treacherous Link.
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//!
//! # `RedirectNext`
//!
//! Deals only the next `amount` damage to `to` instead ([CR 614.9]), of a resolved
//! [`crate::Effect::ReplaceDamage`]: "The next 2 damage that a source of your choice would
//! deal to you and/or permanents you control this turn is dealt to any target instead." The
//! same source deals it, and deals any damage beyond the amount as it would have. With
//! `choose_source` the controller chooses that source as the effect begins, among those
//! [`DamageMatch::source`] accepts. While damage can't be dealt to `to`, all of it is dealt as
//! it would have been. [`DamageMatch::to`] is you and permanents of yours, the permanent with
//! the ability ([`Objects::This`]): "The next 1 damage that would be dealt to this creature this
//! turn is dealt to target creature instead." It may be a target too, any player's permanent
//! ([`Objects::Target`]) or a player ([`Recipients::target`]), or the enchanted creature. Harm's Way, Zealous Inquisitor, Carom, Vassal's Duty, Ward of Piety.
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//!
//! # `RedirectNextEvent`
//!
//! Deals all the damage of the next event to `to` instead ([CR 614.9]), however much it is, of a
//! resolved [`crate::Effect::ReplaceDamage`] that lasts this turn: "The next time damage would be
//! dealt to this creature and/or you this turn, that damage is dealt to any target instead."
//! Damage that several sources deal at the same time is one event, and all of it is dealt to
//! `to`. With `choose_source` the controller chooses the source as the effect begins, among
//! those [`DamageMatch::source`] accepts. The same source deals the damage. While damage can't
//! be dealt to `to`, nothing happens and the effect waits. Glarecaster, Beacon of Destiny.
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//!
//! # `RedirectAllFrom`
//!
//! Deals all of the damage to `to` instead ([CR 614.9]), of a resolved
//! [`crate::Effect::ReplaceDamage`] that lasts this turn. The controller chooses the
//! source as the effect begins. The same source deals the damage. Once `to` has left or is
//! no creature, planeswalker, or battle, the effect does nothing. `to` is another target or the permanent with the ability
//! ([`Objects::This`]). Kor Dirge, Oracle's Attendants.
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//!
//! # `RedirectNextToController`
//!
//! "The next time an instant or sorcery spell would deal damage to you this turn, that spell
//! deals that damage to its controller instead" ([CR 614.9]), of a resolved
//! [`crate::Effect::ReplaceDamage`]: deals all the damage of one event to the controller of its
//! source. Nobody chooses the source: the first that [`DamageMatch::source`] accepts uses the
//! effect up ([`crate::effect::build::redirect_next_spell_to_its_controller`]). Aegis of Honor.
//! With `choose_source` the controller chooses it as the effect begins: "The next time a source of
//! your choice would deal damage this turn, that damage is dealt to its controller instead", of
//! damage to anything, all that the source deals at one time
//! ([`crate::effect::build::redirect_next_from_chosen_source_to_its_controller`]). Reflect Damage.
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//!
//! # `RedirectAllToController`
//!
//! "All of that damage is dealt to the source's controller instead" ([CR 614.9]), of a resolved
//! [`crate::Effect::ReplaceDamage`] about the damage one target deals to you this turn: Mirror
//! Strike. It is not used up, and the player is the source's controller as the damage would be
//! dealt. With no recipient named, all the damage that the target would deal this turn, a spell on
//! the stack among them, to any player or permanent: Reverberation. The source of the damage stays
//! what it was, and what it would deal to several of them adds up on its controller.
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//!
//! # `DealtToPlayer`
//!
//! "That damage is dealt to you instead" ([CR 614.9]), of a resolved
//! [`crate::Effect::ReplaceDamage`] about all damage that would be dealt to a target this turn:
//! Sivvi's Valor. The engine reads [`Players::You`].
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//!
//! # `AlsoDealtToController`
//!
//! "The next time that source would deal damage to you this turn, instead it deals that much damage
//! to you and this deals that much damage to its controller", of a resolved
//! [`crate::Effect::ReplaceDamage`] about damage to you
//! ([`crate::effect::build::next_damage_to_you_also_to_its_controller`]). The controller of the
//! effect chooses the source as it begins ([CR 609.7a]). It prevents nothing, so it applies to
//! damage that can't be prevented too. "That much" is the amount as this is applied, in the order
//! that the player chooses ([CR 616.1]): a prevention applied afterwards makes only the damage to
//! that player smaller. The spell or permanent that began the effect is the source of the second
//! damage, which is dealt at the same time without the stack. Eye for an Eye.
//!
//! [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
//!
//! # `RemoveCountersInstead`
//!
//! "For each 1 damage that would be dealt to you, remove a counter from this instead", of a
//! resolved [`crate::Effect::ReplaceDamage`] that an ability of a permanent starts
//! ([`crate::effect::build::remove_counters_instead_of_damage_to_you`]). It prevents nothing, so it
//! applies to damage that can't be prevented too. All of the damage is replaced also where the
//! permanent has fewer counters, or none, or has left the battlefield. Soul Echo.
//!
//! # `MayBeDealtToYou`
//!
//! "If damage would be dealt to any creature, you may have that damage dealt to you instead"
//! ([CR 614.9]), of a resolved [`crate::Effect::ReplaceDamage`] about permanents of a kind
//! ([`crate::effect::build::may_take_damage_to_creatures`]). The player who controlled the spell
//! or ability is asked once for each permanent that an event would deal damage to, about all of
//! that damage. Blood of the Martyr.
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//!
//! # `SetDamage`
//!
//! "If any source would deal 1 or more damage ..., it deals [n] damage ... instead", of a
//! resolved [`crate::Effect::ReplaceDamage`]. It makes the damage this much, whether it was
//! more or less. Damage of 0 is never dealt ([CR 120.8]), so it stays none
//! ([`crate::effect::build::set_all_damage`]). Equal Treatment.
//!
//! [CR 120.8]: https://yawgatog.com/resources/magic-rules/#R1208
//!
//! # `MultiplyNext`
//!
//! "The next time [a creature] would deal combat damage this turn, it deals double that damage
//! instead", of a resolved [`crate::Effect::ReplaceDamage`]: multiplies all the damage that
//! each permanent of `by` deals at one time, to however many recipients, and is then used up
//! ([`crate::effect::build::multiply_next_combat_damage`]). Impulsive Maneuvers.
//!
//! By [`Objects::Those`], it is the damage of the source that
//! [`crate::ChoiceEffect::ChooseSource`] chose, which may be a spell or an object that has left: "the
//! next time that source would deal damage this turn, it deals double that damage instead".
//! Desperate Gambit.
//!
//! # `DestroyInsteadOnce`
//!
//! Destroys the permanent that would be dealt the damage instead, the first time it would be
//! dealt some, of a resolved [`crate::Effect::ReplaceDamage`] about one target
//! ([`crate::effect::build::destroy_instead_of_next_damage`]).
//!
//! # `PreventRemoveAndDistribute`
//!
//! While this permanent has a `remove` counter, prevent all the damage, remove that many of
//! them, or all there are, then give each player as many `give` counters as were removed
//! ([`Replacement::prevents_damage_giving_each_player`]).
//!
//! # `PreventAndShuffleIntoLibrary`
//!
//! "Prevent that damage and that creature's owner shuffles it into their library"
//! ([`Replacement::prevents_damage_to_shuffle`]). The permanent is shuffled away once all the
//! damage dealt at the same time has been dealt (see CR 615.5), also where the damage can't be
//! prevented ([CR 615.12]): "any additional effects they have will take place."
//!
//! [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512

#[cfg(doc)]
use super::super::{DamageMatch, Replaced, Replacement};
#[cfg(doc)]
use super::Rewrite;
#[cfg(doc)]
use crate::Amount;
#[cfg(doc)]
use crate::effect::{Objects, Players, Recipients};
