//! The full rules of some variants of [`Memo`](super::Memo), one section for each. The module holds
//! no code: the variants' doc comments link here so that the enum stays short.
//!
//! Implements: none. Describes when each memo is written and when it ends.
//!
//! # `Paid`
//!
//! The permanent's spell was cast with these kinds of cost paid, a kicker cost among
//! them or an evoke cost
//! (see [CR 702.33d](https://yawgatog.com/resources/magic-rules/#R70233d): "If a spell's
//! controller declares the intention to pay any of that spell's kicker costs, that
//! spell has been 'kicked.'"). Never the empty set: a permanent whose spell paid none
//! remembers nothing.
//!
//! # `X`
//!
//! The value of X the permanent's spell was cast with, for its enters abilities
//! (see [CR 107.3m](https://yawgatog.com/resources/magic-rules/#R1073m)): "the value of X
//! for that ability is the same as the value of X for that spell". Never 0, which is
//! what a permanent with no such memo answers. An instant or sorcery spell remembers its X from
//! when it starts to resolve, for its stack entry is gone by the time it deals damage, only in a
//! game with a card that may have protection from a mana value
//! ([`crate::Capability::ClassProtection`]).
//!
//! # `ExiledWith`
//!
//! The card in exile was exiled by an ability of the object in this slot, whose linked
//! ability refers to the cards "exiled with" it
//! (see [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "If an object has
//! an activated or triggered ability printed on it that instructs a player to exile one
//! or more cards and an ability printed on it that refers either to 'the exiled cards'
//! or to cards 'exiled with [this object],' these abilities are linked."
//!
//! It names one object ([`Link`]): the card stays exiled with it after it has left its zone or
//! ceased to exist, and is never exiled with a new object in the same slot.
//!
//! # `ExiledUntil`
//!
//! The card in exile was exiled until this permanent leaves the battlefield, which
//! returns it
//! (see [CR 610.3](https://yawgatog.com/resources/magic-rules/#R6103)): "Some one-shot
//! effects cause an object to change zones 'until' a specified event occurs."
//!
//! It names one object ([`Link`]): a new permanent in the same slot (see CR 400.7) is never
//! the one the card waits for, even if the card was not returned as the old one left.
//!
//! # `Chosen`
//!
//! The value the permanent chose as it entered: a color, a creature type or a card name
//! (see [CR 614.12a](https://yawgatog.com/resources/magic-rules/#R61412a)): "If a replacement
//! effect that modifies how a permanent enters the battlefield requires a choice, that
//! choice is made before the permanent enters the battlefield." It is no copiable value (see
//! CR 707.2): a copy of the permanent makes its own choice as it enters, and a permanent that
//! becomes a copy keeps this one. Or the creature type chosen for the targets of the spell, as
//! it was cast (see CR 601.2c).
//!
//! # `ShelvedUnder`
//!
//! An ability that reads a chosen value refers only to the choice made for the ability it is
//! linked with (see CR 607.2d). The abilities a permanent has by becoming a copy of another card
//! are not those it chose for, so [`State::become_copy`](crate::State::become_copy) writes this
//! memo after its choices, which hides them. They return as a copy effect ends and leaves it with the abilities of that card.
//!
//! # `PutOntoBattlefieldWith`
//!
//! The permanent was put onto the battlefield by an ability of this object, whose other
//! abilities refer to it: an Aura's "enchant creature put onto the battlefield with this
//! Aura", and its "that creature" once the Aura has left. It names one object ([`Link`]), as
//! [`Memo::ExiledWith`] does: an ability of the Aura still on the stack after the Aura left
//! finds the permanent, and a new object in the Aura's slot (see CR 400.7) never does. A token
//! that an ability of the object created has one too, as "all tokens created with this
//! enchantment" asks ([`vellum_card::Filter::CreatedWithThis`]), in a game with
//! [`crate::Capability::LinksCreatedTokens`].
//!
//! # `PhasedOutUnder`
//!
//! The phased-out permanent phased out under this player's control, who is not the player
//! who put it onto the battlefield: it phases in during that player's untap step
//! (see [CR 702.26a]): "all phased-out permanents that had phased out under that player's
//! control “phase in.”" A permanent without it phased out under its base controller's
//! control, or indirectly ([`crate::phasing`]). An attachment that phased out directly also has
//! it, whoever the player is, once what it is attached to has phased out after it.
//!
//! [CR 702.26a]: https://yawgatog.com/resources/magic-rules/#R70226a
//!
//! # `PartOf`
//!
//! The card is one of the cards of the merged permanent in this slot, other than the
//! card in the permanent's own slot (see [CR 731.2]): "That permanent becomes a merged
//! permanent represented by the card or copy that represented that object in addition to
//! any other components that were representing it." It waits in [`Zone::Merged`], in no
//! battlefield list, and goes where the permanent goes as it leaves the battlefield
//! ([`State::pile`]). Which card is on top is the permanent's copiable values' to say
//! ([`crate::query::Copiable::merged_with`]).
//!
//! [CR 731.2]: https://yawgatog.com/resources/magic-rules/#R7312
//!
//! # `FaceDownUnder`
//!
//! The card the permanent really is ([`Memo::Really`]) was face down when a card merged
//! over it, and stays a face-down component of the merged permanent, which only these
//! players know (see [CR 731.2e]): "If a merged permanent contains face-up and face-down
//! components, the permanent's status is determined by its topmost component." The
//! merged permanent itself is face up, so its slot is known to all ([`State::knows`]); this
//! says who knows the card behind it ([`State::knows_card_really_is`]). It is revealed as the
//! permanent leaves the battlefield (see CR 708.9).
//!
//! [CR 731.2e]: https://yawgatog.com/resources/magic-rules/#R7312e
//!
//! # `LeftPileOf`
//!
//! The card was under the merged or melded permanent whose own object this is when that
//! permanent went to exile or a graveyard, and they went there together. It names that object
//! in the destination zone by its slot and incarnation ([`Link`]): once that card leaves the
//! zone (or ceases to exist, if it was a token), it and any later object in its slot are no
//! longer part of the group, even if the card returns to that zone. An effect that can find
//! one of the cards the permanent became finds every one of them still in that zone (see
//! [CR 713.8c]): "If an effect can find the new object that a melded permanent becomes as it
//! leaves the battlefield, it finds both cards." The same holds of a merged permanent (see
//! [CR 731.3c]). Kept while the card stays in exile or that graveyard.
//!
//! [CR 713.8c]: https://yawgatog.com/resources/magic-rules/#R7138c
//! [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
//!
//! # `Cast`
//!
//! This permanent was a spell that its controller cast, which became it as it resolved:
//! what "if you cast it" asks ([`vellum_card::Condition::Cast`]). A copy of a spell was
//! not cast (see [CR 707.10]): "a copy of a spell isn't cast". A copy of a card that a
//! player casts was (see [CR 707.12]), and it is a token like any copy, so its spell
//! keeps this too while it is on the stack. Kept only in a game with a card that asks
//! ([`crate::Capability::RemembersCast`]).
//!
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
//! [CR 707.12]: https://yawgatog.com/resources/magic-rules/#R70712
//!
//! # `Convoked`
//!
//! This creature was tapped to convoke the spell named by the link, or the permanent that
//! spell became as it resolved (see [CR 702.51a]). Written only in a game with a card
//! that reads [`vellum_card::Objects::Convoked`] ([`crate::Capability::ReadsConvokers`]),
//! re-pointed when the spell enters the battlefield, and removed when the spell leaves the
//! stack any other way or at cleanup. Also written in a game with both convoke and a mana
//! ability that takes objects its controller chooses, until the spell's mana is paid.
//!
//! [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
//!
//! # `Drawn`
//!
//! This card in a hand was drawn this turn: what "cards drawn this turn" reads
//! (`vellum_card`'s `Objects::DrawnThisTurn`). Written as a card is drawn, only in a game
//! with a card that reads it ([`crate::Capability::DrawnMemo`]), and ended at cleanup or
//! as the card leaves the hand, after which it is a new object (see CR 400.7) that was
//! never drawn. A card put into a hand any other way was not drawn (see [CR 121.1]): "A
//! player draws a card by putting the top card of their library into their hand."
//!
//! [CR 121.1]: https://yawgatog.com/resources/magic-rules/#R1211
//!
//! # `CostAttackedPlayer`
//!
//! The card in its owner's hand has an ability on the stack whose cost returned a creature
//! that was attacking this player, so the ability puts the card onto the battlefield
//! attacking the same one, as ninjutsu does (see CR 702.49c). Written as the cost is paid,
//! only in a game with [`crate::Capability::Ninjutsu`]; ends as the card leaves the hand.
//! A permanent spell cast for its sneak cost remembers it too, on the stack, so it enters
//! attacking the same one (see CR 702.190b), in a game with
//! [`crate::Capability::SneakWindow`]; it ends as the spell leaves the stack.
//!
//! # `CastFrom`
//!
//! The zone this spell was cast from, kept by the spell only where its face reads it:
//! rebound's "if this spell was cast from your hand". Aftermath needs none, since its half
//! is cast only from a graveyard. In a game with a card that asks it of a permanent
//! ([`vellum_card::Condition::CastFrom`]), every spell keeps it, and so does the permanent
//! the spell becomes ([`crate::Capability::RemembersCastZone`]).
//!
//! # `ReducedWith`
//!
//! This permanent was chosen to be sacrificed for the emerge cost, or tapped for the
//! harmonize cost, of the spell the link names, which is being cast (see [CR 702.119c]):
//! "You choose which permanent to sacrifice as you choose to pay a spell's emerge cost (see
//! rule 601.2b), and you sacrifice that permanent as you pay the total cost (see rule
//! 601.2h)." Harmonize's creature is chosen and tapped the same way (see [CR 702.180b]):
//! "You choose which creature to tap as you choose to pay a spell's harmonize cost (see
//! rule 601.2b), and then tap that creature as you pay the total cost." Written only in a game with a face that has emerge or harmonize, and gone
//! when the permanent is sacrificed or the spell leaves the stack.
//!
//! [CR 702.119c]: https://yawgatog.com/resources/magic-rules/#R702119c
//! [CR 702.180b]: https://yawgatog.com/resources/magic-rules/#R702180b
//!
//! # `TributePaid`
//!
//! Tribute was paid as this permanent entered: the chosen opponent had it enter with the
//! +1/+1 counters its tribute ability names (see [CR 702.104b]): "This condition is true
//! if the opponent chosen as a result of the tribute ability didn't have the creature
//! enter the battlefield with +1/+1 counters as specified by the creature's tribute
//! ability." No rule writes it yet.
//!
//! [CR 702.104b]: https://yawgatog.com/resources/magic-rules/#R702104b
//!
//! # `DiscardedOn`
//!
//! The card in a graveyard was discarded by this player this turn: what mayhem asks (see
//! CR 702.187b). `turn` is the low byte of the number of the turn it was discarded on, so
//! that the memo stays within the store's room for one; the start of each turn ends the
//! memos of earlier ones ([`State::forget_used_this_turn`]), so no two turns that share a
//! byte are ever confused. Written once the card has reached the graveyard, only in a game
//! with [`crate::Capability::Mayhem`], and ended as the card leaves the graveyard, after
//! which it is a new object that nobody discarded (see CR 400.7). It names the player
//! because a card in a shared graveyard has no owner.
//!
//! # `WasAttachedTo`
//!
//! This permanent was attached to the object the link names as that object left the
//! battlefield (see [CR 400.7] and see [CR 608.2h]), for
//! [`vellum_card::Objects::WasAttachedToThis`], and for an ability of this permanent that
//! names what it is attached to ([`State::departed_host`]). Written only in a game with a
//! card that reads it ([`crate::Capability::ReadsFormerAttachments`],
//! [`crate::Capability::ReadsDepartedHost`]), and removed at cleanup. An Aura put into a
//! graveyard because its host left keeps it there (see CR 400.7f), so an ability that
//! triggered on the host can find "Aura cards that were attached to it".
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//!
//! # `CrewedBy`
//!
//! The creature the link names was tapped this turn to pay the cost of this Vehicle's crew
//! ability (see [CR 702.122b]). Written only in a game with a card that reads
//! [`vellum_card::Filter::CrewedByThisThisTurn`] ([`crate::Capability::ReadsCrewedBy`]),
//! and removed at cleanup or when the Vehicle leaves the battlefield.
//!
//! [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b
//!
//! # `LorePutBy`
//!
//! This player put a lore counter on this Saga this turn, or, of a card in exile, on the Saga
//! it was exiled with: what [`vellum_card::Condition::PutCounterThisTurn`] reads. The card
//! remembers it too, because it may be played after the Saga has left. One memo for each
//! player. Written only in a game with a card that asks ([`crate::Capability::LorePutBy`]),
//! and ended as the next turn begins.
//!
//! # `CastRank`
//!
//! The kinds of spell this spell was the first and the second of that its caster cast
//! this turn, as bits of `Count::SpellKindsCast`. Written as it becomes cast (see
//! [CR 601.2i]), only in a game with a card that asks.
//!
//! [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
//!
//! # `Doors`
//!
//! The face of the Room this permanent is under a copy effect, which says which of its doors
//! are unlocked: the face it has again as the effect ends. The designations are the
//! permanent's own, whatever it copies (see [CR 709.5b]). Only a permanent whose own card is
//! a Room, and that is a copy, has one.
//!
//! [CR 709.5b]: https://yawgatog.com/resources/magic-rules/#R7095b
//!
//! # `HeldAsCast`
//!
//! Which of the conditions this spell's face asks "as you cast this spell"
//! ([`vellum_card::Condition::AsCast`]) held as it became cast, a bit each
//! ([`crate::GameTable::asked_as_cast`]). Never 0. A copy of the spell has none (see
//! CR 707.10). The permanent a spell becomes has the memo of its spell if an enters ability of
//! its own asks it.
//!
//! # `BuriedWith`
//!
//! This card and the card the link names were put into a graveyard together by one
//! manifest dread that could manifest neither (see [CR 701.62a]), so an ability that
//! triggered on it, which records the card the link names, finds this one too
//! ([`vellum_card::Objects::TriggeredOn`]). Written only in a game with a card that listens
//! for acts, and removed as the card leaves the graveyard or at cleanup.
//!
//! [CR 701.62a]: https://yawgatog.com/resources/magic-rules/#R70162a
//!
//! # `Mounted`
//!
//! This creature was tapped this turn to crew or saddle the permanent the link names (see
//! [CR 702.171c]), the reverse of [`Memo::CrewedBy`]. Written only in a game with a card that
//! reads it ([`crate::Capability::ReadsMountedBy`]), and removed at cleanup.
//!
//! [CR 702.171c]: https://yawgatog.com/resources/magic-rules/#R702171c
//!
//! # `PutIntoGraveyardThisTurn`
//!
//! The card was put into the graveyard it is in this turn, from this zone
//! ([`vellum_card::Filter::PutIntoGraveyardThisTurn`]). It ends as the card leaves the
//! graveyard, after which it is a new object (see CR 400.7), or as the next turn begins.
//! Written only in a game with a card that asks
//! ([`crate::Capability::ReadsGraveyardArrivals`]).
//!
//! # `AbilityTriggered`
//!
//! This ability of the permanent, one that triggers only once or twice each turn, triggered
//! once this turn, or one that counts its activations was activated: one memo for each time. The ability is named by the card it is printed on
//! and its number there ([`vellum_card::FaceAbility::number`]), which tells apart abilities
//! that two cards grant and does not change as other grants come and go. An ability that
//! another object grants is noted with that object instead ([`State::note_grant_triggered`]). An entry of the
//! store has no room for a count beside the two.
//!
//! # `TurnedFaceDown`
//!
//! An effect turned this permanent face down on the battlefield
//! ([`State::turn_face_down`]) or returned it to the battlefield face down. It was neither manifested nor cast face down as it is now, so
//! it can't be turned face up for its mana cost (see CR 701.40a), and how it came to be face
//! down says nothing of its card. It stays after the permanent is turned face up again,
//! when nothing reads it.
//!
//! # `SecretChoice`
//!
//! The creature type a player secretly chose for this permanent, by the game's number for it
//! ([`ChosenValue::CreatureType`]), and who chose it
//! ([`vellum_card::ChoiceEffect::ChooseSecretly`]). Only that player knows the type
//! ([`State::secret_choice`]), and only an ability of the permanent they activate reads it
//! (see [CR 607.2d]): "The second ability refers only to a choice made as a result of the
//! first ability." It is no copiable value, so a copy has none until it chooses.
//!
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
//!
//! # `SpellTakenFrom`
//!
//! A player who controlled this spell on the stack as another player gained control of it, one
//! memo for each time, in turn: the first is who cast it, or put the copy there. They say
//! whether its controller cast it ([`State::spell_taken_from`]) and whom it returns to if its
//! controller leaves the game (see [CR 800.4a]): "any effects which give that player control
//! of any objects or players end". Written by [`State::take_spell`], and they end as the
//! spell leaves the stack. The permanent that a spell cast by one player becomes under
//! another's control keeps the caster in one, in a game with
//! [`crate::Capability::RemembersCast`] ([`State::was_cast_by_anyone`]).
//!
//! [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
//!
//! # `CrewedByKinds`
//!
//! The kinds of creature that crewed this Vehicle this turn, one bit for each filter a card
//! asks about ([`crate::trackers::Tallies::crewer_filters`]) that accepted a creature as it
//! was tapped for the cost (see [CR 702.122c]). Written only in a game with a card that asks
//! ([`crate::Capability::ReadsCrewerKinds`]), and removed at cleanup.
//!
//! [CR 702.122c]: https://yawgatog.com/resources/magic-rules/#R702122c
//!
//! # `SoleTarget`
//!
//! Every target chosen for this instant or sorcery spell is the object the link names (see
//! [CR 115.9c]). Written as the spell starts to resolve, only in a game with a card that asks
//! ([`crate::Capability::ReadsSoleTargets`]), and ended as it leaves the stack.
//!
//! [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
//!
//! # `PhyrexianLife`
//!
//! How many of the Phyrexian symbols of this spell's cost its player paid 2 life each for as
//! they cast it (see [CR 107.4f]), which compleated reads as the permanent enters
//! ([`vellum_card::Rewrite::Compleated`]). Never 0, and only with
//! [`crate::Capability::Compleated`]. A copy of the spell was not cast (see [CR 707.10]).
//!
//! [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
//!
//! # `ConvokedBy`
//!
//! How many creatures convoked the spell, or the spell that became the permanent
//! (see [CR 702.51a]), for a count of [`vellum_card::Objects::Convoked`]. Never 0. Each
//! creature has its own [`Memo::Convoked`], which ends as it leaves the battlefield, so this
//! also counts those that have left. Written only in a game with
//! [`crate::Capability::ReadsConvokers`]; a copy of the spell has the original's.
//!
//! # `ExiledFor`
//!
//! The effect that exiled this card created this token for it, one memo for each token. The
//! ability that effect gave the token names the card "the exiled card", and an ability the
//! token copied, which would name what the token itself exiled, does not
//! (see [CR 607.5]). It names one object, as [`Memo::ExiledWith`] does.
//!
//! [CR 607.5]: https://yawgatog.com/resources/magic-rules/#R6075
//!
//! # `EncodedOn`
//!
//! The card in exile is encoded on the permanent the link names (see [CR 702.99b]). It stays so
//! "even if it changes controller or stops being a creature, as long as it remains on the
//! battlefield" (see [CR 702.99c]), and is encoded on nothing once that permanent has left.
//! Written only in a game with [`crate::Capability::HasCipher`].
//!
//! [CR 702.99b]: https://yawgatog.com/resources/magic-rules/#R70299b
//! [CR 702.99c]: https://yawgatog.com/resources/magic-rules/#R70299c
//!
//! # `CreatedBy`
//!
//! The token was created by an ability of the object the link names, or is a copy of a token
//! that was, and an ability of the token refers to that object by name
//! ([`vellum_card::Objects::Creator`], [`State::created_by`]). It names one object ([`Link`]),
//! so a new object in the same slot (see CR 400.7) is never taken for the creator. Written
//! only for a permanent whose face has such an ability.
//!
//! # `Crewed`
//!
//! This creature was tapped this turn to pay the crew cost of the Vehicle the link names (see
//! [CR 702.122b]), and not a saddle cost, which [`Memo::Mounted`] counts too. Written only in a
//! game with a card that reads it ([`crate::Capability::ReadsCrewOfThis`]), and removed at cleanup.

// The names that the sections link to.
#[cfg(doc)]
use super::{Link, Memo, State, Zone};
#[cfg(doc)]
use crate::chosen::ChosenValue;
