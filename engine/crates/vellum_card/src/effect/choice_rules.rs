//! What the larger variants of [`ChoiceEffect`](super::ChoiceEffect) do, one section each, kept
//! apart from the enum so that its file stays short.
//!
//! # `OneOfBy`
//!
//! "[Player] chooses [one] or [other]": [`super::Effect::OneOf`] with another player choosing
//! which of `effects` is carried out, as the instruction is reached ([CR 608.2d]): "the player
//! announces these while applying the effect. The player can’t choose an option that’s illegal
//! or impossible". `player` is one player. The definition check allows an ability one such
//! choice, with [`super::Effect::OneOf`]. Fatespinner.
//!
//! With `villainous` it is "[player] faces a villainous choice — [one], or [other]"
//! ([CR 701.55a]), of two `effects`, and the player is offered even the one that can't be done
//! ([CR 701.55b]): "While facing a villainous choice, a player may choose an option that is
//! illegal or impossible." Damocles Base, Sword of Kang.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 701.55a]: https://yawgatog.com/resources/magic-rules/#R70155a
//! [CR 701.55b]: https://yawgatog.com/resources/magic-rules/#R70155b
//!
//! # `NoteUnnotedCreatureType`
//!
//! "Note a creature type that hasn't been noted for this Saga": the ability's controller
//! chooses a creature type ([CR 205.3m]) that no instruction of this kind has noted for the
//! ability's source, and the source remembers it for as long as it is the same object. Every
//! player learns the type. The instructions after it may read it as "that type", as a delayed
//! ability with [`crate::Trigger::of_the_chosen_type`] does. The check accepts it only in a
//! triggered ability, which keeps the noted types when its source leaves first. Long List of
//! the Ents.
//!
//! [CR 205.3m]: https://yawgatog.com/resources/magic-rules/#R2053m
//!
//! # `ModifyInChosenOrder`
//!
//! "[Player] chooses creatures they control one at a time until each has been chosen", then
//! something for each of them by its place in that order. The objects are read once, as the
//! instruction is reached ([CR 608.2c], [CR 608.2d]); they are no targets. Once every one is
//! chosen, `then` is carried out for each in turn, where it is
//! [`Objects::Those`](super::Objects::Those) and [`Amount::ChosenBefore`](super::Amount::ChosenBefore) is how many were
//! chosen before it. No player gets priority in between. The order is not kept: each
//! resolution has its own. A single creature left is taken without asking. Starlight
//! Spectacular.
//!
//! [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `OpponentAtRandom`
//!
//! "Choose an opponent at random": one opponent of the ability's controller, each as likely, whom
//! every player learns. The instructions after it name that opponent as [`Players::Chosen`](super::Players::Chosen).
//! With `not_attacked_last_combat` it is one "that this creature didn't attack during your last
//! combat": the latest combat phase of the controller's turns before the one now, whether or
//! not the ability's source attacked in it. A creature attacked a player if it was declared as
//! an attacker attacking them ([CR 508.6]), so an attack on their planeswalker doesn't count.
//! It is no target. With no such opponent nobody is chosen and nothing was done, so a
//! [`super::Condition::Did`] after it reads "if you can". Territorial Hellkite.
//!
//! [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
//!
//! # `ChooseLandOrNonlandOpponentGuesses`
//!
//! "Choose land or nonland. An opponent guesses whether the top card of your library is the
//! chosen kind. Reveal that card." The ability's controller chooses a kind as the instruction
//! is reached ([CR 608.2d]), then one opponent of their choice answers whether the top card of
//! the controller's library is of that kind, and the card is revealed ([CR 701.20a]). The
//! instruction did something when the opponent guessed right, so a [`super::Condition::Did`]
//! after it reads "if they guessed right". With an empty library no guess is right. Gollum,
//! Scheming Guide.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
//!
//! # `GuessChosenManaValue`
//!
//! "[Player] guesses whether the card's mana value is greater than `over`": `player` guesses
//! whether the card privately chosen by the preceding instruction has mana value greater than
//! `over` ([CR 202.3d], [CR 202.3e], [CR 709.4b], [CR 608.2d]). The card is not revealed. The
//! outcome carries the chosen card when `player` guessed wrong and nothing when they guessed
//! right, so a following `if_then(Condition::Did, ...)` reads "if the player guessed wrong"
//! and acts on that card as [`super::Objects::Those`]. Master of Predicaments.
//!
//! [CR 202.3d]: https://yawgatog.com/resources/magic-rules/#R2023d
//! [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 709.4b]: https://yawgatog.com/resources/magic-rules/#R7094b
//!
//! # `GuessUnused`
//!
//! "Secretly choose a number between `first` and `last` that hasn't been chosen. If you do, an
//! opponent guesses which number you chose, then you reveal the number you chose." It is the
//! first instruction of a triggered ability. The controller chooses, then which opponent guesses
//! where there are several, and no other player learns the number before the guess is made
//! ([CR 608.2d]). The guess is among the same numbers, so the last one left is guessed right. The source remembers each revealed
//! number as it remembers a mode ([`crate::ModeCount::ONE_UNCHOSEN`]), until it is a new object
//! ([CR 400.7]). With every number chosen before, it does nothing.
//!
//! The instruction did something when the guess was wrong, [`super::Amount::ThatMany`] is the
//! number guessed (0 where nobody guessed), and [`Players::ClashOpponent`](super::Players::ClashOpponent) is who guessed.
//! [`super::build::if_guessed`] reads all three. The Toymaker's Trap.
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `EachPlayerChoosesCreatureType`
//!
//! "Each player chooses a creature type. Each player returns all [cards `among` accepts] of a
//! type chosen this way from their graveyard": each player in turn order from the active
//! player chooses a creature type ([CR 608.2d], [CR 101.4]), one that another has chosen if
//! they like. The next instruction acts on every card in every graveyard that `among` accepts
//! and that has a chosen type, at once, as [`Objects::Those`](super::Objects::Those).
//! Patriarch's Bidding.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `EachPlayerSecretlyChoosesNumber`
//!
//! "Each player secretly chooses a number. Then those numbers are revealed. Each player with the
//! highest number loses that much life." Each player in turn order from the active player
//! chooses ([CR 101.4]), and no player learns another's number until every one is chosen. The
//! players with the highest number then lose the life at once. The instruction did something
//! when its controller was one of them, so a [`super::Condition::Did`] after it reads "if you
//! are one of those players". The rules let a player choose any number, zero included. Those
//! offered end at the highest life total of a player, a bound that only a player who can't lose
//! life or the game would want to pass: that much already costs anyone all of their life.
//! Menacing Ogre.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//!
//! # `EachPlayerRevealsSecretNumber`
//!
//! "Each player secretly chooses a number 0 or greater, then all players reveal those numbers
//! simultaneously and determine the highest and lowest numbers revealed this way." Each player
//! chooses in turn order from the active player ([CR 101.4]), as for
//! [`ChoiceEffect::EachPlayerSecretlyChoosesNumber`](super::ChoiceEffect::EachPlayerSecretlyChoosesNumber). The instructions after it read the highest
//! number as "that much" ([`Amount::ThatMany`](super::Amount::ThatMany)) and name players by the number they chose
//! ([`Players::WithNumber`](super::Players::WithNumber)). The numbers offered end at one more than the highest life total of
//! a player, and at 20 or more: that is higher than a number that already costs anyone all of
//! their life. It is the first instruction of its ability. Wheel of Misfortune.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//!
//! # `ChooseUnchosenCardCopy`
//!
//! "Choose a card name that hasn't been chosen from among [names]. Create a copy of the card
//! with the chosen name. You may cast the copy." The ability's controller chooses one of
//! these card names as the instruction is reached ([CR 608.2d]), of those not chosen for this
//! ability of its source before. The source remembers each for as long as it is the same
//! object, and with none left nothing happens. The copy is created outside the game
//! ([CR 707.13]): "the player uses the Oracle card reference to determine the characteristics
//! of the copy and creates the copy outside of the game." The controller may cast it for its
//! costs at once, and it ceases to exist if they don't ([CR 704.5e]). The check accepts the
//! instruction only in an activated ability. Garth One-Eye.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 704.5e]: https://yawgatog.com/resources/magic-rules/#R7045e
//! [CR 707.13]: https://yawgatog.com/resources/magic-rules/#R70713
//!
//! # `ExileOneOfOwn`
//!
//! "Exile a permanent you control or a card from your hand or graveyard": `player` chooses
//! one object as the instruction is reached ([CR 608.2d]), among the permanents they control
//! and the cards in their own hand and graveyard, as far as `zones` lists those zones, and
//! it is exiled. The ability's own source is one of them. It is no target. With nothing to
//! choose, nothing happens ([CR 609.3]). Under [`super::Stop::Times`] each pass chooses from
//! what is left. Lich's Mastery.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
//!
//! # `RevealForDestroyed`
//!
//! "For each permanent destroyed this way, its controller reveals cards from the top of their
//! library until [a `matching` card] is revealed and exiles that card. Those players put the
//! exiled cards onto the battlefield, then shuffle." It follows the instruction that destroys
//! and consumes what was destroyed, tokens included: each destroyed permanent contributes one
//! reveal sequence from the top of the library of the player who controlled it as it left.
//! An indestructible permanent or an illegal target contributes nothing. In turn order
//! ([CR 101.4]), each player exiles one distinct matching card for each of their permanents,
//! continuing past the cards already revealed. All of them enter at once, and then each player who revealed shuffles. Indomitable Creativity.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//!
//! # `SacrificeInChosenOrder`
//!
//! "Choose an order for artifacts, creatures, and lands. Each player sacrifices one
//! permanent of their choice of the first type, sacrifices two of their choice of the second
//! type, then sacrifices three of their choice of the third type": the ability's controller
//! orders the card types of `filters`, each a [`Filter::Types`](crate::Filter::Types) of one type, as the instruction is reached ([CR 608.2d]), choosing each but the last.
//! Then for the nth type, each of `players` chooses n permanents of it in turn order and all
//! are sacrificed at once ([CR 101.4]), before the next type. Rite of Ruin.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `ChooseSource`
//!
//! "Choose a source you control": the ability's controller chooses one of the sources of damage
//! that the filter accepts, among those [CR 609.7a] lists: a permanent, a spell on the stack, or an
//! object that something on the stack or an effect waiting to apply refers to, even one that
//! has left. The rest of the effect knows it as "that source": [`crate::Rewrite::MultiplyNext`] by
//! [`Objects::Those`](super::Objects::Those), and [`crate::DamageInstruction::PreventDamage`] from [`Filter::OneOf`](crate::Filter::OneOf) of
//! [`Objects::Those`](super::Objects::Those). With no such source, those do nothing. Desperate Gambit chooses it before
//! its coin is flipped.
//!
//! [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
//!
//! # `MayRevealAnyNumberFromHand`
//!
//! "You may reveal X [filter] cards in your hand": the ability's controller chooses any
//! number of matching cards in their hand (zero included) as the instruction is reached
//! ([CR 608.2d], [CR 701.20a]), and reveals them all. The outcome is the revealed cards, so
//! [`Amount::ThatMany`](super::Amount::ThatMany) counts them and [`Condition::Did`](super::Condition::Did) is true
//! when at least one card was revealed. Nightshade Assassin.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
//!
//! # `RevealHandAndTopChooseBottom`
//!
//! "Target player reveals their hand and the top card of their library. You choose a card
//! revealed this way. That player puts the chosen card on the bottom of their library":
//! `player` reveals their hand and the top card of their library ([CR 701.20a], [CR 401.2]),
//! then the ability's controller chooses one card from that combined pool ([CR 608.2d]) and
//! `player` puts it on the bottom of their library. Psychotic Episode.
//!
//! [CR 401.2]: https://yawgatog.com/resources/magic-rules/#R4012
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
//!
//! # `BalanceToFewest`
//!
//! "Each player chooses a number of lands they control equal to the number of lands controlled
//! by the player who controls the fewest, then sacrifices the rest. Players sacrifice
//! creatures and discard cards the same way": in turn order ([CR 101.4]), each player keeps
//! lands equal to the minimum and all others are sacrificed at once ([CR 701.21a]); then the
//! same for creatures; then each player chooses cards in hand to discard down to the minimum
//! and all are discarded at once ([CR 701.9a]). Restore Balance.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//! [CR 701.9a]: https://yawgatog.com/resources/magic-rules/#R7019a
//! [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
//!
//! # `AddManaCostOf`
//!
//! "Add mana equal to [permanent]'s mana cost": the ability's controller adds the mana that each
//! symbol of the mana cost of the one permanent named represents, or of what it was as it left the
//! battlefield. A generic symbol {N} adds N colorless mana, a snow symbol one colorless mana, a
//! Phyrexian symbol one of its color, and {X} none. For each hybrid symbol the player chooses a
//! half ([CR 106.8]) as the instruction is reached ([CR 608.2d]). A permanent with no mana cost
//! adds none. The outcome is the mana added. Elemental Resonance.
//!
//! [CR 106.8]: https://yawgatog.com/resources/magic-rules/#R1068
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `ChooseOneOfEach`
//!
//! "Choose a land of each basic land type": the ability's controller chooses one permanent
//! for each filter of `among` that some permanent passes, as the instruction is reached
//! ([CR 608.2d]). One permanent may be chosen for several filters, as a land with two basic
//! land types may ([CR 305.6]). The outcome is every permanent chosen, for the next
//! instruction to act on at once. Sundering Titan.
//!
//! [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `NameCardOpponentGuessesInHand`
//!
//! "Choose a card name. [Guesser] guesses whether a card with that name is in your hand. You
//! may reveal your hand. If you do and your opponent guessed wrong, draw a card." The
//! controller names a card ([CR 201.4]), `guesser` answers yes or no without seeing the hand,
//! and the controller then chooses whether to reveal it ([CR 701.20a]). The outcome is the
//! cards drawn. Liar's Pendulum.
//!
//! [CR 201.4]: https://yawgatog.com/resources/magic-rules/#R2014
//! [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
//!
//! # `ExilePiles`
//!
//! "An opponent takes one pile out of consideration": exile the top `down` cards of your
//! library in a face-down pile, then exile the top `up` cards of your library in a face-up
//! pile. An opponent chooses one of those piles. Put that pile into your graveyard. Look at the
//! cards in the other pile, then perform `then`. Neither side gets hidden previews before the
//! choice (see [CR 608.2c], [CR 608.2d]). Abstract Performance.
//!
//! [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `PhaseOutUnchosen`
//!
//! "Starting with you, each player chooses up to [keep] permanents they control. All permanents
//! other than [except] that weren't chosen this way phase out."
//! ([`build::phase_out_unchosen`]). A player may choose none ([CR 107.1c]), and each sees the
//! choices made before theirs ([CR 101.4]). An attachment goes with what it is attached to even
//! if it was chosen (see CR 702.26g). The outcome is the permanents that phased out directly.
//! Disciple of Caelus Nin.
//!
//! [`build::phase_out_unchosen`]: crate::build::phase_out_unchosen
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//! [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
//!
//! # `LookThenOffer`
//!
//! "Look at the top card of your library. If it's a [`first`] card, you may put it onto the
//! battlefield. If it's a [`second`] card, you may reveal it and put it into your hand.
//! Otherwise, you may put it into your graveyard." The card stays private until revealed
//! ([CR 701.20a]). If it left the library under the first offer ([CR 400.7]), neither later
//! offer applies. Declining the first offer leaves it eligible for the second. Bison Whistle.
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
//!
//! # `ChooseSecretly`
//!
//! "Then secretly choose Human, Merfolk, or Goblin": the ability's controller chooses one of
//! `among`, and the source remembers the value and who chose it. No other player learns it
//! until it is revealed as a cost ([`crate::CostAction::RevealChoice`]), and only the player
//! who chose it can reveal it. A later secret choice of the same object replaces it. The two
//! abilities are linked ([CR 607.2d]): "The second ability refers only to a choice made as a
//! result of the first ability."
//!
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
//!
//! # `ChooseOwnedFrom`
//!
//! "For each opponent, choose a [card `filter` accepts] that player owns exiled this way": the
//! ability's controller chooses, for each of `owners` in turn order from the active player,
//! one of the objects `from` that player owns and `filter` accepts, as the instruction is
//! reached ([CR 608.2d]). A player who owns none is passed over. These are no targets. The
//! next instruction acts on every card chosen as [`Objects::Those`](super::Objects::Those).
//! Ensign Pavel Chekov.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `CreateOneOf`
//!
//! "Create your choice of a [token], a [token], or a [token]": the ability's controller
//! chooses one of `tokens` as the instruction is reached ([CR 608.2d]), and creates one.
//! The card's text has no "choose one", so the ability is not modal ([CR 700.2]) and
//! nothing is chosen as it is activated. Transmutation Font.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
//!
//! # `ModifyOneOf`
//!
//! "[Objects] becomes your choice of a [one] or a [other]": the ability's controller
//! chooses one of `options` as the instruction is reached ([CR 608.2d]), and it modifies
//! `objects` for `duration`. The card's text has no "choose one", so the ability is not
//! modal ([CR 700.2]) and nothing is chosen as it is cast. Each option holds all of the
//! modifications, those they share too. Mercurial Transformation.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
//!
//! # `ReturnEitherFace`
//!
//! "Return [cards] to the battlefield face up or face down", under their owners' control: the
//! ability's controller chooses which way up as the instruction is reached ([CR 608.2d]), and
//! the cards return that way at once, as [`super::Effect::ReturnToBattlefield`] or as
//! [`super::FaceDownEffect::ReturnFaceDown`]. With no card left to return nothing is asked. The
//! outcome is the permanents returned. Deathmist Raptor.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `ReturnOneOf`
//!
//! "[Player] returns one of [cards] they own to the battlefield": `player` chooses one card of
//! `among` that they own, as the instruction is reached ([CR 608.2d]), and it returns under
//! their control. A card that can't be put there is not offered: an instant or sorcery card (see
//! CR 400.4a), or an Aura with nothing it could enchant (see CR 303.4g). With no card to offer
//! nothing happens. The outcome is the permanent. Dimensional Breach.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `ReturnByPermanentType`
//!
//! "For each permanent type, return up to one card of that type from your graveyard to the
//! battlefield": `player` chooses for one type after another, as the instruction is followed
//! ([CR 608.2d]), and every chosen card enters at once. A card of two types fills the first
//! it is chosen for and enters once. The outcome is every permanent put there, so the next
//! instruction counts the cards returned. Revival Experiment.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `SeparatePermanentsRandom`
//!
//! "Starting with you, each player separates all [permanents `among` accepts] they control
//! into `piles` piles. Then each player chooses one of their piles at random and sacrifices
//! those permanents": each player, in turn order from the ability's controller, puts each of
//! their permanents into one of their piles, any of which may be empty (see CR 700.3a and CR
//! 700.3d), and one who controls none is asked nothing. Then one pile of each player, every
//! one as likely, is chosen, and all of those permanents are sacrificed at once. The outcome is
//! the permanents that left the battlefield. Whims of the Fates.
//!
//! # `ChooseWithMostLife`
//!
//! "Choose an opponent with the most life among your opponents": the ability's controller
//! chooses one of these players, as the instruction is reached ([CR 608.2d]), among those of
//! them whose life total is the greatest of theirs. No other player's total matters, unlike
//! with [`Players::MostLife`](super::Players::MostLife). The one chosen is [`Players::Chosen`](super::Players::Chosen) afterwards, and one alone
//! is chosen without asking. [`super::Objects::Those`] is still what the instruction before
//! acted on. The Master, Gallifrey's End.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `SeparateObjects`
//!
//! "An opponent separates those cards into two piles. Put all cards from the pile of your
//! choice [somewhere] and the rest [elsewhere]": `separator` puts each of `objects`, cards in
//! a zone every player sees, into one of the piles, either of which may be empty (see CR
//! 700.3a and CR 700.3d). `chooser` picks one pile to move to `chosen_zone`, under their
//! control if `chosen_under_chooser`, and the rest move to `other_zone` under their owners'
//! control. With no card nothing is asked. The outcome is the cards of the pile chosen.
//! Boneyard Parley.
//!
//! # `ChooseLandOrNonlandRevealUntil`
//!
//! "Choose land or nonland. Reveal cards from the top of your library until you reveal a card
//! of the chosen kind. Put that card into your hand and the rest on the bottom of your library
//! in a random order." The ability's controller chooses the kind as the instruction is reached
//! ([CR 608.2d]). With no card of that kind the whole library is revealed and goes back.
//! Abundant Harvest.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `ChooseColors`
//!
//! "The color or colors of your choice": the ability's controller chooses one or more of the
//! five colors ([CR 105.1]) as the instruction is reached ([CR 608.2d]), and a
//! [`Modification::Chosen`](crate::Modification::Chosen) of a color after it in the same resolution reads them all.
//! Scuttlemutt.
//!
//! [CR 105.1]: https://yawgatog.com/resources/magic-rules/#R1051
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `KeepInGraveyardExileRest`
//!
//! "Each opponent chooses two cards in their graveyard and exiles the rest": each of
//! `players`, in turn order from the active player ([CR 101.4]), chooses `keep` cards in
//! their own graveyard, and then every other card in those graveyards is exiled at once. A
//! player with `keep` cards or fewer keeps them all and is asked nothing. These are no
//! targets. Watchers of the Dead.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//!
//! # `SacrificeByFilters`
//!
//! "Each opponent sacrifices an artifact creature and a nonartifact creature of their
//! choice": each of `players`, in turn order ([CR 101.4]), chooses one distinct permanent
//! they control for each of `filters` that one is left for, and then every chosen permanent
//! is sacrificed in one event ([CR 701.21a]). A player with nothing for one filter still
//! sacrifices for the others. Perilous Predicament.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//! [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
//!
//! # `PayItsManaCostOrSacrifice`
//!
//! "Each player sacrifices the one of these they control unless they pay its mana cost": in turn
//! order, each of `players` who controls a permanent `among` accepts chooses one of them if
//! there are several, then pays its mana cost or doesn't, and once everybody has decided, the
//! permanents not paid for are sacrificed at once ([CR 101.4]). The cost has its colors, and an
//! {X} in it is 0. One with no mana cost can't be paid for ([CR 118.6]), and {0} can. Tariff.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//! [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
//!
//! # `DealDividedDamage`
//!
//! "That creature deals damage equal to its power divided as its controller chooses among
//! any number of those Wolves": `from` deals `amount` damage, divided among the permanents
//! of `among`, as `chooser` says when the instruction is followed (see [CR 608.2d]). Nothing
//! is targeted, so this is no division made as the ability is put on the stack. Each of
//! `among` may be given none, and all of the damage is dealt at once. With one permanent
//! there, or no damage, nobody is asked. Master of the Wild Hunt.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `DealDamageToCreatureOrPlayer`
//!
//! "This deals [amount] damage to a creature or player" without targeting: as the instruction
//! resolves, its controller chooses any creature on the battlefield or any player
//! (see [CR 608.2d]), and the resolving source deals that much damage to them
//! (see [CR 120.3]). Comet, Stellar Pup.
//!
//! [CR 120.3]: https://yawgatog.com/resources/magic-rules/#R1203
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `EachPlayerChoosesOneOfEach`
//!
//! "Each player chooses one object they have in that zone for each of these filters": each
//! of `players`, in turn order from the active player, chooses for each filter of `among`
//! one of their own objects in `zone` that passes it, the permanents they control or the
//! cards in their hand (see CR 101.4 and CR 608.2d). One object may be chosen for several
//! filters (see CR 305.6 and CR 105.3's colors). Nothing moves until all have chosen: the
//! outcome is everything chosen, for the next instruction to act on at once. Global Ruin,
//! Planar Overlay and Noxious Vapors.
//!
//! # `SeparateEachChosenByOpponent`
//!
//! "Each player separates the matching permanents they control into two piles. For each
//! player, one of their piles is chosen by one of their opponents of their choice", then
//! "destroy all of them in the chosen piles. Tap all of them in the other piles". Every
//! player makes their piles first, in turn order from the active player, and either pile may
//! be empty (see CR 700.3a and CR 700.3d). Then each in turn picks an opponent, who chooses
//! one of the two. The chosen permanents are destroyed at once and then the others tapped, so
//! a chosen permanent that can't be destroyed is not tapped either. The outcome is the
//! permanents destroyed. Bend or Break.
//!
//! # `FlipUntilLossOrStop`
//!
//! "Flip a coin until you lose a flip or choose to stop flipping. If you lose a flip, this has
//! no effect. If you win one or more flips, [do this]. If you win two or more, [this]. If you
//! win three or more, [this]." The controller chooses after each flip won whether to go on
//! ([CR 705.2]). After a lost flip nothing is done. Otherwise each of `rewards` is done whose
//! place, counted from one, is at most the flips won. Fiery Gambit.
//!
//! [CR 705.2]: https://yawgatog.com/resources/magic-rules/#R7052
//!
//! # `BidLifeBetween`
//!
//! "You and target spell's controller bid life. You start the bidding with a bid of 1. In
//! turn order, each player may top the high bid. The bidding ends if the high bid stands":
//! the ability's controller bids `opening`, which is no choice, and then the players of
//! `bidders` answer in turn order, each topping the high bid or passing, until the turn comes
//! back to the high bidder. With no other bidder, as where the targeted spell is the
//! controller's own, the controller's bid stands. The high bidder and the high bid are read
//! as after [`ChoiceEffect::BidLife`](super::ChoiceEffect::BidLife). Mages' Contest, Illicit Auction.
//!
//! # `RedistributeLifeTotals`
//!
//! "Redistribute any number of players' life totals": as the instruction is reached
//! ([CR 608.2d]), the ability's controller chooses for each player whose life total that
//! player gets, each total going to one player, and then every total changes at once. A
//! player who keeps their own is not one of the players redistributed among. Reverse the
//! Sands.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `ExchangeChosenControl`
//!
//! "Choose any number of creatures target player controls. Choose the same number of
//! creatures another target player controls. Those players exchange control of those
//! creatures" ([`build::exchange_chosen_control`](crate::build::exchange_chosen_control)). `between` names the two players, and
//! the ability's controller makes both choices as it resolves (see CR 608.2d). With fewer
//! than two players left to it, nothing happens. Cultural Exchange.
//!
//! [`build::exchange_chosen_control`]: crate::build::exchange_chosen_control
//!
//! # `EachMayChoosePermanent`
//!
//! "Starting with you, each player may choose a [matching] permanent" for the following
//! effect ([CR 101.4], [CR 608.2d]). Players choose in turn order against the same game, may
//! decline, and may choose a permanent already chosen by another player. The outcome is the
//! union of all chosen permanents. Druid of Purification.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `PlaceSticker`
//!
//! "You may put a sticker on a nonland permanent you own" ([CR 123.3]): "that player chooses a
//! sticker that is not currently on any objects they own from among the stickers they have
//! access to and puts it on that object." `player` may choose one of the objects `on` names that
//! they own (see CR 123.3b), then a sticker that `spec` allows and whose ticket cost they can
//! pay, and pays it, as many times as `spec` says. Nothing is targeted. A player with no sheets
//! or nothing legal to place is asked nothing.
//!
//! Then `then` runs, with the stickered objects as the ones acted on and the number of stickers
//! placed as "that many": none and zero if nothing was placed.
//!
//! [CR 123.3]: https://yawgatog.com/resources/magic-rules/#R1233
//!
//! # `WithOpponent`
//!
//! "Choose an opponent. [`then`](crate::then)", for this sequence only: the ability's controller chooses
//! one of `eligible` as the instruction is reached ([CR 608.2d]), and `then` names that
//! player as [`Players::Chosen`](super::Players::Chosen). A later instruction of this kind asks again, and the
//! choice made before it is forgotten when `then` ends. With nobody eligible, `then` is not
//! carried out. Boreas Charger, Infernal Offering.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//!
//! # `EachTakesFromRight`
//!
//! "Each player gains control of a [filter] permanent of your choice controlled by the player
//! to their right" ([`build::each_takes_from_right`](crate::build::each_takes_from_right)). The ability's controller makes every
//! choice as it resolves, then all the permanents change control at once and indefinitely.
//! "Right" is about the seats, not the turn order. A player whose neighbour has no such
//! permanent gains nothing. The outcome is the permanents that changed control. Inniaz, the
//! Gale Force.
//!
//! [`build::each_takes_from_right`]: crate::build::each_takes_from_right
//!
//! # `SecretNumbersKept`
//!
//! "Each player hides at least one item, then all players reveal them simultaneously. Each
//! player loses life equal to the number of items they revealed. The player who revealed the
//! fewest items then loses half their life, rounded up." Each of `players` chooses a number
//! of at least `least` in secret, in turn order from the active player ([CR 101.4]), and no
//! one learns a number until all are chosen. The numbers are then revealed together, each of
//! them loses that much life at once, and then each of them tied for the fewest loses half
//! their life, rounded up. `players` is each player. Goblin Game.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//!
//! # `ClaimFromNext`
//!
//! "Each player chooses one of these controlled by the next player in that direction, then
//! each gains control of the one they chose" ([`build::claim_from_next`](crate::build::claim_from_next)): to the left if
//! `left`, else to the right, with the choices made in that direction from you. The outcome
//! is the permanents that changed control. Order of Succession.
//!
//! [`build::claim_from_next`]: crate::build::claim_from_next
//!
//! # `ChooseAcrossPlayers`
//!
//! "Each player may tap any number of untapped white creatures they control. For each
//! creature tapped this way, that player chooses up to two Plains." Each of `players` in turn
//! order taps any number of their untapped permanents that `tap` accepts, and then chooses
//! up to `each` permanents for each one tapped, among every player's permanents that `among`
//! accepts. Each choice is known to those after. The outcome is every permanent chosen by
//! anyone, as [`Objects::Those`](super::Objects::Those) to the next instruction. Raiding Party.
