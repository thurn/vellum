//! The full rules of the variants of [`Governed`](super::Governed) that give a keyword to spells or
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
//! Each card that you own and a filter accepts has madness while it isn't on the battlefield,
//! with a madness cost equal to its mana cost (see CR 702.35a), beside any madness it prints.
//! Which madness exiled a card is settled as it is discarded, so its owner may still cast it
//! after this has ended. For "you". Falkenrath Gorger.
//!
//! # `GrantRebound`
//!
//! Each spell that you control and a filter accepts has rebound (see CR 702.88a), beside any it
//! prints. For "you", and asked as the spell finishes resolving. Cast Through Time.
//!
//! # `GrantSplitSecond`
//!
//! Each spell that you control and a filter accepts has split second (see CR 702.61a), beside any
//! it prints. For "you", and asked of each spell on the stack whenever a player could cast a spell
//! or activate an ability, so a spell loses it when this ends. Samut, Tyrant of Naktamun.
//!
//! # `GrantConspire`
//!
//! Each spell that you cast and a filter accepts has conspire (see CR 702.78a), beside any it
//! prints: one instance for each such rule in force, paid for separately (see CR 702.78b). For
//! "you", asked as the cast is offered and again as the spell becomes cast. Wort, the Raidmother.
//!
//! # `GrantReplicateCost`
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
//! The players this is for may pay {0} rather than the echo cost of a permanent they control
//! ([CR 118.9]): "An alternative cost is a cost listed in a spell’s text, or applied to it from
//! another effect, that its controller may pay rather than paying the spell’s mana cost." An echo
//! cost is no spell's cost, but the choice is the same. They choose as the echo ability resolves,
//! and may still pay the echo cost itself. The echo cost is then paid, for an ability that asks
//! ([`Act::PaysEcho`]). Thick-Skinned Goblin.
//!
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
//!
//! # `UmbraArmor`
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
