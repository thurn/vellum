//! The full rules of the blocking and combat damage variants of
//! [`Governed`], one section for each variant. The module holds no code.
//!
//! # `Block`
//!
//! Blocking with these creatures, as "This creature can't block." says
//! ([CR 509.1a]): "The defending player chooses which creatures they control, if any,
//! will block." The players are those who would declare the block: "you", the
//! creatures' controller. Falter says it of a [`Group`].
//!
//! # `BlockAnyNumber`
//!
//! The creature may block any number of attackers. This changes the limit of one in
//! [CR 509.1a], which says "For each of the chosen creatures, the defending player chooses one
//! creature for it to block". Use with [`When::AsUsual`] and read it during declaration.
//!
//! # `BlockAdditional`
//!
//! Each may block this many attackers more.
//!
//! The creature may block this many attackers besides the first, as "This creature can block
//! an additional creature each combat." says with 1. It raises the limit of one in
//! [CR 509.1a], "For each of the chosen creatures, the defending player chooses one creature
//! for it to block", and two abilities that say it add up. Use with [`When::AsUsual`]. Each
//! blocked attacker is blocked on its own: the creature divides its combat damage among them.
//! For `Objects::AttachedTo`, count each attachment on the blocker at declaration, even
//! when several copies of the same Aura grant the permission. A resolving effect may start it on
//! a target, as "Target creature can block an additional creature this turn." does, and two such
//! effects add up too. A static ability may say it of a [`Group`], as Brave the Sands's "Each
//! creature you control can block an additional creature each combat." does. The filter is read
//! of the blocker for the controller of the permanent with the ability, and each such permanent
//! adds its own number.
//!
//! # `BlockAdditionalAmount`
//!
//! The same, by an amount read at declaration.
//!
//! [`BlockAdditional`](super::Governed::BlockAdditional) with a number that is counted, as "This
//! creature can block an additional creature each combat for each Equipment attached to this
//! creature." says. Only a static ability says it. Whenever the limit of [CR 509.1a] is asked for,
//! the amount is read anew for the permanent with the ability and its controller, so Equipment that
//! leaves before blockers are declared doesn't count. It is about the creature with the ability,
//! the one that permanent is attached to, or a [`Group`]. A resolving effect would have to keep the
//! number it began with, which nothing stores.
//!
//! # `CannotRepeatDefender`
//!
//! "This creature can't attack a player it has already attacked this turn."
//!
//! This creature cannot attack a player it already attacked this turn, as Port Razer's "can't
//! attack a player it has already attacked this turn" says ([CR 508.1c]). The players are those it
//! was declared attacking ([CR 508.6]), whether or not its damage got through. A planeswalker of
//! such a player and a battle they protect can still be attacked, and attacking one never counts as
//! attacking the player. A creature put onto the battlefield attacking never attacked (see
//! CR 508.4), and one that has left the battlefield and returned is a new object that has attacked
//! nobody (see CR 400.7). Made with [`When::Never`] for "you". Port Razer.
//!
//! [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
//!
//! # `MustBlock`
//!
//! "All creatures able to block [objects] do so.": each creature able to block one of
//! these attackers has, for each of them, a requirement to block it ([CR 509.1c]): "The
//! defending player checks each creature they control to see whether it's affected by
//! any requirements (effects that say a creature must block, or that it must block if
//! some condition is met)." Made with [`When::AsUsual`]. Of the creature with the
//! ability ([`Objects::This`]), the one its Aura or Equipment is attached to
//! ([`Objects::AttachedTo`]), or the target of the effect that starts it ("all creatures able
//! to block target creature this turn do so"). The creatures that must block are read as
//! blockers are declared, so one that enters after the effect began must block too.
//!
//! # `MustBeBlocked`
//!
//! "[Objects] must be blocked if able": one requirement for each of these attackers,
//! obeyed when one or more creatures block it ([CR 509.1c]): "If the number of
//! requirements that are being obeyed is fewer than the maximum possible number of
//! requirements that could be obeyed without disobeying any restrictions, the
//! declaration of blockers is illegal." Made with [`When::AsUsual`], usually by an effect
//! about its target for a turn.
//!
//! # `MustBlockBy`
//!
//! "All [blockers] able to block [attackers] do so".
//!
//! "All creatures with flying able to block this creature do so.": [`Governed::MustBlock`] of the
//! creatures `blockers` accepts alone. Each of them has a requirement of its own to block each
//! attacker this is about ([CR 509.1c]), so one that can block only one of several such attackers
//! blocks any one of them. Which creatures the filter accepts is read as blockers are declared,
//! for the controller of the permanent with the ability. Made with [`When::AsUsual`] for "you" by a
//! static ability of the attacker, or of a permanent attached to it. Talruum Piper.
//!
//! A resolving effect starts it about the attacker its trigger names ([`Objects::TriggeredOn`]), as
//! "all creatures with magnet counters on them block that creature this turn if able" does. The
//! filter is still read as blockers are declared, so a creature that gets such a counter after the
//! effect began must block too ([CR 611.2c]): "it can affect objects that weren't affected when
//! that continuous effect began." Magnetic Web.
//!
//! # `BlockedBy`
//!
//! These attackers can be blocked only as `by` allows: by the creatures a filter accepts
//! or refuses, by enough or few enough creatures, or by no creature with greater power
//! ([CR 509.1b]). Made with [`When::AsUsual`]. Said of the creatures a filter accepts
//! (`Objects::All` on the battlefield), the declaration of blockers reads it from the
//! permanents and emblems that make it, as the Ring's "Your Ring-bearer ... can't be
//! blocked by creatures with greater power." is.
//!
//! # `BlocksOnly`
//!
//! These can block only attackers the filter accepts.
//!
//! These blockers can block only attackers accepted by the filter ([CR 509.1b]).
//! Made with [`When::AsUsual`]. A creature's own static ability can compare the attacker's power
//! with its own ([`crate::Filter::NO_STRONGER_THAN_THIS`]), both read as blockers are declared:
//! Spitfire Handler. An effect that started it keeps its controller, who is "you" in a filter of
//! whose attackers they are, whoever controls the blockers later: "can't block creatures you
//! control" of Immortal Obligation. A static ability about the creature it is attached to can
//! compare the attacker's power with that creature's present toughness
//! ([`crate::Filter::WEAKER_THAN_BLOCKERS_TOUGHNESS`]): Ironclaw Curse. One about the creatures a
//! filter accepts is of every player's creatures, and which those are is read as blockers are
//! declared: "Creatures with flying can block only creatures with flying." of Chaosphere.
//!
//! # `ReachAgainst`
//!
//! "[Objects] can block [attackers] as though it had reach".
//!
//! "This creature can block Dragons as though it had reach.": these creatures count as having
//! reach when they are declared as blockers of an attacker the filter accepts, and at no other
//! time ([CR 609.4]): "Some effects state that a player may do something “as though” some
//! condition were true or a creature can do something “as though” some condition were true. This
//! applies only to the stated action." Made with [`When::AsUsual`] for "you" by a static ability.
//! Dragon Hunter.
//!
//! # `BlocksShadow`
//!
//! These can block creatures with shadow.
//!
//! "This creature can block creatures with shadow as though they didn't have shadow.": these
//! creatures can be declared as blockers of an attacker with shadow without having it themselves
//! (see CR 702.28b). The attacker keeps shadow for everything else ([CR 609.4]). One of these
//! creatures that has shadow itself can block nothing: a creature with shadow can't block one
//! without it, and for these every attacker counts as one without it, as the cards' rulings say.
//! Made with [`When::AsUsual`] for "you" by a static ability. Aetherflame Wall, Aether Web.
//!
//! # `BlocksAsThoughShadow`
//!
//! "As though [these] had shadow".
//!
//! "This creature can block creatures with shadow as though this creature had shadow.": these
//! creatures can be declared as blockers of an attacker with shadow without having it themselves
//! (see CR 702.28b), and can still block one without shadow, because the permission is only for
//! the attackers it names ([CR 609.4]): "This applies only to the stated effect." One that has
//! shadow too can still block only creatures with shadow. Whatever else limits the attacker's
//! blockers, such as flying, still does. Made with [`When::AsUsual`] for "you" by a static ability.
//! Heartwood Dryad, Wall of Diffusion.
//!
//! # `BlockDespiteLandwalk`
//!
//! These can block creatures with landwalk.
//!
//! "Enchanted creature ... can block creatures with landwalk abilities as though they didn't have
//! those abilities.": these creatures can be declared as blockers of an attacker with any landwalk
//! ability, whichever lands the defending player controls (see CR 702.14c). A landwalk ability
//! usually names a land type, "but it can also be the card type land plus any combination of land
//! types, card types, and/or supertypes" ([CR 702.14a]), so nonbasic, artifact and snow landwalk
//! are among them. The attacker keeps the ability for everything else
//! ([CR 609.4]), and whatever else limits its blockers still does. Made with [`When::AsUsual`]
//! for "you" by a static ability. Street Savvy.
//!
//! # `BlockDespite`
//!
//! "Creatures with mountainwalk can be blocked as though they didn't have mountainwalk."
//!
//! The landwalk keywords named stop no block, whoever controls the attacker or the blocker (see CR
//! 702.14c). Another landwalk that the attacker has still does, so one with islandwalk and
//! mountainwalk can't be blocked while the defending player controls an Island. The attacker keeps
//! the ability for everything else that asks ([CR 609.4]). A text change of the permanent that says
//! it changes which landwalk it names. Landwalk of a kind of land with no keyword of its own, as
//! legendary landwalk, is not among them. Made with [`When::AsUsual`] for [`Players::EachPlayer`] by
//! a static ability of a permanent. Crevasse.
//!
//! # `BlocksAnyIfAble`
//!
//! "[Objects] blocks this turn if able", whatever it blocks.
//!
//! "[Objects] blocks this turn if able" or "blocks each combat if able": a requirement that each of these creatures blocks,
//! whatever attacker it blocks ([CR 509.1c]): "The defending player checks each creature they
//! control to see whether it's affected by any requirements (effects that say a creature must
//! block, or that it must block if some condition is met)." One that is tapped or can't block
//! any attacker can obey none, so the requirement asks nothing of it. [`Governed::MustBlock`]
//! is about the attacker everyone must block, and [`Governed::BlocksIfAble`] names the one
//! attacker. Made with [`When::AsUsual`]. Culvert Ambusher. "Attacks or blocks this turn if
//! able" is this beside [`Governed::MustAttack`]. Or of a [`Group`], as "Creatures your opponents
//! control block this turn if able" is. Spirespine says it of itself and of the creature it
//! enchants.
//!
//! # `AssignsCombatDamage`
//!
//! These assign combat damage as `by` says.
//!
//! These creatures assign combat damage as `by` says rather than equal to their power
//! ([CR 510.1a]): "Each attacking creature and each blocking creature assigns combat damage equal
//! to its power." Made with [`When::AsUsual`], for "you". Doran, the Siege Tower says it of each
//! creature (`Objects::All` on the battlefield, read from the permanents that say it), Rhox of
//! itself, and Ophidian's trigger of itself for the turn.
//!
//! # `ChooseBlocks`
//!
//! "You choose how those creatures block": the named player makes every choice of a declaration of
//! blockers in place of each player the rule applies to ([CR 509.1a]): "The defending player
//! chooses which creatures they control, if any, will block." The creatures' controller is still
//! the defending player, whose resources pay any cost to block, and who may refuse to pay one
//! that another player's choice asks of them. Of two such effects, the one that began last
//! chooses. Only a resolving effect starts it, for "you", made with [`When::AsUsual`]. It asks
//! nothing of the creatures: "Creatures your opponents control block this turn if able" is
//! [`Governed::BlocksAnyIfAble`] of a [`Group`] beside it. Brutal Hordechief.
//!
//! # `AttackerChoosesBlocks`
//!
//! "The attacking player chooses how each creature blocks each combat."
//!
//! "The attacking player chooses how each creature blocks each combat": the active player makes
//! every choice of the declaration of blockers in place of each defending player, one defending
//! player after another ([CR 509.1a]). The restrictions, requirements and costs to block are those
//! of [`Governed::ChooseBlocks`]: the creatures' controller pays, and may refuse to. Of this and an
//! effect that names another player, the one with the later timestamp says who chooses. Made for
//! each player with [`When::AsUsual`] by a static ability of a permanent. Invasion Plans.
//!
//! # `BlocksByRandomPiles`
//!
//! "Instead of declaring blockers, each defending player ... divides them into a number of piles
//! ... Assign each pile ... at random."
//!
//! "Instead of declaring blockers, each defending player chooses any number of creatures they
//! control and divides them into a number of piles equal to the number of attacking creatures for
//! whom that player is the defending player": a pile may be empty ([CR 700.3d]), and a creature
//! that can block additional creatures may be in that many. Each pile is assigned to a different one
//! of those attackers at random, and each creature in it that can block that attacker does. One that
//! can't, by evasion or a restriction of its own, blocks nothing with that pile. No blockers are
//! declared, so nothing is asked of the blocks as a set: menace doesn't stop a lone blocker, and no
//! requirement is obeyed. Nobody can pay a cost to block, so a creature that has one doesn't block.
//! Of players, made with [`When::AsUsual`], and only a resolving effect starts it. Camouflage.
//!
//! [CR 700.3d]: https://yawgatog.com/resources/magic-rules/#R7003d
//!
//! # `OnlyTheseBlock`
//!
//! "Only creatures in the chosen piles can block this turn.": [`Governed::OnlyTheseAttack`] of
//! blocking ([CR 509.1b]), for each player whose creatures were separated. Stand or Fall.
//!
//! # `BeBlocked`
//!
//! Blocking these creatures, which "can't be blocked".
//!
//! Blocking these attacking creatures, as "This creature can't be blocked." and Kappa
//! Cannoneer's "It can't be blocked this turn." say ([CR 509.1b]): "The defending player
//! checks each creature they control to see whether it's affected by any restrictions
//! (effects that say a creature can't block, or that it can't block unless some condition
//! is met)." Made with [`When::AsUsual`], for "you", the attackers'
//! controller. Phantom Warrior has it, and Deepchannel Mentor of a [`Group`].
//!
//! # `BlocksIfAble`
//!
//! "[Blockers] block [attackers] this combat if able."
//!
//! "[Blockers] block [attackers] this combat if able": for each pair of a blocker and an
//! attacker these name, a requirement that the blocker block that attacker
//! ([CR 509.1c]): "If the number of requirements that are being obeyed is fewer than the
//! maximum possible number of requirements that could be obeyed without disobeying any
//! restrictions, the declaration of blockers is illegal." A blocker that is tapped or
//! can't block that attacker can obey none, so the requirement asks nothing of it. Only a
//! resolving effect starts it, which settles both sides as it resolves (as a target and
//! "this creature" are read then), so it is about one attacker even after that attacker
//! changes. Made with [`When::AsUsual`]. Provoke says it of its target and its creature
//! ([CR 702.39a]), Avalanche Tusker of "target creature" and "it", and Hunt Down and
//! Rimehorn Aurochs of two targets. The effect is on the blockers alone. A blocker that is an
//! illegal target need not block, but an attacker that is one must still be blocked while it is
//! the same creature, as Feral Contest's ruling says.
//!
//! With `attackers` every [`Filter::Attacking`](crate::Filter::Attacking) permanent, "it blocks each
//! attacking creature this turn if able" is about whichever creatures are attacking as blockers are
//! declared, those of a later combat included: Blaze of Glory is cast before attackers are declared
//! too.
//!
//! # `BlockThoughTapped`
//!
//! These creatures can block though tapped.
//!
//! "Tapped creatures you control can block as though they were untapped": the creatures may be
//! declared as blockers while tapped, against the restriction of [CR 509.1a] ("The chosen
//! creatures must be untapped"). Every other restriction still holds, and blocking leaves them
//! tapped. Made with [`When::AsUsual`] for "you". Masako the Humorless.
//!
//! # `PayManaValueInstead`
//!
//! "Pay {X}, the spell's mana value."
//!
//! "You may pay {X} rather than pay the mana cost for [spells] you cast, where X is that spell's
//! mana value": an alternative cost ([CR 118.9]) of that much generic mana, for the spells the
//! filter accepts, cast from any zone. An {X} in the mana cost is then 0 (see CR 107.3b).
//! Kentaro, the Smiling Cat.
//!
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
//!
//! # `RequireBlock`
//!
//! For each attacker, at least one able creature in the named set must block it.
//!
//! # `BlockSameSector`
//!
//! "Creatures in each sector can be blocked only by creatures in the same sector" (see CR
//! 702.158e).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//! [CR 510.1a]: https://yawgatog.com/resources/magic-rules/#R5101a
//! [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
//! [CR 702.14a]: https://yawgatog.com/resources/magic-rules/#R70214a
//! [CR 702.39a]: https://yawgatog.com/resources/magic-rules/#R70239a

// The names that the sections link to.
#[cfg(doc)]
use super::{GOADED, Governed, Group, When};
#[cfg(doc)]
use crate::effect::{Objects, Players};
