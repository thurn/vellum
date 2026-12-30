//! The full rules of the attacking and blocking variants of
//! [`Governed`](super::Governed), one section for each variant. The module holds no code:
//! the variants' doc comments link here so that the enum stays short.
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
//! [`BlockAdditional`](super::Governed::BlockAdditional) with a number that is counted, as "This
//! creature can block an additional creature each combat for each Equipment attached to this
//! creature." says. Only a static ability says it. Whenever the limit of [CR 509.1a] is asked for,
//! the amount is read anew for the permanent with the ability and its controller, so Equipment that
//! leaves before blockers are declared doesn't count. It is about the creature with the ability,
//! the one that permanent is attached to, or a [`Group`]. A resolving effect would have to keep the
//! number it began with, which nothing stores.
//!
//! # `Attack`
//!
//! Attacking with these creatures, as "This creature can't attack." says ([CR 508.1c]):
//! "The active player checks each creature they control to see whether it's affected by any
//! restrictions (effects that say a creature can't attack, or that it can't attack unless
//! some condition is met)." A condition of the ability that names
//! [`Players::DefendingPlayer`], as "unless defending player controls an Island" and "if
//! defending player controls an untapped land" do, is asked of each player the creature
//! could attack, through the words of the text of the permanent with the ability: when a
//! text change makes Dandân's "Island" read as "Swamp", it asks for a Swamp. The players
//! are those who would declare the attack: "you", the creatures' controller.
//!
//! # `AttackItsOwner`
//!
//! Attacking their owner with these creatures, as Alexios, Deimos of Kosmos's "can't attack its
//! owner" says (see CR 508.1c). Their owner's planeswalkers, and battles that player protects,
//! can still be attacked. Made with [`When::Never`] for "you", of [`Objects::This`].
//!
//! # `AttackItsOwnerOrPlaneswalkers`
//!
//! Attacking their owner or a planeswalker their owner controls with these creatures, as Xantcha,
//! Sleeper Agent's "can't attack its owner or planeswalkers its owner controls" says
//! ([CR 508.1c]). A battle that player protects can still be attacked. The owner of a token is the
//! player who created it, whoever controls it (see CR 111.2). Made with [`When::Never`] for "you",
//! of [`Objects::This`].
//!
//! # `CannotRepeatDefender`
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
//! # `AttackYouOrYourPlaneswalkers`
//!
//! Attacking "you" or a planeswalker you control with these creatures, as Eriette of the
//! Charmed Apple's "Each creature that's enchanted by an Aura you control can't attack you
//! or planeswalkers you control." says. It is a restriction ([CR 508.1c]) on what each
//! creature attacks, so the creature may still attack another player, a planeswalker of
//! theirs, or a battle, whoever protects it. "You" is the controller of the permanent with
//! the ability, and the filter is read for them. A creature put onto the battlefield
//! attacking may attack them all the same ([CR 508.4c]): "A creature that's put onto the
//! battlefield attacking or that is stated to be attacking isn't affected by requirements or
//! restrictions that apply to the declaration of attackers." Made with [`When::Never`], of
//! the creatures a filter accepts on the battlefield, of the one creature the Aura with the
//! ability is attached to ([`Objects::AttachedTo`], Vow of Duty), or, by a resolved effect, of its
//! targets or the creatures the instruction before acted on. There "you" is the player who controlled that
//! effect, whoever controls the creatures later: Promise of Loyalty.
//!
//! # `AttackYouOrYourPermanents`
//!
//! Attacking "you" or a permanent you control with these creatures: "can't attack you or a
//! permanent you control". It is [`Governed::AttackYouOrYourPlaneswalkers`] of each battle you
//! control as well, whoever protects it ([CR 508.1b]): "the active player announces which player,
//! planeswalker, or battle each of the chosen creatures is attacking." So a Siege that an opponent
//! protects against you is one the creature can't attack, and a battle that you protect and
//! another player controls is one it can. Made as that rule is: Immortal Obligation, Willie
//! Lumpkin, Postman.
//!
//! # `AttackPlayersOrPlaneswalkers`
//!
//! Attacking some players or a planeswalker they control with these creatures: "If one or more
//! opponents had the highest result, this creature can't attack those players or planeswalkers they
//! control this combat." Only a resolved effect says it, with [`When::Never`]. Who the players are
//! is settled as it resolves, and only the opponents of its controller among them are barred, so a
//! player tied with them for the highest result bars nobody by being its controller. As with
//! [`Governed::AttackYouOrYourPlaneswalkers`], a battle that a barred player protects can still be
//! attacked. Chaos Dragon.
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
//! "This creature can block Dragons as though it had reach.": these creatures count as having
//! reach when they are declared as blockers of an attacker the filter accepts, and at no other
//! time ([CR 609.4]): "Some effects state that a player may do something “as though” some
//! condition were true or a creature can do something “as though” some condition were true. This
//! applies only to the stated action." Made with [`When::AsUsual`] for "you" by a static ability.
//! Dragon Hunter.
//!
//! # `BlocksShadow`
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
//! "Enchanted creature ... can block creatures with landwalk abilities as though they didn't have
//! those abilities.": these creatures can be declared as blockers of an attacker with any landwalk
//! ability, whichever lands the defending player controls (see CR 702.14c). A landwalk ability
//! usually names a land type, "but it can also be the card type land plus any combination of land
//! types, card types, and/or supertypes" ([CR 702.14a]), so nonbasic, artifact and snow landwalk
//! are among them. The attacker keeps the ability for everything else
//! ([CR 609.4]), and whatever else limits its blockers still does. Made with [`When::AsUsual`]
//! for "you" by a static ability. Street Savvy.
//!
//! # `AttackDespiteDefender`
//!
//! The creatures `Objects` names can attack as though they didn't have defender (see
//! [CR 702.3b]). Made with [`When::AsUsual`]. Drowsing Tyrannodon (with a condition), Wall
//! of One Thousand Cuts (this turn), High Alert, Assault Formation.
//!
//! # `AttackAsThoughHasty`
//!
//! The creatures `creatures` names can be declared as attackers as though they had haste (see
//! CR 302.6 and [CR 702.10b]). They don't have haste, so their {T} abilities stay barred.
//! `defenders` limits it to those players and their planeswalkers, never a battle; `None` is
//! every player, planeswalker and battle. Read for the controller of the permanent that says
//! it, of every player's creatures the filter accepts. Only `Players::EachOpponent` limits it.
//! Made with [`When::AsUsual`] by a static ability. Instill Energy, Frenzied Saddlebrute.
//!
//! [CR 702.10b]: https://yawgatog.com/resources/magic-rules/#R70210b
//!
//! # `AttackDespiteDefenderAgainst`
//!
//! The creature with this static ability can attack the players `Players` names as though it
//! didn't have defender (see [CR 702.3b], [CR 508.1c]). Defender is waived only when attacking
//! those players themselves, not other players, planeswalkers or battles. When the ability also
//! has a condition that names [`crate::Players::DefendingPlayer`], both the condition and
//! `Players` are read for each defending player individually. Made with [`When::AsUsual`].
//! Weathered Sentinels.
//!
//! # `MustAttack`
//!
//! "[Objects] attacks each combat if able": a requirement of each of these creatures
//! ([CR 508.1d]): "The active player checks each creature they control to see whether
//! it's affected by any requirements (effects that say a creature attacks if able, or
//! that it attacks if some condition is met)." Made with [`When::AsUsual`]. Or of a [`Group`].
//! "Creatures target opponent controls attack this turn if able" is of the group "creatures you
//! control" with that target as the rule's players: the filter's "you" is the player whom the
//! effect began for, so the group has the creatures that come under their control later.
//!
//! # `BlocksAnyIfAble`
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
//! # `Goaded`
//!
//! The creature an effect goaded ([CR 701.15b]): "A goaded creature attacks each combat
//! if able and attacks a player other than the controller of the permanent, spell, or
//! ability that caused it to be goaded if able." Only [`crate::Effect::Goad`] starts it,
//! as [`GOADED`], on each creature it goads until the goading player's next turn, so it
//! names no objects: each effect that started it is about one creature and was made by
//! one player.
//!
//! # `GoadedMatching`
//!
//! "[Objects] are goaded": what [`Governed::Goaded`] says, of the creatures named and for as long
//! as this says it. "You" is the player other than whom they attack ([CR 701.15b]): the controller
//! of the permanent whose static ability it is, or of the spell or ability that started it. Made
//! with [`When::AsUsual`]. A static ability says it of its own permanent, of the one that is
//! attached to, or of a [`Group`], as Koloth, Tribble Hunter's "All Tribbles ... are goaded" does,
//! and has no condition. An effect says it of the permanents it names, for a duration that
//! [`crate::Effect::Goad`] doesn't have: Kang, Suspicious Captain's "Kang and that creature are
//! goaded for as long as you control Kang".
//!
//! # `AssignsCombatDamage`
//!
//! These creatures assign combat damage as `by` says rather than equal to their power
//! ([CR 510.1a]): "Each attacking creature and each blocking creature assigns combat damage equal
//! to its power." Made with [`When::AsUsual`], for "you". Doran, the Siege Tower says it of each
//! creature (`Objects::All` on the battlefield, read from the permanents that say it), Rhox of
//! itself, and Ophidian's trigger of itself for the turn.
//!
//! # `Alone`
//!
//! "[Creatures] can't attack or block alone": a restriction on each of these creatures
//! as an attacker if `attack`, and as a blocker if `block`, broken when it is the only
//! creature declared ([CR 508.1c]): "The active player checks each creature they control
//! to see whether it's affected by any restrictions (effects that say a creature can't
//! attack, or that it can't attack unless some condition is met)." And blocking
//! ([CR 509.1b]): "If any restrictions are being disobeyed, the declaration of blockers
//! is illegal." Made with [`When::AsUsual`]. Sightless Brawler says it of itself and of the
//! creature it enchants.
//!
//! # `OnlyAttacksAlone`
//!
//! "[Creatures] can only attack alone": a restriction on each of these creatures as an attacker,
//! broken when any other creature is declared beside it ([CR 508.1c]). It is not a requirement, so
//! such a creature may stay home, and another creature that must attack keeps it there. Only
//! the declaration counts ([CR 506.5]): "A creature attacks alone if it's the only creature
//! declared as an attacker during the declare attackers step." A creature put onto the
//! battlefield attacking breaks nothing. Made with [`When::AsUsual`]. Master of Cruelties.
//!
//! # `CombatLimit`
//!
//! "No more than [n] creatures can attack each combat", and the same of blocking: a
//! restriction on the declaration as a whole ([CR 508.1c], [CR 509.1b]), at most
//! `attackers` attackers and at most `blockers` blockers where each is given. Made with
//! [`When::AsUsual`] for each player.
//!
//! # `AttackLimitAgainst`
//!
//! "No more than [n] creatures can attack you each combat": a restriction on the declaration as a
//! whole ([CR 508.1c]) that counts only the creatures attacking the named player directly. Any
//! number may attack that player's planeswalkers, the battles they protect and the other players.
//! It is read as attackers are declared, so a permanent that says it "as long as it is tapped"
//! removes no attacker by becoming tapped later, and a creature put onto the battlefield attacking
//! ignores it (see CR 508.4c). Of several, the least number counts. Made with [`When::AsUsual`] for
//! each player, whose creatures it stops, against [`Players::You`], by a static ability. Mirri,
//! Weatherlight Duelist.
//!
//! # `AttackCost`
//!
//! "Creatures can't attack you unless their controller pays [cost] for each creature they
//! control that's attacking you": a cost to attack the players it applies to, paid once
//! for each creature attacking them ([CR 508.1h]): "If any of the chosen creatures require
//! paying costs to attack, or if any optional costs to attack were chosen, the active
//! player determines the total cost to attack." A requirement to attack that only paying
//! it could obey need not be ([CR 508.1d]): "If a creature can't attack unless a player
//! pays a cost, that player is not required to pay that cost". Made with
//! [`When::AsUsual`] for "you".
//!
//! # `AttackCostBy`
//!
//! "Creatures can't attack you unless their controller pays {X} for each creature they control
//! that's attacking you, where X is [amount]": [`Governed::AttackCost`] of that much generic mana.
//! The amount is read of the permanent that says it as the total cost to attack is determined, and
//! what is owed doesn't change afterwards ([CR 508.1h]): "Once the total cost is determined, it
//! becomes “locked in.”" An amount of 0 costs nothing, and attacking a planeswalker or a battle
//! costs nothing. Two permanents that say it each add their amount. Made with [`When::AsUsual`] for
//! "you" by a static ability of a permanent. Collective Restraint.
//!
//! # `AttackCostWithPlaneswalkers`
//!
//! "Creatures can't attack you or planeswalkers you control unless their controller pays [cost]
//! for each of those creatures": [`Governed::AttackCost`], owed too for each creature that
//! attacks a planeswalker the player controls ([CR 508.1h]): "If any of the chosen creatures
//! require paying costs to attack, or if any optional costs to attack were chosen, the active
//! player determines the total cost to attack." Attacking a battle costs nothing. Made with
//! [`When::AsUsual`] for "you", as Archangel of Tithes says it while it is untapped.
//!
//! # `AttackCostAnywhereBy`
//!
//! "This turn, creatures can't attack unless their controller pays {X} for each attacking creature
//! they control": a cost of the amount in generic mana for each creature that attacks, whatever
//! player, planeswalker or battle it attacks ([CR 508.1h]). Only a resolving effect starts it, for
//! each player, whose creatures owe it, the player who controlled the effect among them. The amount
//! is worked out as the effect begins (see CR 608.2h), and creatures that arrive later owe it too.
//! Several of them add up, an amount of 0 costs nothing, and no requirement makes a player pay
//! ([CR 508.1d]). Made with [`When::AsUsual`]. War Tax.
//!
//! # `AttackTaxPerCounter`
//!
//! "Each creature with one or more counters on it can't attack you or planeswalkers you control
//! unless its controller pays {X}, where X is the number of counters on that creature": a cost to
//! attack the player it applies to or a planeswalker they control, found apart for each attacker
//! from the counters of every kind on that attacker ([CR 508.1h]): "If any of the chosen creatures
//! require paying costs to attack, or if any optional costs to attack were chosen, the active
//! player determines the total cost to attack." A creature with no counter pays nothing, and
//! attacking a battle costs nothing. As with [`Governed::AttackCost`], no requirement makes a
//! player pay it ([CR 508.1d]). Made with [`When::AsUsual`] for "you" by a static ability of a
//! permanent, and two of them each ask for the whole cost. Nils, Discipline Enforcer.
//!
//! # `WalkerAttackTax`
//!
//! "Creatures can't attack planeswalkers you control unless their controller pays {1} for each
//! creature they control that's attacking a planeswalker you control": a cost of that much generic
//! mana for each creature that attacks a planeswalker of the player it applies to ([CR 508.1h]).
//! Attacking the player or a battle they protect costs nothing, so a creature that must attack
//! still has to where it can attack one of those, and no requirement makes a player pay
//! ([CR 508.1d]). Each permanent that says it adds its cost, for the player who controls that
//! permanent as attackers are declared. Made with [`When::AsUsual`] for "you" by a static ability of
//! a permanent. Onakke Oathkeeper.
//!
//! # `AttackLifeCost`
//!
//! "Creatures can't attack you or planeswalkers you control unless their controller pays 2 life
//! for each of those creatures": a cost of that much life for each creature that attacks the player
//! it applies to or one of the `defended` planeswalkers, which are the planeswalkers that player
//! controls ([CR 508.1h]): "Costs may include paying mana, tapping permanents, sacrificing
//! permanents, discarding cards, and so on." A player can't pay more life than they have
//! (CR 119.4), so they can't attack with more creatures than they have the life for. Attacking
//! another player or a battle costs nothing, and no requirement makes a player pay ([CR 508.1d]).
//! Made with [`When::AsUsual`] for "you". Several of them add up. Sivitri, Dragon Master.
//!
//! # `AttackNearest`
//!
//! "Each player may attack only the nearest opponent in the last chosen direction and planeswalkers
//! controlled by that opponent": a restriction on each creature of the players it applies to
//! ([CR 508.1c]). The nearest opponent is found from the seat of the attacking player as attackers
//! are declared, among the players still in the game, so another player takes the place of one who
//! left. A battle is neither that opponent nor a planeswalker, so it can't be attacked. A creature put
//! onto the battlefield attacking ignores it ([CR 508.4c]), and it says nothing of whom spells or
//! abilities may target. Two restrictions that name different opponents leave nobody to attack.
//! Several effects of one permanent all follow the direction chosen last, "the last chosen
//! direction". Made with [`When::AsUsual`]. Teyo, Geometric Tactician.
//!
//! # `AttackCostPart`
//!
//! "This creature can't attack unless you return an enchantment you control to its owner's
//! hand.": a cost to attack that is not mana, which the creature's controller pays once for
//! each such creature they attack with, whatever it attacks ([CR 508.1h]): "Costs may include
//! paying mana, tapping permanents, sacrificing permanents, discarding cards, and so on." The
//! cost is one that [`crate::CostPart::paid_to_attack`] accepts: a number of permanents the
//! player controls, returned, sacrificed or tapped, and one that is tapped is never a creature that
//! is attacking or blocking. A creature whose cost can't be paid beside those of
//! the attackers already chosen can't be chosen, and a requirement to attack doesn't make a
//! player pay ([CR 508.1d]). Made with [`When::AsUsual`] for "you" by a static ability about
//! [`Objects::This`]. Floodtide Serpent.
//!
//! # `AttackOrBlockCostPart`
//!
//! "This creature can't attack or block unless you tap an untapped creature you control not
//! declared as an attacking or blocking creature this combat": [`Governed::AttackCostPart`] of the
//! creature with the ability, owed as it is declared as a blocker too ([CR 509.1d]). A creature
//! whose cost can't be paid beside those of the blockers already chosen can't be chosen, nor can
//! one that would have to pay for them, and a requirement to block doesn't make a player pay
//! ([CR 509.1c]). Made with [`When::AsUsual`] for "you" by a static ability. Hollow Warrior.
//!
//! # `BlockCost`
//!
//! "Creatures can't block unless their controller pays [cost] for each of those creatures": a
//! cost to block, paid once for each creature that blocks, however many attackers it blocks
//! ([CR 509.1d]): "If any of the chosen creatures require paying costs to block, the
//! defending player determines the total cost to block." A requirement to block need not be
//! obeyed by paying it ([CR 509.1c]): "If a creature can't block unless a player pays a cost,
//! that player is not required to pay that cost". Made with [`When::AsUsual`] for each player,
//! as Archangel of Tithes says it while it is attacking. The cost can include generic mana and
//! single colored or colorless symbols.
//!
//! # `BlockCostAgainst`
//!
//! "These can't block a matching creature unless you pay this cost": a cost to block that each of
//! `blockers` owes once if it blocks an attacker that `attackers` accepts, however many of those it
//! blocks ([CR 509.1d]). The controller of the blocking creature pays. The cost is one that
//! [`crate::CostPart::paid_to_block`] accepts: an amount of life, which no player can pay with less
//! life than that (see CR 119.4), or an amount of generic mana. What the attackers are, such as their
//! power, is read as blockers are declared. A requirement to block need not be obeyed by paying
//! ([CR 509.1c]). Each permanent that says it adds its own cost. Made with [`When::AsUsual`] for
//! "you", whom both filters are read for, by a static ability about [`Objects::This`],
//! [`Objects::AttachedTo`] or the creatures a filter accepts. Hipparion, Heat Wave.
//!
//! # `AttackCostOn`
//!
//! "These can't attack unless their controller pays this cost":
//! [`CombatCostOn`](super::Governed::CombatCostOn) of attacking alone, so the creature blocks for
//! free ([CR 508.1h]). It is paid with the other costs to attack, for each combat the creature
//! attacks in. Made with [`When::AsUsual`] for "you" by a static ability about [`Objects::This`] or
//! [`Objects::AttachedTo`]. Brainwash.
//!
//! # `BlockCostBy`
//!
//! "This turn, creatures can't block unless their controller pays {X} for each blocking creature they
//! control": [`Governed::BlockCost`] of that much generic mana, which only a resolved spell or ability
//! says, for each player. The amount is read once, as the effect begins (see CR 608.2h), and an effect
//! that began with 0 asks for no mana, though no requirement makes a creature block then either, as
//! nobody has to pay a cost to block (see CR 509.1c). The amounts of several effects add up, and the
//! cost is for creatures that arrive later too. War Cadence.
//!
//! # `CombatCostOn`
//!
//! "[Objects] can't attack or block unless its controller pays [cost]": a cost paid once for
//! each matching creature declared as an attacker (whatever it attacks, including a
//! planeswalker or battle) or as a blocker ([CR 508.1h], [CR 509.1d]). Creatures put onto the
//! battlefield attacking are not declared and pay nothing. Requirements to attack or block
//! with that creature are waived because a player cannot be forced to pay a cost to satisfy
//! them ([CR 508.1d], [CR 509.1c]). Made with [`When::AsUsual`] for "you" with
//! [`Objects::AttachedTo`], as Oppressive Rays says, or with [`Objects::This`] for "unless you
//! pay [cost]", as Qal Sisma Behemoth says.
//!
//! # `CombatCostOnBy`
//!
//! [`CombatCostOn`](super::Governed::CombatCostOn) of an amount of generic mana that is counted:
//! "This creature can't attack or block unless you pay {1} for each +1/+1 counter on it." The
//! amount is read as attackers or blockers are declared, for the permanent with the ability and
//! its controller ([CR 508.1h]: "If any of the chosen creatures require paying costs to attack,
//! ... the active player determines the total cost to attack."). While it is 0 there is nothing
//! to pay, and a requirement to attack or block holds. Only a static ability says it. Myr
//! Prototype.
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
//! "The attacking player chooses how each creature blocks each combat": the active player makes
//! every choice of the declaration of blockers in place of each defending player, one defending
//! player after another ([CR 509.1a]). The restrictions, requirements and costs to block are those
//! of [`Governed::ChooseBlocks`]: the creatures' controller pays, and may refuse to. Of this and an
//! effect that names another player, the one with the later timestamp says who chooses. Made for
//! each player with [`When::AsUsual`] by a static ability of a permanent. Invasion Plans.
//!
//! # `BlocksByRandomPiles`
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
//! # `ChooseAttackers`
//!
//! "You choose which creatures attack this turn": the named player chooses which creatures are
//! declared as attackers in place of each player the rule applies to ([CR 508.1a]): "The active
//! player chooses which creatures that they control, if any, will attack." The rest of the
//! declaration is still the active player's: what each of those creatures attacks, any optional
//! cost of attacking, and any cost to attack, which they may refuse to pay. Every restriction and
//! requirement holds for the declaration as it would for one of their own. Of two such effects,
//! the one that began last chooses. Only a resolving effect starts it, for "you", made with
//! [`When::AsUsual`]. Master Warcraft.
//!
//! # `AttacksPlayerIfAble`
//!
//! "[Objects] attacks [player] this turn if able": a requirement of each of these creatures
//! ([CR 508.1d]): "The active player checks each creature they control to see whether
//! it's affected by any requirements (effects that say a creature attacks if able, or
//! that it attacks if some condition is met)." It is obeyed only by attacking one of the
//! rule change's `players`, read for the creature's owner as "you": the player who made a
//! token is its owner ([CR 111.2]), so the copies encore makes must attack an opponent of
//! the player who activated it (Trove Tracker). [`Players::EachPlayer`] is "a player", and
//! [`Players::You`] is the player who controls the effect, whoever owns the creatures: "Target
//! creature an opponent controls attacks you this turn if able." (Alluring Siren).
//! [`Players::Target`] is the player the spell or ability targets: "target creature attacks target
//! opponent this turn if able" (Ravener). Made
//! with [`When::AsUsual`] by a resolving effect about the creatures it names. A static ability
//! says it of the creatures a filter accepts and of the controller of what its permanent is
//! attached to: "All creatures attack enchanted creature's controller each combat if able."
//!
//! # `AttacksPermanentIfAble`
//!
//! "[Objects] attacks [permanent] during its controller's next turn if able": for each pair these
//! name, a requirement that the creature attack that planeswalker or battle ([CR 508.1d]): "If the
//! number of requirements that are being obeyed is fewer than the maximum possible number of
//! requirements that could be obeyed without disobeying any restrictions, the declaration of
//! attackers is illegal." A creature that can't attack that permanent, or only by paying, can
//! attack anything or nothing. Only a resolving effect starts it, which settles both sides as it
//! resolves, so a permanent that leaves and returns is not the one to attack (see CR 400.7). Made
//! with [`When::AsUsual`] for "you". Gideon, Battle-Forged.
//!
//! # `AttacksOthersIfAble`
//!
//! "Each creature attacks each combat if able and attacks a player other than you if
//! able": two requirements of each creature a filter accepts, whoever controls it
//! ([CR 508.1d]), one obeyed by attacking and one by attacking a player other than the
//! rule's player. They are goad's requirements without the designation (see
//! [CR 701.15b]). A resolving effect starts it, with [`When::AsUsual`] for "you", and
//! the declaration of attackers finds the creatures, so one that enters later has the
//! requirements too.
//!
//! # `AttackHighestLifeOpponent`
//!
//! "This creature attacks an opponent with the most life among your opponents each combat if
//! able": one requirement of the creature with the ability ([CR 508.1d]), obeyed by attacking any
//! one of its controller's opponents whose life total no other of those opponents exceeds, so that
//! with a tie each of them will do. The controller's own life is not compared. Attacking another
//! opponent, a planeswalker or a battle obeys none of it. If no opponent with the most life can be
//! attacked, or only by paying a cost, the creature need not attack. The life totals are read as
//! attackers are declared. Made with [`When::AsUsual`] for "you" by a static ability of the
//! creature. Galactus, Devourer of Worlds.
//!
//! # `MustAttackYouOrPlaneswalkers`
//!
//! "Each opponent must attack you or a planeswalker you control with at least one creature each
//! combat if able.": one requirement of the whole declaration of each player it applies to, and
//! not of any one creature ([CR 508.1d]): "If the number of requirements that are being obeyed is
//! fewer than the maximum possible number of requirements that could be obeyed without
//! disobeying any restrictions, the declaration of attackers is illegal." One creature that
//! attacks you, or a planeswalker you control, obeys it. An attack on a battle you protect doesn't.
//! A creature that could attack you only by paying need not. Two permanents that say it make two
//! requirements, which the same creature obeys. Made with [`When::AsUsual`] for each opponent, as
//! a static ability of a permanent. Trove of Temptation.
//!
//! # `AtLeastOneAttacker`
//!
//! "Each opponent must attack with at least one creature each combat if able.": one requirement of
//! the whole declaration of each player it applies to, and not of any one creature ([CR 508.1d]).
//! Any one attacker obeys it, whichever player, planeswalker or battle that creature attacks. A
//! creature that can't attack, or only by paying, need not. Two permanents that say it ask no more
//! than one does. Made with [`When::AsUsual`] for each opponent, as a static ability of a
//! permanent. Seeker of Slaanesh.
//!
//! # `AllAttackIfAnyDoes`
//!
//! "If a creature an opponent controls attacks, all creatures that opponent controls attack if
//! able.": a requirement of each creature of a player it applies to, which asks nothing until one
//! of that player's creatures is declared as an attacker ([CR 508.1d]): "effects that say a
//! creature attacks if able, or that it attacks if some condition is met". So declaring no attacker
//! obeys it, unless another requirement makes some creature attack. A creature that can't attack,
//! or only by paying, need not. Two permanents that say it make two requirements of each creature.
//! Made with [`When::AsUsual`] for each opponent, as a static ability of a permanent. War's Toll.
//!
//! # `AllAttackIfAnyMatchingDoes`
//!
//! "If a creature with a magnet counter on it attacks, all creatures with magnet counters on them
//! attack if able.": [`Governed::AllAttackIfAnyDoes`] of the attacking player's creatures that the
//! filter accepts, which asks nothing until one of those is declared as an attacker. A creature it
//! doesn't accept may attack alone. Only the active player's creatures can attack, so the same
//! creatures of the other players are asked nothing ([CR 508.1d]). Made with [`When::AsUsual`] for
//! each player, as a static ability of a permanent. The filter reads "you" as the controller of
//! that permanent. Magnetic Web.
//!
//! # `AllAttackIfThisDoes`
//!
//! "If this creature attacks, all creatures you control attack if able.": a requirement of each
//! creature of the players it applies to, which asks nothing until the creature with the ability is
//! declared as an attacker ([CR 508.1d]): "effects that say a creature attacks if able, or that it
//! attacks if some condition is met". It is a constraint on the declaration and no trigger, so a
//! declaration without this creature is legal whoever else attacks, and one with it has as many of
//! the others as can legally attack. A creature that can't attack, or only by paying, need not.
//! Two such creatures that both attack make two requirements of each creature. What is put onto the
//! battlefield attacking was not declared and asks nothing. Made with [`When::AsUsual`] for "you",
//! as a static ability of the creature. Viashino Bey.
//!
//! # `AttacksIfOthersAttack`
//!
//! "If a creature you control attacks, this creature also attacks if able.": a requirement of these
//! creatures alone, which asks nothing until a creature is declared as an attacker
//! ([CR 508.1d]): "effects that say a creature attacks if able, or that it attacks if some
//! condition is met". So a declaration with no attacker obeys it, and so does one of this creature
//! by itself. The creature may attack another player than the others do. Of two such creatures,
//! neither has to attack while nothing does, and once one is declared the other must be too.
//! Made with [`When::AsUsual`] for "you" by a static ability of the creature, or of a permanent
//! attached to it. Ekundu Cyclops.
//!
//! # `UnlessOthers`
//!
//! "This creature can't attack unless at least two other creatures attack." and "This creature can't
//! block unless at least two other creatures block.": restrictions ([CR 508.1c], [CR 509.1b]) that
//! ask for `others` creatures beside this one in the declaration, where [`Governed::Alone`] asks for
//! one. The others may attack or block anything, and several creatures with the restriction
//! count for each other. Only the declaration itself is checked, so what is put onto the battlefield
//! attacking doesn't count and losing the others later changes nothing. The blockers of another
//! defending player don't count (see CR 802.4b). Made with [`When::AsUsual`] for "you" by a static
//! ability of the creature, or of a permanent attached to it. Orcish Conscripts.
//!
//! # `UnlessAlso`
//!
//! "This creature can't attack unless a black or green creature also attacks.", and the same of
//! blocking: restrictions ([CR 508.1c], [CR 509.1b]) that ask for another creature that `with`
//! accepts in the same declaration, whatever it attacks or blocks. A creature is no company for
//! itself, but two creatures with the restriction that `with` accepts are for each other. No
//! requirement overrides a restriction, so the most requirements that attackers can obey are counted
//! with it ([CR 508.1d]). Only the declaration is checked, so the creature stays in combat if the
//! other leaves it. `with` is read for the controller and in the words of the permanent that says
//! it. Made with [`When::AsUsual`] for "you" by a static ability of the creature, or of a permanent
//! attached to it. Scarred Puma.
//!
//! # `OnlyTheseAttack`
//!
//! "Only creatures in the pile of their choice can attack this turn.": no creature of the players
//! it is for can attack, but those that the instruction before acted on ([`Objects::Those`]). It
//! says so of the creatures that arrive later or become creatures later too, since they are in no
//! pile, and with none chosen no creature of those players can attack. Of two such effects, a
//! creature must be among those of both. It is about no other player's creatures. Made with
//! [`When::AsUsual`] by a resolved effect alone, for [`Players::ThatPlayer`] or each player whose
//! creatures were separated ([`crate::ChoiceEffect::SeparatePermanents`]). Fight or Flight.
//!
//! # `OnlyTheseBlock`
//!
//! "Only creatures in the chosen piles can block this turn.": [`Governed::OnlyTheseAttack`] of
//! blocking ([CR 509.1b]), for each player whose creatures were separated. Stand or Fall.
//!
//! # `BeBlocked`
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
//! # `AttackOrBlock`
//!
//! Attacking and blocking with these creatures, as Pacifism's "Enchanted creature can't
//! attack or block." and Blind-Spot Giant's "This creature can't attack or block unless you
//! control another Giant." say. It is a restriction on attacking ([CR 508.1c]) and on blocking
//! ([CR 509.1b]). The rules read it wherever they read [`Governed::Attack`] and
//! [`Governed::Block`], so one static ability says both, as Arrest's and Bound in Silence's
//! first sentences do. The players are the creatures' controller: "you".
//!
//! # `BeAttacked`
//!
//! "The Aetherspark can't be attacked": creatures can't be declared attacking the
//! planeswalker (see [CR 508.1c]). A creature an effect puts onto the battlefield attacking
//! may still attack it ([CR 508.4c]): "A creature that's put onto the battlefield attacking or
//! that is stated to be attacking isn't affected by requirements or restrictions that apply
//! to the declaration of attackers." One that attacks it already goes on doing so. Made with
//! [`When::Never`] for "you" as a static ability of the planeswalker, whose condition is
//! the ability's own.
//!
//! # `BeAttackedWithPlaneswalkers`
//!
//! "They can't attack you or planeswalkers you control this turn.": no creature can be declared
//! attacking the player this applies to or a planeswalker they control (see CR 508.1c). A
//! battle they protect may still be attacked, and earlier attacks go on. Started by a resolving
//! effect with [`When::Never`] for "you". Sandswirl Wanderglyph.
//!
//! # `CantAttackMatchingPlaneswalkers`
//!
//! "Creatures they control can't attack Jaces you control this turn.": no creature that the one
//! player `attackers` names controls can be declared attacking a planeswalker with this subtype that
//! the player this applies to controls (see CR 508.1c). That player, and their other planeswalkers,
//! may still be attacked. The attacking player is found once, as the effect begins, and the
//! planeswalkers are read as attackers are declared, those that arrive later among them. Started by a
//! resolving effect with [`When::Never`] for "you". Jace, Multiverse Architect.
//!
//! # `PlayerBeAttacked`
//!
//! "Until your next turn, creatures can't attack you.": no creature can be declared attacking the
//! player this applies to (see CR 508.1c). Their planeswalkers and the battles they protect may
//! still be attacked. Made with [`When::Never`] for "you". Chronomantic Escape.
//!
//! Or for each player, by a static ability whose condition names [`Players::DefendingPlayer`]:
//! "Creatures can't attack a player unless that player cast a spell or put a nontoken permanent onto
//! the battlefield during their last turn." The condition is read for each defending player as
//! attackers are declared, and keeps creatures from attacking those for whom it holds. Arboria.
//!
//! # `AttackPlayer`
//!
//! "You can't attack that player this turn.": no creature of the players it applies to can be declared
//! attacking the one player it names, who is found once, as the effect begins (see CR 508.1c). That
//! player's planeswalkers and the battles they protect may still be attacked, and other players'
//! creatures may attack them. Started by a resolving effect with [`When::Never`]. Call for Aid.
//!
//! [CR 111.2]: https://yawgatog.com/resources/magic-rules/#R1112
//! [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
//! [CR 508.1a]: https://yawgatog.com/resources/magic-rules/#R5081a
//! [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 508.4c]: https://yawgatog.com/resources/magic-rules/#R5084c
//! [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//! [CR 510.1a]: https://yawgatog.com/resources/magic-rules/#R5101a
//! [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
//! [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
//! [CR 701.15b]: https://yawgatog.com/resources/magic-rules/#R70115b
//! [CR 702.14a]: https://yawgatog.com/resources/magic-rules/#R70214a
//! [CR 702.39a]: https://yawgatog.com/resources/magic-rules/#R70239a
//! [CR 702.3b]: https://yawgatog.com/resources/magic-rules/#R7023b
//!
//! # `PlayersCreaturesAttackPermanentIfAble`
//!
//! "Creatures that player controls attack this planeswalker if able." ([CR 508.1d]): "If the
//! number of requirements that are being obeyed is fewer than the maximum possible number of
//! requirements that could be obeyed without disobeying any restrictions, the declaration of
//! attackers is illegal." A requirement of every creature the players control as attackers are
//! declared, those that arrive after the effect began among them ([CR 611.2c]). The permanent
//! is the one there as the effect begins. Only a resolving effect starts it, for the players
//! the rule names. Gideon Jura.
//!
//! # `PlayersCreaturesAttackYouIfAble`
//!
//! "During that player's next turn, creatures they control attack you if able.":
//! [`Governed::PlayersCreaturesAttackPermanentIfAble`] with the controller of the spell or ability as
//! the one to attack, found as the effect begins. Attacking a planeswalker or a battle of theirs
//! obeys none of it, and a creature that can't attack them, or only by paying, may attack anybody
//! or nobody. Only a resolving effect starts it, for the player it targets. Taunt.
//!
//! # `AttackEachOther`
//!
//! "Choose two target players. Until your next turn, each creature they control attacks the other
//! chosen player each combat if able.": [`Governed::PlayersCreaturesAttackYouIfAble`] of both players
//! the rule names, with the other of them as the one to attack. Who they are is found as the effect
//! begins, and which creatures they control as attackers are declared. If one of the two has become
//! an illegal target, the effect does nothing (see CR 608.2b). Only a resolving effect starts it, for
//! the two players of one target spec. The Brothers' War.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
//!
//! # `BlockThoughTapped`
//!
//! "Tapped creatures you control can block as though they were untapped": the creatures may be
//! declared as blockers while tapped, against the restriction of [CR 509.1a] ("The chosen
//! creatures must be untapped"). Every other restriction still holds, and blocking leaves them
//! tapped. Made with [`When::AsUsual`] for "you". Masako the Humorless.
//!
//! # `PayManaValueInstead`
//!
//! "You may pay {X} rather than pay the mana cost for [spells] you cast, where X is that spell's
//! mana value": an alternative cost ([CR 118.9]) of that much generic mana, for the spells the
//! filter accepts, cast from any zone. An {X} in the mana cost is then 0 (see CR 107.3b).
//! Kentaro, the Smiling Cat.
//!
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
//!
//! # `AttackingDoesntTap`
//!
//! "Attacking doesn't cause creatures you control to tap this combat if Johan is untapped": the
//! creatures that `creatures` accepts for the player an effect named don't tap as they are declared
//! as attackers ([CR 508.1f]), as long as the permanent `while_untapped` names is untapped then. It
//! isn't vigilance, and no creature gains an ability. Which creatures they are and whether that
//! permanent is untapped is read as attackers are declared, so a creature gained since counts, and a
//! permanent that has left the battlefield isn't untapped. Only a resolving effect makes it, bound to
//! that permanent ([`Objects::This`]), and it stays with the player who controlled the effect,
//! whoever controls the permanent later. Made with [`When::AsUsual`] for "you". Johan.
//!
//! [CR 508.1f]: https://yawgatog.com/resources/magic-rules/#R5081f

// The names that the sections link to.
#[cfg(doc)]
use super::{GOADED, Governed, Group, When};
#[cfg(doc)]
use crate::effect::{Objects, Players};
