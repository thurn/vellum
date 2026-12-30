//! The full rules of the variants of [`Filter`](super::Filter) about combat, targets and what
//! happened to an object this turn, one section for each variant. The module holds no code: the
//! variants' doc comments link here so that the enum stays short.
//!
//! # `AttackingPlayer`
//!
//! Is attacking one of these players, never a planeswalker or a battle (see [CR 508.1b]):
//! Oviya, Automech Artisan's "creature that's attacking one of your opponents", with
//! [`crate::Players::EachOpponent`]. A creature whose planeswalker or battle left combat
//! attacks no player ([CR 506.4c]): "It continues to be an attacking creature, although it is
//! not attacking any player, planeswalker, or battle." The players are "you", "an opponent",
//! any player, [`crate::Players::Enchanted`] of the permanents a static ability of an Aura
//! affects (Curse of Hospitality), or, of what an instruction or a condition names, "that
//! player" (Within Range) and [`crate::Players::MostLife`] (Scourge of the Throne).
//!
//! # `AttackingPlayerOrPlaneswalkers`
//!
//! Is attacking one of these players or a planeswalker that one of them controls (see
//! [CR 508.1b]), never a battle that one of them protects: Roar of Resistance's "creatures
//! attacking your opponents and/or planeswalkers they control", with
//! [`crate::Players::EachOpponent`]. [`Filter::AttackingYouOrYourPlaneswalkers`](super::Filter)
//! is the same of "you". The planeswalker counts for the player who controls it now. The players
//! are "an opponent" or any player, never "you", which has that variant. No static ability may ask it, because the layers don't
//! watch who controls the planeswalker.
//!
//! # `PutIntoGraveyardThisTurn`
//!
//! Is a card that was put into the graveyard it is in this turn, from the zone `from` or from
//! anywhere: Faith's Reward's "permanent cards in your graveyard that were put there from the
//! battlefield this turn" and Garna, the Bloodflame's "that were put there from anywhere this
//! turn". What the card was in the zone it left does not matter, so a land that an effect made
//! a creature is no creature card. It is judged by its latest arrival ([CR 400.7]): "An object
//! that moves from one zone to another becomes a new object with no memory of, or relation to,
//! its previous existence." An object anywhere else never passes.
//!
//! # `BandedWithThis`
//!
//! "This creature and creatures banded with this creature": Camel. A creature is in the band as
//! long as it stays in combat ([CR 702.22e], [CR 702.22f]), with banding or without, so it is read
//! as the damage would be dealt. Only the recipients of a static prevention of all damage ask it
//! ([`crate::Replacement::prevents_damage_matching`]), whose reader knows which permanent is
//! "this". The definition check refuses it anywhere else.
//!
//! # `CrewedOrSaddledThisThisTurn`
//!
//! "That crewed it this turn" or "that saddled it this turn": a creature tapped this turn to
//! pay the crew or saddle cost of the ability's own source ([CR 702.122b], [CR 702.171c]): "A
//! creature “saddles” a permanent as it's tapped to pay the cost to activate a permanent's
//! saddle ability." Whether the ability resolved doesn't matter, nor who controls the
//! creature now, but one that left the battlefield and returned is a new object and doesn't
//! pass. The source may have left. Only a target and the objects a resolving ability names
//! may ask it: their readers pass the source ([`Filter::reads_mounted_by`]). Giant Beaver.
//!
//! # `DealtDamageByMatchingThisTurn`
//!
//! "Dealt damage this turn by [a permanent]": a permanent to which a source the filter
//! accepts dealt damage this turn, combat damage or any other ([CR 120.1]): "An object that
//! deals damage is the source of that damage." The source is read as it deals the damage, and
//! "you" in its filter is the player this filter is read for, so "a Spider you controlled"
//! is a Spider that player controlled then, even if it has left since. The source is a
//! permanent, or a spell where the filter names spells ([`Filter::names_spells`]). Damage that
//! was prevented was not dealt (see CR 615.6). Shelob, Child of Ungoliant. Of the one object a
//! delayed ability carries it is [`Filter::DEALT_DAMAGE_BY_CARRIED`].
//!
//! # `BlockedOrBlockedByMatchingThisTurn`
//!
//! "That blocked or was blocked by [a creature] this turn": a creature declared as a blocker
//! this turn for one the filter accepts, or an attacker for which such a creature was
//! declared ([CR 509.1h]): "An attacking creature with one or more creatures declared as
//! blockers for it becomes a blocked creature". The other creature is read as the blocks are
//! declared, and may have left or changed since. It stays true after combat until the turn
//! ends, as long as the creature is the same object. You Cannot Pass!
//!
//! # `Blocking`
//!
//! A blocking creature ([CR 509.1g]): "Each chosen creature still controlled by the
//! defending player becomes a blocking creature. ... It remains a blocking creature until
//! it's removed from combat or the combat phase ends, whichever comes first."
//! Righteousness's "target blocking creature" and Eiganjo, Seat of the Empire's "attacking or
//! blocking creature" (with [`Filter::Attacking`] in an [`Filter::AnyOf`]). A creature
//! blocking one creature in particular is [`Filter::InCombatWith`].
//!
//! # `Targets`
//!
//! A spell or ability on the stack that targets what `what` names ([CR 115.9b]): Akroan
//! Skyguard's and Gnarlback Rhino's "a spell that targets this creature", Leyline of
//! Resonance's "targets only a single creature you control" (`only`, [CR 115.9c]), Icefall
//! Regent's "Spells your opponents cast that target this creature". Read only by the
//! subject of a trigger on casting a spell or activating an ability, by a target spec's
//! filter for a spell and by a rule that changes what spells cost, where the caller passes the
//! source's slot as X
//! ([`Filter::reads_spell_targets`]).
//!
//! A spell with several targets, one of them what `what` names, passes. It is one spell,
//! so it passes once however many of its targets that is.
//!
//! `what` is [`crate::Objects::This`] or [`crate::Objects::All`] on the battlefield, the stack
//! or a graveyard among [`Recipients::Permanents`], or [`crate::Players::You`],
//! [`crate::Players::EachOpponent`], [`crate::Players::EachPlayer`] for "a player" or the
//! player the source enchants, [`crate::Players::Enchanted`], among [`Recipients::Players`], or
//! [`Recipients::Both`] of permanents and players, with [`crate::Players::EachPlayer`] for "a
//! creature or player" and never the enchanted player.
//!
//! # `AttackingSameAs`
//!
//! Is attacking the same player, planeswalker or battle as that object, as each is now
//! ([CR 508.1b]): not merely the same defending player. An object that left combat or the
//! battlefield matches nothing. Kitesail Skirmisher's "another target creature attacking the
//! same player or planeswalker".
//!
//! [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
//!
//! # `InCombatWith`
//!
//! Is on this side of a block with one of these objects, as blockers were declared
//! ([CR 509.1a]): "The defending player chooses which creatures they control, if any, will
//! block. ... For each of the chosen creatures, the defending player chooses one creature for
//! it to block". Battle-Scarred Goblin's "each creature blocking it", Whip Vine's "target
//! creature with flying blocked by this creature" and Cromat's "target creature blocking or
//! blocked by Cromat" ([`CombatSide`]).
//!
//! The relation ends as either creature is removed from combat ([CR 506.4]): "A creature
//! that's removed from combat stops being an attacking, blocking, blocked, and/or unblocked
//! creature." When one of them leaves the battlefield instead, an ability that asks about it
//! reads what it was as it left ([CR 608.2h]): "if it's no longer in that zone ... the effect
//! uses the object's last known information." So Abu Ja'far, whose ability triggers as it
//! dies, destroys what was blocking it or blocked by it then, and spares a creature that had
//! already been removed from combat.
//!
//! A target, the subject of a "dies" trigger, the source of damage and a static ability read
//! it of [`crate::Objects::This`] alone. The instructions of a resolving spell or ability read
//! it of any object they name, as they read [`Filter::OneOf`] ([`Filter::compares_names`]).
//!
//! # `ProtectedBy`
//!
//! Is a permanent whose protector is one of these players ([CR 310.9e]): "If a rule or effect
//! refers to the player who protects a battle, it means the player who is that battle's
//! protector." Joyful Stormsculptor's "each battle they protect" is this with
//! [`Filter::Types`] of [`Types::BATTLE`] and [`Players::EachOpponent`], and Rampaging
//! Raptor's "battle that player protects" with [`Players::ThatPlayer`], which only a target
//! of a triggered ability may say ([`Filter::reads_carried_player`]). A permanent that stops
//! being a battle keeps its protector (see CR 310.9g), so a filter beside this says "battle".
//!
//! # `ActivatedThisTurn`
//!
//! "That was activated this turn", as Cut Short says of a planeswalker: one of its activated
//! abilities was activated this turn, a loyalty ability or any other, by any player
//! ([CR 602.2]): "To activate an ability is to put it onto the stack and pay its costs, so
//! that it will eventually resolve and have its effect." Whether the ability resolved, and
//! whether the permanent still has it, doesn't matter. A mana ability counts only if it was a
//! planeswalker's, since noting each land tapped for mana would fill the store.
//!
//! [CR 115.9b]: https://yawgatog.com/resources/magic-rules/#R1159b
//! [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
//! [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
//! [CR 310.9e]: https://yawgatog.com/resources/magic-rules/#R3109e
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
//! [CR 506.4c]: https://yawgatog.com/resources/magic-rules/#R5064c
//! [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
//! [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
//! [CR 509.1g]: https://yawgatog.com/resources/magic-rules/#R5091g
//! [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
//! [CR 602.2]: https://yawgatog.com/resources/magic-rules/#R6022
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 702.22e]: https://yawgatog.com/resources/magic-rules/#R70222e
//! [CR 702.22f]: https://yawgatog.com/resources/magic-rules/#R70222f
//! [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b
//! [CR 702.171c]: https://yawgatog.com/resources/magic-rules/#R702171c

// The names that the sections link to.
#[cfg(doc)]
use super::{CombatSide, Filter};
#[cfg(doc)]
use crate::characteristics::Types;
#[cfg(doc)]
use crate::effect::{Players, Recipients};
