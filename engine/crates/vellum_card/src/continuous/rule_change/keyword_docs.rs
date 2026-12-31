//! The full rules of the variants of [`Governed`] that give a keyword to spells or
//! cards, one section for each variant. The module holds no code: the variants' doc comments link
//! here so that the enum stays short. Each is made with [`When::AsUsual`].
//!
//! # `GrantEmerge`
//!
//! The spells a filter accepts have emerge, with an emerge cost equal to their mana cost, as
//! "Each creature spell you cast has emerge. The emerge cost is equal to its mana cost." says
//! ([CR 702.119a]): "You may cast this spell by paying [cost] and sacrificing a creature
//! rather than paying its mana cost". The filter reads the face being cast. A face with no
//! mana cost, a face-down spell included, gets none, and an emerge the face prints stays
//! beside it. The players are those who cast the spells. Herigast, Erupting Nullkite.
//!
//! # `GrantMadness`
//!
//! "Each Vampire card you own has madness."
//!
//! Each card that you own and a filter accepts has madness while it isn't on the battlefield,
//! with a madness cost equal to its mana cost (see CR 702.35a), beside any madness it prints.
//! Which madness exiled a card is settled as it is discarded, so its owner may still cast it
//! after this has ended. For "you". Falkenrath Gorger.
//!
//! # `GrantRebound`
//!
//! "Instant and sorcery spells you control have rebound."
//!
//! Each spell that you control and a filter accepts has rebound (see CR 702.88a), beside any it
//! prints. For "you", and asked as the spell finishes resolving. Cast Through Time.
//!
//! # `GrantSplitSecond`
//!
//! "Instant spells you control have split second."
//!
//! Each spell that you control and a filter accepts has split second (see CR 702.61a), beside any
//! it prints. For "you", and asked of each spell on the stack whenever a player could cast a spell
//! or activate an ability, so a spell loses it when this ends. Samut, Tyrant of Naktamun.
//!
//! # `GrantConspire`
//!
//! "Each red instant spell you cast has conspire."
//!
//! Each spell that you cast and a filter accepts has conspire (see CR 702.78a), beside any it
//! prints: one instance for each such rule in force, paid for separately (see CR 702.78b). For
//! "you", asked as the cast is offered and again as the spell becomes cast. Wort, the Raidmother.
//!
//! # `GrantConspireFrom`
//!
//! "Each noncreature spell you cast from exile has conspire." Grant conspire only when a matching
//! spell was cast from a listed zone.
//!
//! What `GrantConspire` gives, to a spell that you cast from one of the zones `from` (see CR 601.2a).
//! The zone is that of the card as the cast is offered, and the one the spell remembers as it becomes
//! cast. Which effect let you cast it from there makes no difference. Rassilon, the War President.
//!
//! # `GrantCasualty`
//!
//! "Each instant spell you cast has casualty 1."
//!
//! Each spell that you cast and a filter accepts has casualty N ([CR 702.153a]), beside any it
//! prints: one instance for each such rule in force, each paid for by sacrificing a creature of its
//! own and copying the spell for its own payment ([CR 702.153b]). N is 1 to 4. For "you", asked as
//! the cast is offered and again as the spell becomes cast, so a permanent sacrificed for the
//! casualty it gave makes no copy. Silverquill, the Disputant.
//!
//! [CR 702.153a]: https://yawgatog.com/resources/magic-rules/#R702153a
//! [CR 702.153b]: https://yawgatog.com/resources/magic-rules/#R702153b
//!
//! # `GrantFirstCastKeyword`
//!
//! "The first historic spell you cast each turn has convoke."
//!
//! The first spell a filter accepts that you cast each turn has a keyword
//! ([`FirstKeyword`](super::FirstKeyword)): one that pays with objects, as
//! [`Governed::GrantPayment`] gives, casualty, as [`Governed::GrantCasualty`] gives, or assist. A spell
//! cast earlier in the turn counts, also when it was countered or was cast before the permanent
//! that says this arrived. A copy that was not cast doesn't. Only a payment keyword or assist may be
//! given by the zone the spell is cast from. For "you". Peri Brown, Ashad, the Lone Cyberman, Yume,
//! Chronicler of Valor.
//!
//! # `GrantReplicateCost`
//!
//! "Artifact spells you cast have replicate {2}{U}."
//!
//! Each spell that you cast and a filter accepts has replicate with this cost ([CR 702.56a]):
//! "“Replicate [cost]” means “As an additional cost to cast this spell, you may pay [cost] any
//! number of times” and “When you cast this spell, if a replicate cost was paid for it, copy it for
//! each time its replicate cost was paid.”" As [`Governed::GrantReplicate`], but the cost is the
//! one written, so a spell with no mana cost has it too. One instance for each such rule in force,
//! each paid for separately (see CR 702.56b). The cost is some mana with no {X} and no Phyrexian
//! symbol. For "you". Hugh, First of Many.
//!
//! [CR 702.56a]: https://yawgatog.com/resources/magic-rules/#R70256a
//!
//! # `EchoCostZero`
//!
//! "You may pay {0} rather than pay the echo cost for permanents you control." ().
//!
//! The players this is for may pay {0} rather than the echo cost of a permanent they control
//! ([CR 118.9]): "An alternative cost is a cost listed in a spell’s text, or applied to it from
//! another effect, that its controller may pay rather than paying the spell’s mana cost." An echo
//! cost is no spell's cost, but the choice is the same. They choose as the echo ability resolves,
//! and may still pay the echo cost itself. The echo cost is then paid, for an ability that asks
//! ([`Act::PaysEcho`]). Thick-Skinned Goblin.
//!
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
//!
//! # `MayVoteAgain`
//!
//! "While voting, you may vote an additional time." ().
//!
//! While voting, the players this is for may vote one more time for each permanent that says so.
//! They cast every vote before the next player votes ([CR 701.38d]): "If an effect gives a player
//! multiple votes, those votes all happen at the same time the player would otherwise have voted."
//! Each vote may be for a different choice, and any but the first may be declined. It applies to
//! public and secret votes, for words and for objects ([CR 701.38c]): "If the text of a spell or
//! ability refers to “voting,” it refers only to an actual vote, not to any spell or ability that
//! involves the players making choices or decisions without using the word “vote.”" Only a static
//! ability says it. The Valeyard.
//!
//! [CR 701.38c]: https://yawgatog.com/resources/magic-rules/#R70138c
//! [CR 701.38d]: https://yawgatog.com/resources/magic-rules/#R70138d
//!
//! # `VotesAgain`
//!
//! `MayVoteAgain`, except that the extra vote is not optional: while voting, the players this is
//! for vote one more time for each permanent that says so, and can't decline it
//! ([CR 701.38d]). The votes add up, with each other and with the optional ones, and a player casts
//! them directly after their first vote, before any they may decline. Brago's Representative.
//!
//! [CR 701.38d]: https://yawgatog.com/resources/magic-rules/#R70138d
//!
//! # `ChooseVotes`
//!
//! "You choose how each player votes this turn." ().
//!
//! The player this is for chooses the result of every vote that any player casts, secret or not. The
//! player whose vote it is still votes ([CR 701.38a]): "To vote, each player, starting with a
//! specified player and proceeding in turn order, chooses one of those choices." So what counts the
//! votes of a player, or triggers as one votes, sees them as the voter. A player with an additional
//! vote ([`Governed::MayVoteAgain`]) decides for themselves whether to take it. Of several such
//! effects the one that began last is obeyed, and one whose player has left the game is not. Only a
//! resolved effect says it. Illusion of Choice.
//!
//! [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
//!
//! # `GrantEvoke`
//!
//! "Elemental spells you cast gain evoke {4}."
//!
//! Matching permanent spells gain evoke while cast from the specified zone, as "Elemental permanent
//! spells you cast from your hand gain evoke {4} as you cast them." says ([CR 702.74a]): "'Evoke
//! [cost]' means 'You may cast this card by paying [cost] rather than paying its mana cost' and
//! 'When this permanent enters, if its evoke cost was paid, its controller sacrifices it.'" It is
//! offered beside the mana cost and any evoke the face prints. A spell cast for it keeps the
//! triggered ability as the permanent it becomes, whether or not the permanent that says this is
//! still there ([CR 611.3d]): "If the effect also grants that object an ability that functions only
//! on the battlefield, that ability lasts as long as stated by the effect granting that permission or
//! ability. If no duration is stated, it lasts until the end of the game." The face that says this
//! lists that ability, [`Ability::evoke`](crate::Ability::evoke), in its
//! [`Face::grants`](crate::Face::grants). For "you", from your own hand or library or from exile. The
//! cost has no {X}. Ashling, the Limitless.
//!
//! [CR 611.3d]: https://yawgatog.com/resources/magic-rules/#R6113d
//! [CR 702.74a]: https://yawgatog.com/resources/magic-rules/#R70274a
//!
//! # `GrantBlitzAtManaCost`
//!
//! Matching creature spells have blitz for their mana cost.
//!
//! Each creature spell that you cast and a filter accepts has blitz, for a cost equal to its mana
//! cost ([CR 702.152a]): "“Blitz [cost]” means “You may cast this card by paying [cost] rather than
//! its mana cost,” “If this spell’s blitz cost was paid, sacrifice the permanent this spell becomes
//! at the beginning of the next end step,” and “As long as this permanent’s blitz cost was paid, it
//! has haste and ‘When this permanent is put into a graveyard from the battlefield, draw a
//! card.’”" It is offered beside the mana cost and any blitz the face prints, from any zone the
//! spell may be cast from. A face with no mana cost has none that can be paid (see CR 118.6). The
//! filter reads the spell on the stack, so for a filter with a least mana value the caster must
//! announce an X that reaches it. A spell cast for it keeps the blitz, whether or not the permanent
//! that says this is still there ([CR 611.3d]). A copy of the spell or of the permanent does not
//! have it. The face that says this lists the triggered ability,
//! [`Ability::GIVEN_BLITZ_DRAW`](crate::Ability::GIVEN_BLITZ_DRAW), in its
//! [`Face::grants`](crate::Face::grants). For "you". Henzie "Toolbox" Torre.
//!
//! [CR 702.152a]: https://yawgatog.com/resources/magic-rules/#R702152a
//!
//! # `GrantWarp`
//!
//! "Artifact cards in your hand have warp {2}{R}."
//!
//! The cards these players hold that a filter accepts have warp with this cost, as "Artifact cards
//! and red creature cards in your hand have warp {2}{R}." says ([CR 702.185a]): "You may cast this
//! card from your hand by paying [cost] rather than its mana cost". It is offered beside the card's
//! mana cost and any warp it prints, and a spell cast for it has the same delayed ability as a
//! printed warp gives, whether or not the permanent that says this is still there. A game's cards
//! may name one such cost ([`crate::KeyedGrants::MOST`]). Tannuk, Steadfast Second.
//!
//! [CR 702.185a]: https://yawgatog.com/resources/magic-rules/#R702185a
//!
//! # `UmbraArmor`
//!
//! Umbra armor, of the Aura with the ability.
//!
//! Umbra armor ([CR 702.89a]): "“Umbra armor” means “If enchanted permanent would be destroyed,
//! instead remove all damage marked on it and destroy this Aura.”" It is asked of each Aura
//! attached to a permanent about to be destroyed, with the ability's condition, so Dog Umbra has it
//! only while its controller controls the enchanted creature. For "you", of the Aura with the
//! ability ([`Objects::This`](crate::Objects::This)). Build it with
//! [`Ability::umbra_armor`](crate::Ability::umbra_armor).
//!
//! [CR 702.89a]: https://yawgatog.com/resources/magic-rules/#R70289a
//! [CR 702.119a]: https://yawgatog.com/resources/magic-rules/#R702119a
//! [`Act::PaysEcho`]: crate::Act::PaysEcho
//! [`When::AsUsual`]: super::When::AsUsual
//!
//! # `GrantCastAbility`
//!
//! Give matching spells the indexed ability as they are cast.
//!
//! # `GrantFirstCastAbility`
//!
//! Give the first matching spell a player casts each turn the indexed ability as it is cast.
//!
//! # `GrantOffspring`
//!
//! "Creature spells you cast gain offspring {2} as you cast them." Grant a separate optional
//! offspring cost and its linked enters trigger (CR 702.175a–b).
//!
//! # `GrantStickerKicker`
//!
//! "Creature spells you cast have sticker kicker {1}."
//!
//! Each spell that you cast and a filter accepts has sticker kicker with this cost
//! ([CR 702.33h]): "'Sticker kicker [cost]' means 'Kicker [cost]' and 'As an additional cost to cast
//! this spell, if it's kicked, you get a ticket counter and you may put a sticker on this spell.'"
//! One instance for each such rule in force, each paid for once and separately, beside any kicker the
//! spell prints. The spell is kicked for whatever asks from outside it, and its own abilities, which
//! are linked to the kicker they are printed with, don't see it (see CR 702.33e). It was asked as the
//! cast was offered, so the spell stays kicked and stickered when what gave it has left. The cost is
//! some mana with no {X}. For "you". Wicker Picker.
//!
//! [CR 702.33h]: https://yawgatog.com/resources/magic-rules/#R70233h
//!
//! # `GrantReplicate`
//!
//! "Each instant and sorcery spell you cast has replicate. The replicate cost is equal to its mana
//! cost."

#[cfg(doc)]
use super::Governed;
