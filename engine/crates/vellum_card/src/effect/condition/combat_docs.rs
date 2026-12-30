//! The full rules of the variants of [`Condition`](super::Condition) about attacks, blocks and
//! damage, one section for each variant. The module holds no code: the variants' doc comments link
//! here so that the enum stays short.
//!
//! # `BeenAttackedThisStep`
//!
//! "If you've been attacked this step" on Defiant Stand and Heavy Fog. In the declare attackers
//! step, a creature attacks the player, a planeswalker they control or a battle they protect (see
//! [CR 506.2](https://yawgatog.com/resources/magic-rules/#R5062)).
//!
//! # `AttackedPlayerThisTurn`
//!
//! "If they didn't attack you that turn" with [`crate::Condition::Not`]: one of `attacker` attacked
//! one of `defender` this turn ([CR 508.6]): "A player has “attacked [a player]” if the first
//! player declared one or more creatures as attackers attacking the second player". An attack
//! on a planeswalker or a battle attacks no player. Kept only in a game with a card that reads
//! it. Faramir, Prince of Ithilien.
//!
//! # `AttackedPlayerThisTurnWith`
//!
//! "If they were attacked this turn by an Assassin you controlled": as
//! [`crate::Condition::AttackedPlayerThisTurn`], with a creature that `filter` accepted as it was
//! declared ([CR 508.6]), whatever became of it or of either player since. Ramses.
//!
//! # `AttackedYouLastTurn`
//!
//! "If a player attacked you during their last turn": one of these players attacked the
//! ability's controller in the most recent turn of that player's own to have ended ([CR 508.6]).
//! Turns of other players in between change nothing, an extra turn of that player is their last
//! one, and an attack on a planeswalker or a battle attacks no player. Kept only in a game with a
//! card that reads it. Avenge.
//!
//! # `AttackedYouThisCombat`
//!
//! "If none of those creatures attacked you" with [`crate::Condition::Not`]: one of these players
//! declared an attacker attacking the ability's controller this combat ([CR 508.6]), whatever
//! became of the creature since. An attack on a planeswalker or a battle attacks no player, and
//! an earlier combat of the turn is not read. Kept only in a game with a card that reads it.
//! Firemane Commando.
//!
//! # `AttackingBattle`
//!
//! "If it's attacking a battle": there is such an object, and every one is an attacking
//! creature whose attack is on a battle now. One put onto the battlefield attacking a battle
//! counts, and one stops counting as the battle leaves combat (see [CR 506.4c]): "It
//! continues to be an attacking creature, although it is not attacking any player,
//! planeswalker, or battle." Rampaging Geoderm.
//!
//! # `AttackingAlone`
//!
//! "As long as it's attacking alone": there is such an object, and it is the only attacking
//! creature now ([CR 506.5]): "A creature is attacking alone if it's attacking but no other
//! creatures are." It may have been declared with others that have since left combat.
//! [`crate::Trigger::attacks_alone`] asks how many were declared instead.
//!
//! # `AttackingThatPlayerAlone`
//!
//! "If no other creatures are attacking that player": no creature but these attacks the player that
//! the creature of an attack trigger attacked as it was declared ([`Players::DefendingPlayer`]). A
//! creature that attacks a planeswalker or a battle attacks no player ([CR 508.1b]), so it doesn't
//! count, and neither does one that attacks another player. The player stays the same once the
//! creature has left combat ([CR 508.5]). As an intervening "if" it is asked as the ability triggers
//! and again as it resolves ([CR 603.4]). Jin Sakai, Ghost of Tsushima.
//!
//! [`Players::DefendingPlayer`]: crate::Players::DefendingPlayer
//! [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
//!
//! # `FoughtAlone`
//!
//! "If it was attacking or blocking alone" ([CR 506.5]), of a creature that died: it was the
//! only attacking or the only blocking creature just before ([CR 603.10a]). It is the whole
//! `only_if` of a dies trigger. Thijarian Witness.
//!
//! # `AttackedBattleThisTurn`
//!
//! "As long as it attacked a battle this turn": there is such an object, and every one was
//! declared as an attacker attacking a battle this turn, whatever became of the battle or
//! of the attack since ([CR 508.1b]): "the active player announces which player,
//! planeswalker, or battle each of the chosen creatures is attacking." A creature put onto
//! the battlefield attacking never "attacked" ([CR 508.4]). Kept only in a game with a card
//! that asks (`vellum_kernel`'s `Memo::AttackedBattle`). War Historian.
//!
//! # `AttackedWith`
//!
//! "If you attacked with a Spacecraft this turn" (Thaumaton Torpedo): at least one of the
//! named players declared as an attacker this turn a creature that the filter accepted as
//! it was declared, whatever happened to it afterwards. A creature put onto the battlefield
//! attacking never "attacked" for effects ([CR 508.4]). The filter is read for the player
//! who attacked and as the card prints it, without the asking object's text changes.
//!
//! # `AttackedWithAtLeast`
//!
//! "As long as you attacked with three or more Merfolk this turn" (Deepway Navigator):
//! at least one of the named players attacked this turn with this many different creatures
//! that the filter accepted as they became attacking creatures ([CR 508.1k]). One that attacks
//! in two combats is one creature, and one that has left the battlefield since still counts,
//! but the new object it returns as is another one ([CR 400.7]). The filter is read as
//! [`crate::Condition::AttackedWith`] reads its own.
//!
//! # `AttackedWithThisCombat`
//!
//! "If a Pirate and a Vehicle attacked this combat" (Fearless Swashbuckler), which is two of these
//! in [`crate::Condition::All`]: [`crate::Condition::AttackedWith`], asked of the current combat
//! phase alone. One creature that both filters accept satisfies both, and one that has left combat
//! or the battlefield since it was declared still attacked.
//!
//! # `AttackedWithTotalPower`
//!
//! "If you attacked with creatures with total power 6 or greater this combat" (pack tactics):
//! at least one of the named players declared attackers this combat phase whose powers added
//! up to this much as they became attacking creatures ([CR 508.1k]). What becomes of the
//! attackers or of their power afterwards changes nothing, and a creature put onto the
//! battlefield attacking never "attacked" ([CR 508.4]).
//!
//! # `AttackedWithThis`
//!
//! "You attacked with this creature this turn" (Goblin Researcher): one of these players declared
//! this object as an attacker. As the condition of a permission ([`crate::CastTerms::only_if`]),
//! it is of a card exiled with the creature by
//! [`exile_linked`](crate::effect::build::exile_linked), which remembers the attack after the
//! creature has left. A new object it becomes hasn't attacked (see CR 400.7).
//!
//! # `DealtCombatDamageBy`
//!
//! "An opponent was dealt combat damage by a legendary creature this turn" (Blitzball): at
//! least one of the named players was dealt combat damage this turn by a source that the
//! filter accepted as it dealt the damage, whatever became of it since and whoever controls
//! it ([CR 608.2i]). The filter is read for the source's controller and as the card prints
//! it, without the asking object's text changes.
//!
//! # `DealtCombatDamageByThis`
//!
//! "An opponent was dealt combat damage by this creature this turn": the ability's source dealt at
//! least one of the named players combat damage this turn. A source that has left the battlefield
//! is read as it last existed there ([CR 608.2h]): "the effect uses the object's last known
//! information." One that returned is a new object, which dealt none (see CR 400.7). Beside
//! [`crate::Condition::DealtCombatDamageBy`] in a [`crate::Condition::Any`] and counted with
//! [`crate::Amount::PlayersWho`], it is "the number of your opponents who were dealt combat damage
//! by this creature or a Dragon this turn" (Estinien Varlineau).
//!
//! # `DealtCombatDamageWith`
//!
//! "If you dealt combat damage to a player this turn with an Assassin or commander"
//! (freerunning, [`crate::CostKeyword::Freerunning`], [CR 702.173a]): at least one of the
//! named players dealt combat damage to a player this turn with a source that they
//! controlled and that the filter accepted as it dealt the damage, whatever became of it
//! since ([CR 608.2i]). The player dealt the damage may be anyone. The filter is read as
//! [`crate::Condition::DealtCombatDamageBy`] reads it.
//!
//! # `DealtCombatDamageWithTypeOfThis`
//!
//! "If you dealt combat damage to a player this turn with a [creature type]" of the card
//! itself (prowl, [`crate::CostKeyword::Prowl`], [CR 702.76a]): the damage was dealt by a
//! source that you controlled and that had, as it dealt it, a creature type that this card has
//! now. A game notes the types that the cards with prowl print.
//!
//! # `OneSourceDealtAtLeast`
//!
//! "If a source you controlled dealt 5 or more damage this turn" (Dragon Cultist): the damage of each
//! source is added up over the turn, to players and permanents alike, in combat or not, and one
//! source must have dealt that much by itself. Two sources that dealt 3 each don't count. What
//! matters is who controlled the source as it dealt the damage, so the damage it dealt under
//! another player's control is that player's, and it counts still once the source has left or
//! changed controllers ([CR 608.2i]). Kept only in a game with a card that asks.
//!
//! # `DealtExcessDamage`
//!
//! "If a creature or planeswalker an opponent controlled was dealt excess damage this turn"
//! (Rith, Liberated Primeval): one that any of these players controlled as it was dealt the
//! damage, by one source or by several at once, in combat or not ([CR 120.10]): "If those
//! sources together dealt an amount of damage to a creature greater than lethal damage, excess
//! damage equal to the difference was dealt to that creature." Whatever became of it since
//! changes nothing.
//!
//! [CR 120.10]: https://yawgatog.com/resources/magic-rules/#R12010
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 506.4c]: https://yawgatog.com/resources/magic-rules/#R5064c
//! [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
//! [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
//! [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k
//! [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
//! [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
//! [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i
//! [CR 702.76a]: https://yawgatog.com/resources/magic-rules/#R70276a
//! [CR 702.173a]: https://yawgatog.com/resources/magic-rules/#R702173a
