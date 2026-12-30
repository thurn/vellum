//! The full rules of the attacking variants of [`Governed`], one section for each
//! variant. The module holds no code.
//!
//! # `Attack`
//!
//! Attacking, as "This creature can't attack." says.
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
//! Its owner or their planeswalkers.
//!
//! Attacking their owner or a planeswalker their owner controls with these creatures, as Xantcha,
//! Sleeper Agent's "can't attack its owner or planeswalkers its owner controls" says
//! ([CR 508.1c]). A battle that player protects can still be attacked. The owner of a token is the
//! player who created it, whoever controls it (see CR 111.2). Made with [`When::Never`] for "you",
//! of [`Objects::This`].
//!
//! # `AttackYouOrYourPlaneswalkers`
//!
//! Attacking "you" or your planeswalkers.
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
//! Attacking "you" or any permanent you control.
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
//! Attacking opponents among these players, or their planeswalkers, with these creatures.
//!
//! Attacking some players or a planeswalker they control with these creatures: "If one or more
//! opponents had the highest result, this creature can't attack those players or planeswalkers they
//! control this combat." Only a resolved effect says it, with [`When::Never`]. Who the players are
//! is settled as it resolves, and only the opponents of its controller among them are barred, so a
//! player tied with them for the highest result bars nobody by being its controller. As with
//! [`Governed::AttackYouOrYourPlaneswalkers`], a battle that a barred player protects can still be
//! attacked. Chaos Dragon.
//!
//! # `AttackDespiteDefender`
//!
//! "Can attack as though it didn't have defender".
//!
//! The creatures `Objects` names can attack as though they didn't have defender (see
//! [CR 702.3b]). Made with [`When::AsUsual`]. Drowsing Tyrannodon (with a condition), Wall
//! of One Thousand Cuts (this turn), High Alert, Assault Formation.
//!
//! # `AttackAsThoughHasty`
//!
//! "These creatures can attack [those players and their planeswalkers] as though they had haste".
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
//! Ignore defender only against those players.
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
//! "[Objects] are goaded", for now.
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
//! "[Creatures] can only attack alone."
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
//! "No more than [n] creatures can attack each combat."
//!
//! "No more than [n] creatures can attack each combat", and the same of blocking: a
//! restriction on the declaration as a whole ([CR 508.1c], [CR 509.1b]), at most
//! `attackers` attackers and at most `blockers` blockers where each is given. Made with
//! [`When::AsUsual`] for each player.
//!
//! # `AttackLimitAgainst`
//!
//! Limit creatures attacking these players.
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
//! # `AttackNearest`
//!
//! Attack only the nearest remaining opponent in this direction or their planeswalkers.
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
//! "[Objects] attacks [player] if able."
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
//! The first objects must attack the second if able.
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
//! This attacks an opponent with the most life if able.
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
//! Each affected player must attack the source's controller or a planeswalker they control with at
//! least one creature each combat if able.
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
//! The affected player must attack with at least one creature if able.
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
//! If one creature attacks, all do if able.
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
//! If one of these attacks, all of them do if able.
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
//! "If this creature attacks, all creatures these players control attack if able".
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
//! "If a creature you control attacks, [these] also attack if able".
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
//! "[Creatures] can't attack unless at least [others] other creatures attack", and the same of
//! blocking.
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
//! "[Creatures] can't attack or block unless a matching creature also does."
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
//! "Only those creatures can attack this turn."
//!
//! "Only creatures in the pile of their choice can attack this turn.": no creature of the players
//! it is for can attack, but those that the instruction before acted on ([`Objects::Those`]). It
//! says so of the creatures that arrive later or become creatures later too, since they are in no
//! pile, and with none chosen no creature of those players can attack. Of two such effects, a
//! creature must be among those of both. It is about no other player's creatures. Made with
//! [`When::AsUsual`] by a resolved effect alone, for [`Players::ThatPlayer`] or each player whose
//! creatures were separated ([`crate::ChoiceEffect::SeparatePermanents`]). Fight or Flight.
//!
//! # `AttackOrBlock`
//!
//! "This creature can't attack or block."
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
//! "The Aetherspark can't be attacked."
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
//! "Creatures can't attack Jaces."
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
//! "Creatures can't attack you", or "a player" of whom a condition holds.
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
//! The players' creatures attack this permanent if able ().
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
//! The players' creatures attack you if able ().
//!
//! "During that player's next turn, creatures they control attack you if able.":
//! [`Governed::PlayersCreaturesAttackPermanentIfAble`] with the controller of the spell or ability as
//! the one to attack, found as the effect begins. Attacking a planeswalker or a battle of theirs
//! obeys none of it, and a creature that can't attack them, or only by paying, may attack anybody
//! or nobody. Only a resolving effect starts it, for the player it targets. Taunt.
//!
//! # `AttackEachOther`
//!
//! The creatures of each of these two players attack the other one each combat if able ().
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
//! # `AttackingDoesntTap`
//!
//! "Attacking doesn't cause creatures you control to tap this combat if Johan is untapped."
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
//!
//! # `AttackYou`
//!
//! Attacking "you" (not your planeswalkers) with these creatures (see CR 508.1c). Of
//! [`Players::ThatPlayer`] it is what a resolved effect says of "creatures they control".
//!
//! # `UnlessGreaterPower`
//!
//! "[Creatures] can't attack/block unless a creature with greater power also does" (see CR 508.1c,
//! 509.1b).

// The names that the sections link to.
#[cfg(doc)]
use super::{GOADED, Governed, Group, When};
#[cfg(doc)]
use crate::effect::{Objects, Players};
