# Bug history

Rules engine and multiplayer link bugs identified and fixed, kept to understand
how to mitigate similar classes of bugs in future (e.g. via the type system).
AI, UI and tooling bugs do not belong here. Each entry gives a short description
of the bug, how a similar bug could be prevented, and the fixing commit when it
was not found and fixed in the same session. Newest first.

- **A creature turned face up by Illusionary Mask never asked for its form.**
  Aquamorph Entity, cast face down with the Mask, became a 5/1 as it attacked,
  assigned or was dealt combat damage, or was damaged by a spell, and its
  controller was not asked to choose 5/1 or 1/5. A choice can stop the game only
  in a run that records its answers, and declarations, damage divisions, combat
  damage steps and resolutions did not run that way for this choice, so it took
  the first form. They now do while a face-down permanent whose card asks
  something is on the battlefield. Guard: the tests in
  `forms_turned_face_up.rs`. No type stops a new way of using a permanent from
  running where it can't ask.

- **Damage from several sources was several life losses.** Rakdos Charm's third
  mode with two creatures put two +1/+1 counters on Vampire Scrivener. Each
  source's noncombat damage was matched as a life loss of its own, though the
  damage was dealt at once. One instruction's damage is now one life loss for
  each player. Guard: the scenario "each creature's damage is one life loss for
  its controller" on Rakdos Charm; no type stops a new way of dealing damage
  from matching each source's life loss by itself.

- **A double-faced permanent that became a copy forgot which of its own faces
  was up.** A transformed Werewolf that was a copy of a creature until end of
  turn stopped counting as a transformed permanent, a double-faced card that
  copied a single-faced one could not transform, and a token that became a copy
  with no duration was double-faced only if what it copied was (see CR 701.27d
  and CR 701.27h). Each place compared or read the face that the copy shows.
  They now ask `State::own_card` and `State::own_face`, and a token remembers
  its own card under every later copy effect. Guard: the tests in
  `activated_and_transformed.rs`, which turn cards and tokens over before and
  during a copy effect. No type tells a shown face from the permanent's own.

- **A disturb spell was judged as mana value 0.** With Brisela out, no opponent
  could cast Galedrifter (mana value 4) for its disturb cost, because "mana
  value 3 or less" was read from the back face, which has no mana cost. Only
  some comparisons read the front face's mana value. Every mana value in a cast
  limit's filter now does. Guard: the scenario "Brisela allows a disturb spell
  whose front face has mana value 4" in her card file.

- **A source that an effect had renamed got its printed name back once it
  left.** With Tenth District Hero turned into Mileva, the Stalwart and gone
  before the damage of its Sunfire Torch ability resolved, protection from a
  card name still compared "Tenth District Hero" (see CR 608.2h). What is
  remembered of a departed permanent held only its copiable values, and a name
  set by an effect is not one. Its last-known row now keeps the changed name
  apart from those values, so a copy still has the printed name. Guard:
  `a_departed_source_keeps_the_name_an_effect_set` in `vellum_rules_tests`.
  [Fix](https://github.com/thurn/vellum/commit/d6d2efa1a63e0bb3150936d505ed882cb744dd1b).

- **Erg Raiders dealt damage after leaving the turn it arrived.** Returned to
  its owner's hand in response to its end step ability, it still dealt 2 damage
  to its controller, though it had come under their control that turn (see CR
  608.2h). The mark of that ends as the permanent leaves, and its last-known row
  did not keep it, so the condition answered no. The row now keeps it. Guard:
  the scenarios "Erg Raiders that left the turn it arrived deals no damage" and
  "Erg Raiders that arrived earlier and left still deals damage" in its card
  file.

- **Mindreaver's counter was never offered.** It exiled the cards without
  linking them to itself, and a target filter could not compare a spell's name
  with the names of the cards exiled with the ability's source. Dark Impostor,
  Patchwork Crawler, The Kenriths' Royal Funeral, Nyla and Ashiok, Nightmare
  Weaver's last ability also exiled without linking. Guard: the test
  `a_card_that_reads_its_exiled_cards_links_what_it_exiles`, which passes over a
  card that links any of its exiles, and the scenarios beside it.

- **Rakdos Charm's creatures dealt their damage one at a time.** Vampire
  Angelheart Vial triggered once for each creature instead of once, because the
  card dealt the damage inside a "for each creature" instruction. The Akroan
  War's third chapter did the same. Guard: the card definition check refuses a
  "for each object" whose whole instruction is that object dealing damage.

- With Panharmonicon out, an ability that triggers when a card leaves your
  graveyard triggered once, not twice, when that card left for the battlefield,
  as Thran Vigil does when Reanimate returns a creature card. These abilities
  are matched before the card moves and were told nothing of what caused them.
  They are now told which cards are about to enter, and an effect that asks
  reads each as it would exist there. Guard: a scenario in Thran Vigil's file,
  for an ability that triggers on a batch of cards, and one in Syr Konrad's, for
  an ability that triggers on each card.

- **Avenge stayed cheaper for good after the attacker left the game.** "This
  spell costs {2} less to cast if a player attacked you during their last turn."
  The game kept what a departed player did during their last turn, since no turn
  of theirs ever replaced it. It is now forgotten when their next turn would
  have begun (see CR 800.4i). Guard: the scenario "once that turn would have
  begun the attacker no longer counts".

- **The card Daredevil, Fearless Fighter exiles could not be played.** "Exile
  the top card of your library. Daredevil deals damage to you equal to that
  card's mana value. You may play it this turn." The damage step named no
  object, so "it" in the next sentence was nothing and the permission covered no
  card. Damage to players now leaves "that card" as the instruction before it
  named it. Guard: the card's scenario "the card it exiles as it attacks can be
  cast after its damage".

- **An ability read nothing useful from a permanent that phased out in
  response.** Spikeshot Elder with Bonesplitter dealt 1 damage instead of 3 when
  Reality Ripple phased it out with its ability on the stack, Abyssal Hunter
  dealt no damage, Hamletback Goliath counted a phased-out creature without
  Glorious Anthem, and Merfolk Branchwalker did not explore. A phased-out
  permanent keeps its incarnation, so the interpreter took it to be still there,
  and nothing kept its last known information. The rules now keep it as a
  permanent phases out, with the same code as when one leaves the battlefield,
  and drop it as the permanent phases in. The interpreter asks
  `State::is_present`, which is false for a phased-out permanent, before it
  reads an ability's source or what it triggered on. Guard: four scenarios in
  `library/phasing_out.rs`, and the test
  `what_is_kept_of_a_phased_out_permanent_goes_as_it_phases_in`. No check stops
  code from asking `State::is_current` instead, because that is right for some
  effects, such as those that phase a permanent in.

- **Unpredictable Cyclone ignored the draws made in place of a cycling draw.**
  With Thought Reflection doubling a cycling draw, or Plagiarize taking it, the
  player drew cards as usual. The instructions that replace a draw did not keep
  which ability had caused it. They now carry the cycling draw to the draws they
  make. Guard: the scenarios in `Unpredictable Cyclone`'s file. Found by XMage's
  tests.

- **The Ozolith lost its counters on a creature that can't have them.** Moving
  them onto Tatterkite removed them and put none (see CR 122.5). The card put a
  copy of the counters and then removed them all, instead of using the move in
  the card vocabulary. Guard: the scenario in `The Ozolith`'s file. Found by
  XMage's tests.

- **Fangs of Kalonia doubled counters where it put none.** With Vorinclex,
  Monstrous Raider keeping a creature from getting the +1/+1 counter, Fangs
  still doubled that creature's counters, because its definition doubled
  everything it targeted instead of what got a counter. Guard: the scenario
  "Fangs of Kalonia doubles nothing on a creature Vorinclex keeps from getting a
  counter", from XMage's tests. No check tells "it" from "what got a counter" in
  a definition, but the card's rendered text now says which it means.

- **A trampler assigned 1 damage to a blocker that needed none.** An
  indestructible blocker that already had lethal damage marked on it, such as
  Darksteel Gargoyle after first strike damage, still took 1 of the trampler's
  damage, so the defending player lost 1 life too little. The lethal amount was
  floored at 1, against CR 702.19b. It is now zero once that much is marked.
  Guard: the scenario "a trampler owes no damage to an indestructible blocker
  already dealt lethal damage". Found by XMage's damage tests.

- **A Clone of Kilnmouth Dragon entered without amplify.** Its controller held a
  Dragon card and was never asked to reveal it, so the copy entered as a 5/5.
  Amplify asks for cards that share a creature type with the entering permanent,
  and the engine compared them with the Clone card, which is a Shapeshifter,
  instead of with what it was entering as. It now reads the copied creature
  types (CR 707.5). No type stops this: a filter reads the object in a slot,
  which does not show a chosen copy until it arrives. Guard: the scenario "A
  Clone of Kilnmouth Dragon is amplified by a Dragon card revealed".

- **Wild Pair did not search for a creature that had already died.** A Stonecoil
  Serpent cast with X as 0 dies before the ability resolves, and both halves of
  "if you cast it from your hand", the zone it was cast from and who owns it,
  read only a creature still on the battlefield. Guard: the card's scenario
  "Wild Pair searches for a creature that has already died". No general guard:
  each condition about the triggering object needs its own last-known reading.

- **A state trigger missed a state that held only during a resolution.** Synod
  Centurion survived when Cloudshift exiled and returned its controller's only
  other artifact. State triggers were matched only as state-based actions were
  checked, when the artifact was back, but they trigger "as soon as the game
  state matches the condition" (see CR 603.8). They are now matched after each
  instruction of a resolution too. Guard: the scenario in Synod Centurion's file
  and `a_resolving_state_trigger_does_not_trigger_itself_again` in
  `vellum_rules_tests`.

- **Mind Extraction discarded nothing.** Its discard names the cards that share
  a color with the sacrificed creature, and `Filter::compares_with_paid` did not
  list `SharesColorWithObjects`, so the engine never recorded what the cost took
  and no card matched. Guard: the test
  `every_reference_to_what_a_cost_took_is_counted`, which found it, and the
  card's scenario.

- **A shield against a spell's damage was lost when the spell left the stack.**
  Dromoka's Command targeted a Deflecting Palm to prevent all damage it would
  deal, and the Palm still dealt 3 to the Command's controller when an attacker
  was later prevented. The shield was an effect on the spell object, and those
  end when the object changes zones. A shield against an instant or sorcery is
  now on the player who made it and names the spell as its source. Guard: the
  scenario "Dromoka's Command prevents the damage a resolved Deflecting Palm
  deals later" in `vellum_cards`.

- With Pir, Imaginative Rascal and Doubling Season, a planeswalker's +1 cost put
  two loyalty counters on it instead of four. Doubling Season asks for counters
  an effect puts, and the engine kept treating them as a cost's after Pir had
  replaced them, though then they are a replacement effect's too (see CR
  614.16). A replacement that changes the number now marks them as put by an
  effect. Guard: the scenarios of Doubling Season with Pir.

- A game could not be set up with a sticker sheet whose ability lets its card be
  cast from a graveyard: the check of granted abilities did not list the new
  kind among those the engine reads. Guard: that check itself, which refuses
  such a table, and the tests in `sticker_abilities` that build one.

- Vedalken Outlander, which has protection from red, survived blocking Malignus,
  whose damage can't be prevented (see CR 615.12). The check for "this can't be
  prevented" read the rule's source, the permanent with the ability, as a filter
  that cannot name it, so Malignus and Excruciator were both preventable. The
  check now compares the dealer with that permanent. Guard: the scenario
  "Malignus's damage kills a blocker with protection from red".

- `Worms of the Earth` asked each player "do you want to?" and then, after a
  yes, which of the two things to do. It now asks one question, the choice with
  declining among its answers. Guard: the test
  `every_decision_says_a_prompt_its_shape_and_part_allow` fails on a yes/no
  question followed directly by a choice. No type stops the class: any
  instruction that offers an action can hold one that begins with a choice.

- `Yixlid Jailer` entering while `Filth` was in a graveyard crashed a debug
  build with "derived read while dirty". To order the two effects, the layers
  ask whether the card in the graveyard lost its abilities, and that read the
  Jailer's controller from results not stored yet. It now reads the results so
  far. Guard: the Jailer's scenario "a Filth that loses its abilities grants no
  swampwalk". The assertion itself is what finds this class.

- A `Metallic Mimic` that chose Warrior got no counter from
  `Bramblewood Paragon`. The type chosen as a permanent enters waited outside
  the state until it arrived, so the effects that look at the permanent as it
  would exist there did not see it (see CR 614.12). The entry now carries the
  type. Guard: the Mimic's scenario "a Warrior Metallic Mimic gets a counter
  from a Warrior lord". No type stops another chosen value, such as a color,
  from being left out of that preview.

- `Codsworth, Handy Helper` attached a `Lion Sash` that `Darksteel Mutation` had
  enchanted, so the Mutation fell off and the Sash stayed attached. An Equipment
  that is a creature can't equip without reconfigure, and the check read
  reconfigure from the printed card even after an effect removed the creature's
  abilities. Guard: the scenario in `Darksteel Mutation`'s file. Found by
  XMage's attachment tests.

- A token copy of a targeted creature card in a graveyard was never created, so
  Feldon of the Third Path's ability paid its cost and did nothing. The copy
  collected a targeted card only when it was in exile. It now takes one in a
  graveyard too. Guard: Feldon's scenario "Feldon's token copy of a creature
  card in a graveyard can attack at once". No type stops this: a target's zone
  is known only as the game runs. Found by replaying XMage's copy tests.

- A creature card cast face down while an ability resolved (Illusionary Mask)
  was never offered with an additional cost that a permanent gives creature
  spells, such as the offspring of Zinnia, Valley's Voice, because that offer
  listed its casts apart from every other cast. It now lists them through
  `given_conspire::push` as the others do. Guard: the rules-library scenario "a
  card cast face down during a resolution can be kicked with sticker kicker".

- A spell that opened an Attraction and then asked a question, as
  `Command Performance` does when it places a sticker, broke the invariant "a
  known card in an Attraction deck". The paused resolution keeps what it showed
  known in the committed state, where the opened card is still in the deck. That
  card now stays known while the resolution is paused, and determinization keeps
  it in place, so every dealt state reaches the same question. Guard: the test
  `a_question_after_an_opening_keeps_the_opened_attraction_known`. No type stops
  the class: a paused state holds what was seen apart from where the card is.

- A card that sacrificed its own Aura and then named "that creature's
  controller" would have been accepted and done nothing, because the engine can
  find a permanent that the Aura was attached to only if that permanent left
  too. The check of card definitions had been relaxed for Orcish Mine, which
  destroys the enchanted land and keeps its Aura, and the relaxation also let in
  the opposite order. It now requires that the source is still there. No card
  was affected. Guard:
  `what_a_moved_object_was_is_refused_where_it_is_not_kept`.

- `_____ Balls of Fire` returned to hand with its trigger on the stack dealt no
  damage, though its ruling counts the o's its stickers had when it was last on
  the battlefield. Only the live sticker rows were counted, and a sticker is
  released as its object enters a hidden zone. A departing stickered source now
  keeps its stickers beside its last-known row (see CR 608.2h). Guard: the
  card's scenario "returned to hand, it deals damage for the o's it last had".
  No type says which of a source's facts an amount still reads once it has left.

- A checkpoint of a Commander game (the board as a turn began, which a game is
  rebuilt from) lost each commander's cast count and combat damage, and could
  not be rebuilt at all once a commander had left the command zone. The
  checkpoint recorded no commander state and looked for every card in a library.
  Guard:
  `a_commander_off_the_command_zone_keeps_its_casts_and_damage_after_recovery`
  in `vellum_session_tests`.

- A game with an Attraction deck whose save no longer replayed was rebuilt from
  the board as a turn began, although that board holds neither the printing of
  an opened Attraction, nor the junkyard, nor the order of the deck. The rebuilt
  game could light up other numbers than the printed ones. `State::off_board`
  now names the deck, so such a save is refused. Guard: the test
  `no_turns_board_claims_to_hold_an_attraction_deck`. No type can tell which
  state a checkpoint leaves out.

- A legendary creature that had exploit from Colonel Autumn and sacrificed
  itself gave two +1/+1 counters for one exploit. The creature's own exploit
  triggers were looked up on the card that had the exploit ability, which for a
  granted one is the granter, so Autumn's trigger was queued once as the
  exploiter's own and once as a permanent watching. The lookup now reads the
  exploiting creature's card before the sacrifice. Guard: the scenario "Colonel
  Autumn triggers once when a creature exploits itself". No type stops the
  class: an ability's card and its source's card are both `L::Card`.

- A stickered "Eldrazi Bear" that had left was compared as "Bear", a stickered
  card cast from a graveyard was stopped by its printed name and not by its real
  one, and a creature with Spy Kit had the names of creature cards without a
  later sticker's word. Each read a name from copiable values, which hold no
  sticker's words and no name an effect set. Last-known rows, departed spells
  and the record of spells cast now keep the changed names, and a spell being
  cast adds its stickers' words. Guard: the departed, cast and all-names tests
  in `vellum_rules_tests`' `sticker_names`. No type stops a new comparison from
  reading `Copiable::names`.

- When a spell returned a creature to its owner's hand and then had it endure,
  the creature's controller got the Spirit token and the spell's caster got one
  too. The returned target was counted twice: once as a target the effect had
  moved, and again as a departed source or triggering object, which has no saved
  controller and so fell back to the caster. A target is now counted only the
  first way. Guard: `a_target_the_spell_moved_first_makes_its_controllers_token`
  in `vellum_rules_tests`, which already existed and found it.

- Abyssal Hunter, returned to hand while its ability waited, dealt no damage. An
  instruction that names "this creature" as the source of damage found no
  permanent and had no departed source to fall back on, so every card using
  `DealDamageFrom` with `this()` was affected (CR 608.2h). The source is now
  read as it last existed. Guard: the `departing` comparison in the exhaustive
  card tests, which found it, and Abyssal Hunter's hand-written scenario.

- A game stopped on "last-known information of a current object that is phased
  in" after a mana ability whose cost tapped or sacrificed permanents while its
  source stayed on the battlefield, such as a creature tapping itself, in a game
  where something listens for mana taps or marks mana. The ability kept a row of
  its source before the cost was paid and never dropped it. It now does once the
  cost is paid. Guard: the engine's check of last-known rows, which found it,
  and `an_outlet_that_stays_keeps_no_last_known_row` in `vellum_rules_tests`.

- The payment reference check reported that a cost could not be paid where an
  effect stopped artifacts' activated abilities and Urza could tap one of those
  artifacts. The reference left a permanent whose mana abilities were stopped
  off its board, so nothing else could tap or sacrifice it either. It now stays
  on the board with no abilities of its own. Guard:
  `an_outlet_taps_an_artifact_whose_own_mana_ability_is_stopped` in
  `vellum_rules_tests`.

- A creature given banding did not act as a bander in a game where no card
  printed it: the attacking player still divided the damage of an attacker it
  blocked. The capability that turns banding on was set from printed keywords
  only. Banding, delve, convoke and improvise are now declared where grants are
  read too. Guard: `a_granted_keyword_has_the_capabilities_of_a_printed_one` in
  `vellum_kernel`, which compares the two for every keyword.

- A creature that may enter as a copy, returned from `Tawnos's Coffin` with
  three or more kinds of counter, got only two of them, whether or not it copied
  anything. The kinds past what an entry holds wait in the sink with those of a
  copy choice, and the copy search cleared all that waited for the card. Each
  waiting counter now says whether it is the copy's, and only those are cleared.
  Guard: `a_copy_returns_with_every_kind_of_counter_noted` and
  `a_copier_that_declines_returns_with_every_kind_of_counter_noted` in
  `vellum_rules_tests`. No type stops another step from clearing the whole list.

- `Seeds of Innocence` gained life by the card in the graveyard: a copy gave the
  mana value of its own card, a face-down artifact that of the hidden card, and
  a stolen artifact paid its owner. Only moved targets were read as they last
  were; `Objects::Each` over what the instruction before destroyed was read from
  the graveyard. Both amounts now read the permanent's last known row. Guard:
  the scenarios in the card's file. No type stops a read of a moved permanent's
  characteristics from reading its new card.

- With two Monitor Monitors, one that its player declined to use was not offered
  again after the other had rolled the dice once more, though the results were
  new, while the card was being added. The list of declined permanents was kept
  for the whole roll. It is now emptied after each reroll. Guard:
  `a_declined_permanent_is_offered_for_the_new_results` in `vellum_rules_tests`.
  No type ties a refusal to the results it was made about.

- In every game of three or more players, an ability that counts how many times
  it has resolved this turn, such as the landfall ability of
  `Omnath, Locus of Creation`, acted as if each resolution were the first.
  Triggers of a permanent are queued by a function of their own in the `Large`
  layout, and only the one that `Small` uses noted the count. Several such
  triggers waiting together also resolved as one. `South Pole Voyager`,
  `Zimone, Mystery Unraveler`, `Sizzling Soloist`, `Sahir, Visitor in Darkness`,
  `Rose Room Treasurer` and `Victor, Valgavoth's Seneschal` had the same bug.
  Both functions now call `note_resolutions`. Guard: every card's check now also
  plays its scenarios as a large game does, with identical tokens sharing a slot
  (`plays_alike_with_batches`), and found this and the next three bugs.

- Copies of `Portable Hole` made together by one effect stopped a large game
  with a panic in a debug build, once one of them exiled a card "until this
  leaves the battlefield". The copies shared one slot, and the exiled card named
  that slot, so it would have come back with whichever copy left. Tokens with
  such an ability now have a slot each. Guard: the same comparison, on the
  generated scenarios of `Doppelgang`, `Astral Dragon` and
  `Daretti, Ingenious Iconoclast`.

- In a large game, `Lucy MacLean, Positively Armed` gave away two copies of
  "that token" when two tokens had entered together. The copy was made once for
  each token of the slot, though each token has a trigger of its own. Guard: the
  same comparison, on the card's scenarios.

- In a large game, "whenever a creature enters this turn" (`Beck // Call`)
  triggered once when four identical tokens entered together. The matcher of
  delayed abilities counted the tokens of a stack only for damage and for
  permanents that leave. It now counts them for each event that an ability of a
  permanent does. Guard: the same comparison, on the card's generated scenarios.

- The game panicked when a creature that has all abilities of the ability
  stickers on other permanents was on the battlefield with an effect that
  removes abilities. The search for which effect depends on which settles each
  change first, and it tried to read an amount from a change that has none, as
  did the list of what each change reads. Guard: the tests in
  `sticker_abilities.rs` in `vellum_rules_tests` have such a creature lose its
  abilities. No type separates the changes that `LayerChange::Read` settles to a
  number from those that are applied to each permanent.

- A player choosing a card name was offered "Sticker Sheet", "Speed" and the
  names of designations. The game keeps the rules of each in a definition beside
  its cards, and the list of names left out only tokens and nameless
  definitions. It now leaves out the shapes that are never cards. Guard:
  `a_sheet_is_no_card_name` in `vellum_rules_tests`.

- A card in a graveyard kept the keywords of its stickers under an effect that
  removes all abilities from cards there, and lost its stickers' other abilities
  even when the stickers came after that effect. The two queries each had their
  own idea of the order. Both now read one function, which compares each
  sticker's timestamp with the effect's. Guard:
  `a_removal_in_graveyards_takes_only_the_abilities_of_earlier_stickers` in
  `vellum_rules_tests`.

- Undergrowth cast without its additional cost did not prevent the damage of red
  creatures, though only the paid version leaves them out. A prevention shield
  kept which ability made it but not which instruction, so the filter was read
  from the ability's first prevention instruction, whichever branch had run. A
  shield now keeps the number of its instruction. Guard: the scenarios in the
  card's file, and `a_shield_covers_what_its_own_instruction_names` in
  `vellum_rules_tests`. No type stops an effect in the store from naming only
  the ability that made it.

- `Jester's Mask` and `Head Games` left their target's library unshuffled when
  that player's hand was empty, so a known top card stayed on top. A search of a
  named player's zones stopped before the search and the shuffle when the number
  of cards was 0, unless the amount was X or a count; theirs is "that many". A
  search for 0 cards now goes on, whatever the amount is. An earlier fix for
  `Nightmare Incursion` had listed only the kinds of amount then seen to be 0.
  Guard: `Jester's Mask`'s scenario with an empty hand, in which
  `Cosi's Trickster` triggers on the shuffle. Found by reading the code.

- With three or more players, a cascade into Spoils of War, whose text defines
  X, offered an X that took the spell's mana value past cascade's limit when the
  opponents' graveyards differed. The limit was applied to the smallest X as the
  offer was made and then forgotten. A cast for energy also took counters for
  the smallest X. The spell now keeps the values of X its offer allows, and the
  counters are counted again as X is announced. Guard: the tests in
  `multiplayer/offered_x.rs` in `vellum_rules_tests`. No type makes a new kind
  of limit on an offer reach the choice of X.

- A prevention of damage from "spells that target it", as Bronze Horse's is,
  never prevented any. The damage source filter was told which permanent has the
  ability only when it asked about blocking, and a resolving spell has lost the
  stack entry that held its targets by the time it deals damage. A resolving
  spell now remembers them. Guard: the card's scenario casts it and then targets
  it, and card validation refuses any other question about a damaging spell's
  targets. No type says which filters a reader can answer once a spell is
  resolving.

- A spell or a permanent that dealt noncombat damage to a stack of identical
  tokens was noted as having dealt it once, and not once for each token, so an
  amount such as "damage it has dealt this turn" was too low. The engine keeps
  the damage marked on a stack for each token, and the note of what a source
  dealt read that number as a total. Guard: `each_token_of_a_stack_is_dealt_it`
  in `vellum_rules_tests`. No type tells the damage of one token from that of a
  whole stack.

- The game panicked when a resolving effect started a rule for the defending
  player, as Stromgald Spy's does. The kernel's check of rule changes had just
  begun to accept such a rule, but the function that finds a starting rule's
  players still looked for the defending player without the ability that names
  them. Guard: the tests in `revealed_defender.rs` in `vellum_rules_tests` start
  one in a four-player game. No type ties the players that the check accepts to
  those that the interpreter can find.

- Two Burn Aways on one creature asked their controller to order the two "when
  that creature dies this turn" triggers, which are alike. An ability that had
  fired on the death of the one object it watched stayed in the delayed list
  until end of turn, where it named its source and so told the two Burn Away
  cards apart. It now ends as it fires. Guard: the Burn Away card check,
  `card-scenarios:cards_2014/ktk/burn_away`.

- A player who could change a die (Xenosquirrels) was shown the roll that a turn
  makes by itself, the one to visit Attractions, and each answer rolled that die
  again. A step that stops at a question runs again from its start with the
  answers so far, and unlike a resolving ability it did not keep what chance had
  decided. `State::pause_run` now takes the random outcomes too. Guard: that
  argument, which every caller must give, and the scenario of Xenosquirrels
  raising a main phase's roll.

- An ability that triggers on a player activating an ability of a permanent
  missed the activation when another permanent's mana ability sacrificed that
  permanent to pay for it, as Krark-Clan Ironworks can. Only the cost of the
  activated ability itself kept what the permanent was, and an Aura attached to
  the permanent never remembered it. Whatever takes the source of the ability on
  top of the stack away now keeps both (`keep_activated_source` in
  `vellum_rules`). Guard:
  `an_artifact_sacrificed_for_mana_for_its_own_ability_counts` in
  `vellum_rules_tests`.

- "Mill until a creature card" (Helm of Obedience) stopped at a card that stayed
  in the library, such as a Darksteel Colossus shuffled back, because the mill
  reports only the cards that left it. The process now stops only at an empty
  library. Guard: a Helm scenario with a Colossus on top.

- With two face-down piles left in the library (Phyrexian Portal), a player who
  knew one of those cards could tell which pile held it, and the second pile was
  shown face up. The player now forgets where those cards lay, and both piles
  lie face down. Guard: none, since no scenario can ask what a seat knows.

- Sheltered Valley's second copy panicked: its sacrifice was built as an entry
  cost of zero objects, which the entry-cost code refuses. Guard: the Valley
  scenario that plays a second one.

- While Raiding Party was being added, a player choosing Plains after another
  player could not save the last of several alike. A choice offers one of each
  group of interchangeable objects, and a Plains chosen earlier in the same
  instruction is kept only in a local set, so it stood for the unchosen ones.
  The choice now leaves out what is chosen already. Guard: the card's scenario
  with four Plains alike. No type stops an instruction that collects a set over
  several choices from offering its members again.

- A spell that costs life for each target was priced for one target however many
  were chosen: the price of a number of targets multiplied only its mana. Caught
  before the first such card landed. `Raise::times` now multiplies both. Guard:
  `a_spell_is_cast_at_no_more_targets_than_its_life_pays_for` in
  `vellum_rules_tests`.

- Under False Dawn, a triggered mana ability that adds mana of a type the land
  made (Mana Flare, Gauntlet of Power) added that color, not white, when another
  player tapped the land. What it adds was keyed only by the type the tap made,
  which could not say that the mana is of another color. It now records the
  color too, and each kind of mana production and the reference model read it.
  Guard: `mana_of_a_type_their_land_made_is_white_from_my_ability` and its
  neighbors in `colored_becomes`.

- Emblazoned Golem's X was not offered when only a creature tapped for convoke
  could pay one of its colors, because choosing the colors asked only about
  mana. It now asks convoke too. Guard:
  `creatures_tapped_for_convoke_pay_for_x_in_their_colors`.

- In a game where a replacement effect may ask a player something as a card is
  drawn or moves (one with a commander or a dredge card), an effect "until your
  next upkeep", "until your next end step" or "until its controller's next untap
  step" outlasted that step. Such a game begins its steps on a second path that
  can stop at a question, and that path did not end these effects. Both paths
  now begin a step in one function (`enter_step` in `vellum_rules`). Guard:
  `it_lasts_through_the_next_upkeep_and_no_longer` in `vellum_rules_tests`,
  whose card table takes the second path.

- When a permanent untapped and was tapped again while its ability "for as long
  as this creature remains tapped" was on the stack, the effect began anyway,
  because only the permanent's state at the resolution was looked at. CR 611.2b
  says that such an effect does nothing. The ability on the stack now notes that
  its source untapped (`TriggerModes::source_untapped`). Guard:
  `a_source_untapped_and_tapped_again_in_response_starts_nothing` in
  `vellum_rules_tests`.

- Trap Runner's ability was offered at the end of a combat with no attackers,
  where its target was all that stopped it, and Flash Foliage could be cast in a
  turn's second combat before its blockers were declared. "After blockers are
  declared" was written as "the turn's first declare blockers step is not still
  to come", which is also true of a combat that skips the step (CR 508.8) and of
  each later combat. Guard: `TurnPoint::AfterBlockersDeclared` says the clause
  and the renderer no longer words the old composition so, which fails the card
  text check. Tests in `turn_points` play a combat without attackers and a turn
  with two combats.

- The tokens of Elephant Resurgence, Saproling Burst and Consuming Blob kept the
  numbers of the token printing they start from (3/3, 1/1 and 0/1) under the
  ability that sets their power and toughness, so a token that lost all
  abilities lived instead of dying as a 0/0. `Face::without_power_toughness` now
  drops them. Guard: a scenario in each card file that removes the ability with
  Dress Down.

- A cost that is the mana cost of an object read the object's printed card, so
  the enchanted token that embalm made, which has no mana cost, could be paid
  for with nothing. The cost also turned into that of the card itself when a
  Clone was sacrificed for mana while its cost was being paid. The mana cost is
  now read from the copy, and from its last known information once it has left.
  Guard: the scenarios of Merseine with an embalmed creature and with a Clone.
  No type tells a printed mana cost from a copied one.

- Founding the Third Path's chapter I read "mana value 1 or greater" off the
  card in hand, so a land card with a cheap sorcery face could not have been
  offered. CR 601.3e reads it off the spell, but the card check refused that
  bound in `CastTerms::spell`. Guard: the check now accepts it, and a scenario
  shows that the offer leaves out a spell of mana value 0.

- A definition that delayed `that_card()` from a "dies" trigger, as Lifeline's
  first one did, returned nothing at the next end step: the delayed ability
  carried the permanent that had left, not the card in the graveyard (CR 400.7).
  No card in the tree still did so. Guard: the card check refuses a delayed
  ability that moves such a carried permanent (`Malformed::Departed`), and
  scenarios play the delayed returns of Shirei, Daretti's emblem and
  Resurrection Orb.

- A game stopped on a target with no candidates: with Chameleon Colossus chosen
  first for Secret Tunnel, the creatures whose only creature type was one no
  card names were not offered as the second target. `each_group` added them only
  while another changeling was left to choose. Guard: the "changeling chosen
  first" Secret Tunnel scenario in `vellum_cards`' `targets_together` library,
  and the existing `debug_assert` on a decision with no candidates.

- Exiling a merged creature that had a sticker on it and returning it in the
  same ability stopped the game with a panic. The question of which card keeps
  the stickers was opened as the creature became several cards, and those cards
  had moved on before anyone answered it. A fifth sticker on one object also had
  no place in the fixed list that carried stickers through a move. The stickers
  and the open choice now stay in the store and follow their cards, and the next
  check of state-based actions asks what no question could. Guards:
  `the_choice_of_a_blinked_merged_permanent_waits_for_the_cards_it_became` and
  `six_stickers_go_along_in_order` in `vellum_rules_tests`.

- Time and Tide, while it was being added, brought a creature that Oubliette had
  phased out back tapped. `State::phase_in` taps every permanent that remembers
  to phase in tapped, but Oubliette says so only of the creature's return as
  Oubliette leaves. The instruction now ends that note first. Guard: the
  Oubliette scenario in the card file of Time and Tide.

- A creature with phasing also had hexproof from artifacts, and a permanent with
  hexproof from artifacts phased out in its controller's untap step. Two changes
  that landed close together each took keyword bit 58, and the merge of the two
  added lines was clean. Guard: `bitset!` refuses two members with one bit at
  compile time.

- A creature granted an ability by an Aura that counts the Aura's counters, as
  Archery Training's does, counted 0 if the Aura had left by the time the
  ability resolved. `Amount::Counters` read the last-known counters of the
  source and of what the ability triggered on, but not of what granted it. It
  now does. Guard: the Archery Training scenario that destroys the Aura in
  response.

- Gilded Drake, while it was being added, made its game behave as if some
  permanent let another player activate it. A new ability flag shared the bit of
  `owner_only`, and `is_for_others` still read the raw bit. It now asks
  `is_for_owner`, which checks the ability's kind. Guard: none beyond review,
  since no outcome changes. A flag that shares a bit must be read through the
  accessor that checks the kind.

- Mindclaw Shaman did not offer Stomp, the instant half of Bonecrusher Giant,
  and other cast offers likewise read a spell's card type off the card, not off
  the face that would be cast. No type tells a "spell" offer from a "card"
  offer, so the load check can't refuse it. Guard: the scenario of Mindclaw
  Shaman that casts Stomp.

- A "you may have it deal damage. If you do" ability whose damage came from
  another permanent, as Cyclops Gladiator's and Zealot il-Vec's do, skipped what
  follows "If you do" when all of that damage was prevented, though accepting
  the offer is enough (CR 118.12). Guard: Laccolith Rig's scenario, in which the
  target prevents the damage.

- Red Elemental Blast could not counter a green spell that Thoughtlace had
  turned blue, and Blue Elemental Blast could not counter Fork's red copy of a
  blue spell. The filter for a named color read the printed face of a spell,
  while every other color filter asked `State::colors`, which also reads copy
  exceptions and the effects on that one spell. The filter now asks it too, so
  no color filter reads colors in its own way. Guard: the scenarios of Red
  Elemental Blast and Fork that counter such a spell.

- False Cure never made anyone lose life, and Hunter's Insight drew no cards.
  Their delayed triggered abilities counted with `Amount::ThatMany`, what the
  instruction before did, which is 0 before the first instruction. What the
  event counted is `Amount::Carried`. Guard: `CardDef::check` refuses `ThatMany`
  there (`Malformed::UncountedThatMany`), and each card has a scenario.

- An effect done for each target that both put counters on it and set up a
  delayed trigger asked its controller which target to do first, though the
  order changes nothing. Only counters alone counted as alike in any order.
  Guard: "Bounty of the Hunt divides its counters between two creatures", a
  scenario that fails on any decision it does not script.

- `Crashing Wave` with one tapped creature of an opponent gave it all three stun
  counters without a question, and `Blessing of Frost`, `Invoke Justice` and
  `Feast of the Victorious Dead` could not choose none either, though "any
  number" includes zero (CR 107.1c). Only the "among it and any number of"
  wording asked. Guard: a distribution now asks unless its card says
  `choosing_some`, which the card text check compares with the Oracle wording,
  and a `Crashing Wave` scenario chooses none.

- Eight-and-a-Half-Tails's "target spell or permanent becomes white until end of
  turn" did nothing to a spell. A change until a time started on a spell only
  when a trigger or an earlier instruction was about it, not when it was a
  target. No type ties a duration to the objects it reaches. Guard: a scenario
  on Eight-and-a-Half-Tails that whitens a spell on the stack.

- "Whenever a creature you control is dealt damage, put a +1/+1 counter on it"
  gave each of three identical tokens three counters, as did "is dealt N or more
  damage". The tokens share one slot, and `each_token_triggers` did not list the
  event, so each of the three triggers put its counter on all of them. Guard:
  `each_token_dealt_damage_gets_one_counter` and
  `each_token_dealt_enough_damage_gets_one_counter` in `counter_stacks`. No type
  makes a new trigger event say whether each token triggers for itself.

- Where one player chose friend or foe for each player, every answer was
  announced over that player's life total and logged under their name, not over
  the player it was about. The event named whoever was asked. Guard:
  `the_controller_chooses_friend_or_foe_for_each_player` in `vellum_rules_tests`
  asserts whom each announcement names.

- Animus of Predation had menace, deathtouch or hexproof from a card removed
  from the draft, but one creature could block it, its damage destroyed nothing
  larger, and opponents could target it. A game checks these keywords only when
  one of its cards can have them, and a card removed from a draft is in no deck.
  An effect that borrows from such cards now says it can give each keyword it
  names. No type ties a source of keywords to that check. Guard: the scenarios
  of Animus of Predation in which no other card has the keyword.

- Eye of Doom put each player's doom counter before the next player chose, so an
  ability that triggers on counters being put could trigger once per counter. An
  effect of several steps under "each player" is grouped a step and a player at
  a time. The choices and the counters are now one instruction
  (`CountersOnChosen`). Guard: the three-player scenario of Eye of Doom. No type
  stops another card from writing the same steps.

- A creature spell countered and put onto the battlefield by another player
  (`Desertion`) entered tapped under `Uphill Battle`, as if its caster had
  played it, because any permanent entering from the stack counted as cast. Who
  played a permanent is now recorded only where its spell resolves. Guard: a
  scenario of Uphill Battle that counters a creature with Desertion.

- Reordering a graveyard at random, as `Search for Survivors` does, recorded one
  random outcome per card, and a resolution that can pause holds only 32, so a
  large graveyard in such a game could not be reordered. The order is now drawn
  without a record. Guard: a test in `vellum_rules_tests` that reorders 36 cards
  in a resolution that can pause.

- The game stopped with a panic when Traveler's Cloak left the battlefield in a
  game that keeps what departed permanents were. That record lists each kind of
  value that a permanent can choose, and the list lacked a land type. Guard:
  `a_land_type_that_only_a_static_ability_reads_is_not_kept` in `vellum_kernel`.

- A spell whose mode an opponent chose forgot that opponent as Ertai's Meddling
  exiled it, so the Misfortune that came back damaged nobody. A spell put back
  on the stack takes only the memos in `Memo::is_choice_of_spell`, a list by
  hand that the new memo of a player was not in. No type says which memos are
  choices of a spell. Guard: the scenario "A delayed Misfortune still hurts the
  opponent who chose its mode".

- Tokens created blocking a stack of identical attacking tokens all blocked the
  stack as one creature, so one of them took all of its damage times the size of
  the stack. A declared block splits one token off a stack first, and blocking
  without a declaration did not. No type separates a stack from one creature.
  Guard: `each_copy_of_a_stack_of_attackers_blocks_one_of_its_tokens` in
  `vellum_rules_tests`.

- Every creature with phasing also had hexproof from artifacts, and a permanent
  given that hexproof phased out in its controller's untap step. Two changes had
  each given their new `Keywords` member bit 58, and they merged without a
  conflict. Guard: `bitset!` in `vellum_card` refuses to compile a set with two
  members on one bit.

- An ability that says "at the beginning of the next end step, if you haven't
  cast it" went on the stack at that end step though its "if" was false, and
  then did nothing. The function that fires the delayed abilities of a step
  never read their condition (CR 603.4), and only the one check as they resolve
  did. No type makes a new way to fire delayed abilities read it. Guard:
  `delayed_if` in `vellum_rules_tests`.

- With Rest in Peace on the battlefield, Shadow Kin's controller could choose a
  milled creature card, but Shadow Kin did not become a copy of it. Every
  instruction to exile skipped a card already in exile, so "if you do" was false
  (CR 406.7 makes it a new object that has just been exiled). Guard:
  `a_milled_card_already_in_exile_can_be_exiled_again` in `vellum_cards`.

- A copy of an X/X token that had left the battlefield (Cleaver Skaab
  sacrificing Stitcher Geralf's Zombie) entered as a 0/0 and died. The token's X
  is a memo that ends as it leaves, and its last-known row did not keep it, so
  each path that copied from the row passed that it remembered nothing. The row
  now keeps what a copy takes (`LastKnown::inherited`). No type makes a copy
  path pass it. Guard: scenarios on Cleaver Skaab and Mirage Phalanx that copy a
  departed token.

- A permission to spend mana as any color "to activate this permanent's
  abilities" (`Filter::OneOf(&Objects::This)`) applied to nothing: the two
  readers of the rule matched the filter without the permanent that made it, so
  the filter accepted no source. Guard: the Manascape Refractor scenario "red
  mana pays the green of an ability it has from an opponent's land".

- A permanent told to become a copy of the card a reveal-until stopped at
  (`Objects::LastOfThose`), as Nascent Metamorph, did nothing. The list of
  operands that may name a card in a library had `Objects::Those` only, and an
  operand outside it is silently nothing. Guard: the scenario "attacking, it
  becomes a copy of the creature the opponent reveals".

- Embiggen gave +2/+2 instead of +3/+3 to a legendary creature that Unnatural
  Selection had made a creature type no card of the game names. The set of a
  permanent's subtypes numbers only the types that the game's cards name, so
  choosing another one removed the old types and recorded nothing. One bit of
  the set now stands for such a type: it counts as a creature type, and no
  filter for a named type finds it. Guard:
  `an_unnamed_creature_type_counts_and_matches_nothing` in `vellum_kernel` and
  the scenarios of Embiggen in
  `engine/crates/vellum_cards/src/library/type_words.rs`.

- When Stumpsquall Hydra left the battlefield with its enters trigger on the
  stack, all X counters went to an opponent's lone commander without a question,
  though the player may choose none. The last recipient of a distribution takes
  all that is left, and nothing in the vocabulary tells a mandatory recipient
  from one of "any number". Guard: the scenario "with the Hydra gone, no
  commander need get its counters". No type can express it yet.

- Cards put into a graveyard at the same time went in game order and their owner
  had no say (CR 404.3), so a Nether Shadow that entered after the creatures
  destroyed with it always landed on top and could not return. No type tells an
  order the rules leave to a player from one the engine picks. Guard:
  `a_board_wipe_leaves_a_card_that_counts_the_cards_above_it_at_the_bottom` in
  `vellum_rules_tests`.

- With several identical tokens sharing one slot, "whenever you gain control of
  a creature, put a +1/+1 counter on it" gave each of three tokens three
  counters. So did the same ability for a creature that you tap, becomes
  untapped, phases in or gets counters. The list of events that each token
  triggers for itself left these out. Guard: the `each_..._gets_one_counter`
  tests in `vellum_rules_tests`' `counter_stacks`. No type ties the list to the
  events that count a trigger once per token, because the count matches the
  event that happened and the list matches the trigger.

- "Becomes the color of your choice" did nothing to a spell: the color was asked
  for and settled only for permanents, so a card that targeted a spell compiled
  and had no effect. The color is now chosen once for spells and permanents
  together. Guard: the scenarios of Blind Seer and Vodalian Mystic read the
  spell's color on the stack.

- A card that reads a die's result after its own roll was refused as malformed
  when the roll had no results table. The definition check noted "a die has been
  rolled" for single instructions, and it walks a roll as one with a table of
  rows. Guard: `a_die_result_is_read_after_the_roll`, which checks a roll with
  rows and one without.

- Under Word of Command a land whose mana ability sacrifices a permanent, such
  as Phyrexian Tower, was never offered, and a Forest with Wild Growth was
  refused for {G}. A payment that spends all it makes was paid by plans alone,
  and counted the mana another effect added as made by the land. No type tells
  what a source produces from what is added to it. Guard: the two scenarios in
  `forced_plays.rs`. Broken by d159fbd.

- A permanent whose mana abilities a rule change banned could not be sacrificed
  for another permanent's mana, so Phyrexian Tower found no creature to take.
  One set of excluded permanents meant both "may not be activated" and "may not
  be taken". Guard: the Phyrexian Tower scenario in `forced_plays.rs`.

- A row of a roll of several dice that counts every result in its range counted
  only the even ones, so three 5s from Circuits Act made no Clown Robot. The new
  "either parity" case fell through a test written as "odd or not". Guard:
  `Parity::counts` is now an exhaustive `match`, and the card's scenario with
  three equal odd results.

- Electrodominance with X = 2 did not offer Stomp, and Yahenni's Expertise could
  cast Tibalt, Cosmic Impostor from Valki, God of Lies. Some cards limited the
  mana value of the card offered rather than of the spell cast (CR 601.3e).
  Guard: the card load check refuses a mana value filter on the cards a cast
  offer picks from.

- With several identical tokens sharing one slot, "whenever a creature you
  control attacks (or becomes tapped), put a +1/+1 counter on it" gave every
  token one counter for each token of the stack. The list of events that each
  token triggers for itself left out attacks and taps, and nothing ties that
  list to the events that count a trigger once per token. Guard:
  `each_attacking_token_gets_one_counter_from_its_attack` and
  `each_tapped_token_gets_one_counter` in `vellum_rules_tests`.

- The Vecna token made by The Book of Vile Darkness had none of the exiled
  cards' triggered abilities, so Eye of Vecna drew no card. The exiled cards
  remembered that the Book's ability exiled them, and a token handed those cards
  then asked for what its own card had exiled, which was nothing. The token's
  card is now noted on them too. No type tells "exiled by this card" from
  "handed to this card". Guard:
  `vecna_has_the_triggered_abilities_of_the_exiled_cards`. Broken by c64619be7f.

- Auto-pay tapped an Island for a generic cost and kept a Mountain or Plains, so
  a player could no longer pay {U}, and saved games replayed differently. Alike
  mana sources had been ordered by card name to stop seat order choosing between
  them. They are now ordered by their places in the paying player's own list,
  with a modal double-faced card's land after the rest. No type says which order
  a key sorts by. Guards: `a_saved_answer_names_the_ability_it_stopped`,
  `every_frozen_save_still_plays` and
  `swapping_seats_preserves_the_payment_decision`. Introduced by `fb086649d3`.

- An Equipment that had phased out by itself waited for the creature it was
  attached to when that creature phased out after it, instead of phasing in
  during its own controller's untap step. The engine told an attachment that
  phased out with its permanent from one that phased out alone only by whether
  the permanent was phased out now. The attachment now remembers that it phased
  out directly (`State::phased_out_indirectly`). Guard:
  `an_attachment_that_phased_out_first_does_not_wait_for_its_host` in
  `vellum_rules_tests`.

- With several identical tokens sharing one slot, "whenever another creature you
  control enters, put a +1/+1 counter on that creature" gave every token one
  counter for each token that entered. Each trigger names the whole slot, and
  the counter instruction did not take one token off it. No type tells a slot
  from one permanent, because `Permanent` names both. Guard:
  `each_token_entering_together_gets_one_counter_from_that_creature` in
  `vellum_rules_tests`.

- A game whose cards asked for more than two ways of paying a cost beside a
  cast's others, as Osteomancer Adept's two ways to forage with any other such
  permission, was refused before its first choice. A cast named the way by one
  of the two codes left in `Castings`, and nothing tied that limit to the number
  of cards a game holds. The number now has a byte of its own. Guard:
  `osteomancer_adept_shares_a_deck_with_other_cards_that_add_a_cost_to_a_cast`.

- A static bonus counting what the defending player owns, such as "+X/+0, where
  X is the number of lands defending player owns", passed the card checks once
  bonuses could count for that player, and would have stopped the game as its
  creature attacked: the layers read only who controls a permanent for that
  player. No card says it. The card table now refuses it. Guard:
  `a_bonus_counting_what_the_defending_player_owns_is_refused` in
  `vellum_kernel`.

- Decoy Gambit, while being written, let a creature's controller choose that its
  caster draws a card when the draw could not happen (Narset's limit), so the
  creature stayed and nothing was drawn (CR 121.3a). No type ties a choice that
  offers a draw to the draw being possible. Guard: the Decoy Gambit scenario
  "only one opponent can give a card while you may draw one each turn".

- When two players each secretly chose an opponent for permanents entering
  together, a state dealt for the second player's AI while they were asked
  replayed the first player's true choice. The redraw covered what permanents
  remember but not the paused run's record of answers, and no type says which
  recorded answers are secret. A secret answer is now read with
  `Asking::recorded_secret`, which marks it for the redraw. Guard:
  `a_paused_entry_hides_the_earlier_players_secret_opponent` in
  `vellum_rules_tests`.

- `Purpose::RepeatedCost` and `Purpose::ChooseAttachment` were added in the
  middle of the prompt purposes, which renumbered every later one and so changed
  the hash of each game state with such a question pending. They are now last,
  after the two purposes for assist, which had not been added to the test's
  list. Introduced in a36d7ac513 and 7763c0285b. Guard: the existing test
  `purposes_keep_their_numbers`, which failed on the release train.

- The player chosen to pick the second target "that opponent chooses" was read
  from the first target's controller without asking whether they were still in
  the game. No type tells a seat from a seated player. Guard: the chooser is now
  filtered through `opponents_of`, which holds only players still in the game.

- A trigger on damage that names no recipient ("whenever equipped creature deals
  combat damage") fired once for each recipient, so Umezawa's Jitte got four
  counters when its creature damaged two blockers. Guard:
  `Trigger::deals_damage` makes `DealtTo::Anything` count the total once, so no
  card can be written the per-recipient way.

- A delayed ability that watches several creatures die "this turn" triggered for
  only one of them, so Ghired's Belligerence populated once however many of the
  creatures it damaged died. The path for a creature that leaves the battlefield
  removed the ability even when it had a stated duration (CR 603.7b). Guard: the
  Ghired's Belligerence scenario in which two damaged creatures die at once.

- A cost that takes cards from any graveyard, as Thelon of Havenwood's "Exile a
  Fungus card from a graveyard", was offered only while its payer's own
  graveyard held the cards. The legality check counted the payer's zone for
  every count of cards off the battlefield, before asking which cards the cost
  takes. No type ties a cost's action to whose zone it reads. Guard:
  `a_single_graveyard_must_hold_every_card_of_the_cost` in `vellum_rules_tests`.

- An activated ability that took its X from the exiled card and then used that
  card ("copies of the exiled card") charged {1} whatever the card's mana value
  was, and crashed the game when that {1} could not be paid. The cost kept the
  exiled card as a group of one, and the group's number is stored where the X
  is; no type separates the two. Such an ability now keeps the one card alone.
  Guard: the test `copying_the_exiled_card_charges_its_mana_value` in
  `vellum_rules_tests`.

- A search that reveals its cards and divides them, as Cultivate's, revealed
  only the card going to the hand, and did so after the other had entered the
  battlefield. A search that found one card revealed none. The destination that
  says "revealed" belonged to the second group alone, and no type makes a reveal
  of every card found part of the split. Guard: the test
  `a_split_search_that_reveals_shows_every_card_found_before_dividing_them`.

- "An opponent chooses" several cards at once asked the first opponent in turn
  order, so with three or more players the controller had no say in who chose.
  The single-card choice already asked. No type tells "an opponent" from "each
  opponent", because `Players::EachOpponent` says both. Guard: the Guided
  Passage scenario `AN_OPPONENT_CHOOSES_EACH_KIND` in the rules library.

- Goblin Welder, while being written, returned nothing when the artifact's
  controller couldn't be made to sacrifice it, and first sacrificed it despite
  such a rule. A new instruction that sacrifices has to ask what
  `sacrifice::able` asks, which no type requires. Guard: the Welder scenario
  with Tajuru Preserver.

- Capricopian's reselection, while being written, was mandatory once another
  effect had moved the creature onto a planeswalker: filtering the choices to
  players removed the one that keeps what it attacks. No guard: the case needs a
  second reselection in response to the first, which no scenario builds yet.

- Lava Coil stopped a debug build when it resolved beside Hero of Bretagard. The
  note of whose effect exiles a dying creature was kept as a memo that only a
  card in exile may have. The note now has a memo of its own for permanents.
  Guard: the assertion in `State::remember` that found it, which the Lava Coil
  scenario of Hero of Bretagard reaches.

- "When this creature dies, its owner ..." found no owner, so nobody lost or
  gained anything: the player groups read "this creature's owner" only while the
  permanent was still on the battlefield. No type tells an operand about a
  permanent that left from one about a permanent that stayed. Guard:
  `the_owner_of_a_creature_that_died_is_found` in `vellum_rules_tests`.

- A mode of a modal spell that prevented damage to "you and creatures you
  control" protected only the player, so the creatures died in combat. The
  shield looked its filter up in the ability's instructions and never in its
  modes. Both are reached through one `Ability`, so a type does not tell them
  apart. Guard: the generated scenarios of You Look Upon the Tarrasque, which
  both oracles play.

- Locus of Enlightenment could activate Vampire Bats' ability twice in a turn,
  though it may activate each of the abilities it was lent only once each turn.
  A limit that the ability prints replaced the limit of the effect that lends
  it, also where the printed one is looser. The stricter of the two now counts.
  Guard: `a_looser_limit_of_a_lent_ability_does_not_replace_once_each_turn` in
  `vellum_rules_tests`.

- A player who can't become the monarch became it when the monarch left the
  game. The ban was checked only where a player takes the designation, not where
  it passes on. Guard: the test
  `a_leaving_monarchs_crown_passes_over_a_player_who_cannot_take_it`.

- "The greatest power among creatures sacrificed this way" read the power each
  card had in the graveyard, so a creature with counters or an anthem counted
  only its printed power. The greatest value of what was sacrificed is now kept
  as it was before the sacrifice, as the totals already were. Guard: the
  Shadowgrange Archfiend scenario, which sacrifices a creature with counters.

- Creatures told to connive at once connived in the order they entered, so their
  controller could not choose which got the first nonland discard's counter (CR
  701.50c). No type can require an instruction over several permanents to ask
  for an order. Guard: `each_controller_picks_which_creature_connives_next` in
  `vellum_rules_tests`.

- A "if this has counters on it" trigger did nothing once its source had left
  the battlefield in response, as Denry Klin, Editor in Chief's copying of its
  counters. Only a source's characteristics were read as it last existed, not
  its counters. Guard: the scenario of Denry Klin killed with its trigger on the
  stack.

- A counter moved onto one of a stack of like tokens (the layout that keeps
  identical tokens together) went onto every token of the stack. The new moves
  named the stack and did not take one token off it. They now do. Guard: every
  card's check compares its scenarios with and without stacks, counter by
  counter (`plays_alike_with_batches`).

- The War Doctor's first ability did not trigger when it phased out together
  with other permanents. The trigger matcher skipped a source that was among the
  permanents phasing out, following a published ruling that contradicts CR
  603.10b: such abilities look back in time. No check can tell that a ruling is
  wrong, so card files now mark one with a `Wrong ruling` comment. Guard: the
  scenario of The War Doctor phasing out beside another creature in
  `engine/crates/vellum_cards/src/library/phasing_out.rs`.

- An ability costing {X} whose cost exiled a graveyard card "with mana value X"
  was offered for any X the mana allowed, and choosing it panicked with "a spell
  offered is payable" because no card matched. Nothing tied the announced X to
  the card. `Ability::x_from_cost` now covers that cost, and the card load check
  refuses such a cost without it (`Malformed::XFromCost`).

- The choice of one creature for each power told the player how many powers
  there were in all at every pick, not how many picks were left. The number was
  counted once, before the lone creatures were taken. It is now counted at each
  pick. Guard: none; the engine tests read the offered creatures, and nothing
  compares a prompt's count with the picks that follow it.

- A player attacked by a creature with menace and by another creature with a
  rule about its blockers could not block the first with two tokens of one
  stack: no block was offered. The search for legal blocks counted a stack of
  like tokens as one creature unless a creature that can't block alone was in
  the game. It now counts each token whenever an attacker needs several
  blockers. Guard:
  `tokens_of_a_stack_are_the_several_blockers_an_attacker_asks_for`.

- "This artifact's owner draws a card" did nothing when the artifact left the
  battlefield with its ability on the stack: `Players::OwnerOf(Objects::This)`
  named nobody once the source was gone. Guard: the test
  `the_owner_of_a_departed_source_still_draws`.

- When the active player left a game whose turn order had been reversed, the
  monarchy and the initiative passed to the player on the wrong side.
  `designations_leave` walked the seats clockwise itself instead of asking the
  state for the turn order. The clockwise walk is now named
  `PlayerSet::clockwise_from`, so a rule about turn order can't call it by
  mistake. Guard: `the_monarchs_heir_follows_the_reversed_order` in
  `vellum_kernel`.

- Shriekwood Devourer's "the greatest power among those creatures" read 0 when
  the attacker left with the trigger on the stack. Departed attackers keep their
  last known information only for the amounts `asks_of_attackers` lists, and
  `Amount::Greatest` and `Amount::Least` were missing. No type check can require
  a new amount over the attackers to be listed. Guard: the departed-attacker
  scenarios of Shriekwood Devourer and Aloy, Savior of Meridian.

- In a shared-deck game, casting a spell after Dual Strike resolved could panic:
  its delayed "when you next cast" trigger read the mana value in its filter for
  the controller of the Dual Strike card, which by then had no owner in the
  shared graveyard. It now reads it for the trigger's own controller. Guard:
  `State::controller`'s debug assertion, and the test
  `a_delayed_cast_trigger_reads_its_amount_after_its_card_reached_the_shared_graveyard`.

- A shared-deck game panicked when it looked for targets while a card in the
  shared graveyard was a candidate and some card in the game had a rule about
  what can't be targeted: the check for effects on attacking and blocking asked
  who controls the card, which has no owner there. It now asks only about
  permanents. Guard: `State::controller`'s debug assertion, and the test
  `a_card_in_the_shared_graveyard_is_targeted_beside_a_rule_against_targeting`.

- While last-known information was gaining a record of whether a creature was
  blocking, every game kept it, so a player with two identical creatures that
  died together, one of them blocking, was asked to order their triggers. The
  record now belongs to games with a card that reads it. Guard: the scenario
  "Two Doomed Dissenters that die together are not ordered though only one was
  blocking".

- With Teferi's Puzzle Box in a shared-deck game, the Box's controller was asked
  to order the cards of another player's hand on the bottom of the library,
  which they had never seen, and debug builds panicked. A card loses its owner
  in a shared library, and the order was asked after the move. The move now
  remembers who held each card. Guard: the debug assertion in
  `arrange_in_place`, and the test
  `a_player_orders_the_hand_they_put_into_the_shared_library`.

- Swapping seats could remove a mana payment question after casting Capashen
  Standard with Orzhov Basilica. The payment planner broke ties between source
  classes by their per-game definition indices, which changed with deck order.
  It now orders tied classes by card name. Guard:
  `swapping_seats_preserves_the_payment_decision`. Fixed in `0ddefb1fee`.

- A card definition whose "when this enters" ability said "that player" passed
  the card check, though the event names no other player. The allowance for
  "whenever a token enters" (`f2ddacf60f`) also covered the permanent itself,
  and it landed while `vellum_rules` did not compile, so its test never ran.
  Guard: the test
  `that_player_is_refused_under_a_creature_attacking_or_entering`.

- A creature that Illithid Harvester turned into a face-down Horror did not
  count as face down, because `FaceIx::is_face_down` compares an index with the
  lowest one that is face down, and the new Horror face was one lower. Guard: a
  compile-time check beside `FACE_DOWN_TYPED_WAYS` that each listed way's face
  is face down and is found again by its index.

- A permanent that enters with a counter for each counter among other creatures
  got none: the card check accepted the amount, but entering read only the same
  amount without "other", and any amount it did not list counted the cards
  exiled to pay for the spell, which is zero. Guard: the scenario of Ascendant
  Acolyte with counters on creatures of both players.

- A land sacrificed for its own mana did not count as tapped for mana: a player
  who used Crystal Vein's second ability took no damage from Manabarbs. The
  matcher of the trigger looked for the land where it was, and it had already
  left. It now reads the land as it last was. Guard:
  `a_land_that_left_is_read_as_it_last_was` in `vellum_rules_tests`.

- A permanent defined to enter with one counter for each cast of its
  controller's commander passed the card check, but entered with none unless the
  game also had a card that pays with objects: the interpreter counted only the
  "twice the casts" form, and the bare one fell to the arm for cards exiled to
  pay. Both forms are now counted. It was found by review before any card used
  the bare form. Guard: none, because the amounts the card check accepts and
  those the interpreter matches are two hand-kept lists.

- Infernal Harvest announced with X=2 resolved with X=0, and with two targets
  the game panicked. In a game with any card that reads what a cost took, a
  spell keeps the permanents it returns to hand, and paying an exactly-X cost
  that is kept replaced X with the total mana value of what was taken, which
  only "discard X cards" wants. Only a discard replaces X now. Guard: the
  Infernal Harvest scenario with Fling in the game.

- Naming a player's cards in the command zone together with their hand crashed
  the game. The command zone has no part for each player, and the lookup indexed
  one. It now picks the player's cards there by owner. Guard: the scenario of
  Next of Kin that puts a commander.

- The new exile of one card of each card type did not record what it exiled, so
  Grime Gorger got no counters for "each card exiled this way". It records them
  now. Guard: the Grime Gorger scenarios, which count the counters.

- A search of the library and graveyard for "a card" let the searcher find
  nothing while a match sat in the graveyard, as Journey for the Elixir did with
  a basic land there. Every pick offered to stop, though CR 701.23b allows that
  only for a hidden zone. A match in a public zone is now a mandatory pick while
  its place is open. Guard: the tests of public matches in `search_zones` in
  `vellum_rules_tests`.

- Dragonfire Blade offered to equip a Bird when the player could afford it only
  if the discount counted the colors of every Bird in its token stack. A
  proposed target now contributes the characteristics of one token (see CR
  115.1). Guard: `an_equip_discount_reads_one_token_from_a_stack` in
  `vellum_search`.

- Kappa Cannoneer offered to tap Mana Crypt for improvise when the resulting
  payment needed to tap the same artifact both for improvise and for Urza, Lord
  High Artificer's mana ability. The outlet search now counts only untapped
  substitutes that its mana abilities have left available (see CR 118.3). Guard:
  `improvise_does_not_count_a_future_outlet_tap_twice` in `vellum_search`.

- While Xenosquirrels was being written, Clay Golem's cost rolled its d8 again
  each time a question was asked about the roll, so the player was asked about a
  3 and then paid with a 2. An action that pauses while it pays is run again
  from its start with the answers so far, and only the answers were kept, unlike
  in a paused resolution. `ManaAction` now keeps the dice rolled and the cards
  picked at random before its question too. Guard: the scenarios of a die rolled
  to pay a cost in `engine/crates/vellum_cards/src/library/changed_rolls.rs`.

- While The Space Family Goblinson was being written, a roll of three dice asked
  its controller to order three identical triggers. Each trigger kept the result
  of its own die, which the ability never reads. A trigger now keeps a die's
  result only if its ability reads it. Guard: the scenario in which three dice
  make The Space Family Goblinson a 4/4, which answers no order.

- A mana ability that removes "one or more" counters, activated at priority,
  offered removing none: the prompt for the number asked with a minimum of 0
  whatever the ability said. It now asks with the ability's least X. Guard: the
  scenario of Rasputin, the Oneiromancer that counts the numbers offered.

- Yasharn, Implacable Earth stopped a player from sacrificing a nonland
  permanent to ignore Damping Engine, though taking a special action is neither
  casting a spell nor activating an ability (CR 116.1). The game pays for that
  action as it pays for an activation, so the ban on sacrifices "to cast spells
  or activate abilities" applied to it. It no longer does. Guard: the scenario
  of Damping Engine with Yasharn on the battlefield.

- A Dragon cast with Jade Orb of Dragonkind's mana entered with its counter but
  without "hexproof until your next turn". The effect begins while the Dragon is
  still a spell, and `continuous::instruction` started a change on a triggering
  spell only for "until end of turn", so any longer time was dropped (CR
  400.7a). It now does so for every duration that ends at a time in this turn or
  in the controller's next one. Guard: the hexproof scenario of Jade Orb in
  `engine/crates/vellum_cards/src/library/dragon_and_gate_mana.rs`.

- Paying a cost with Victory Chimes stopped the game: "A player of your choice
  adds {C}" asked the chosen player for the color of the mana, and offered none,
  because colorless is no color. A mana ability for a chosen player had only
  ever made a color. The payment now asks for no color of colorless mana. Guard:
  Victory Chimes's scenario "its controller activates it to pay for a spell",
  and the check in `replacement::answer` that a choice has a candidate.

- An effect that taps each of several creatures in turn ("for each creature with
  one or more votes, ... tap it") tapped them in the order of their slot
  numbers, which mean nothing in the game, so the same game could record its
  taps in either order. `Effect::ForEachObject` now takes the objects in game
  order when its body taps them, as it did for copies. Guard: every scenario is
  already played again with its slots reversed, and Trap the Trespassers' "an
  additional vote for a creature may go to another one" fails there without it.

- A vote's instruction for each of its votes (`ChoiceEffect::ForEachVote`) asked
  the voters in the order they voted, starting with the ability's controller.
  Voters who each choose something do so in turn order from the active player
  (CR 101.4), which differs when the ability resolves on another player's turn.
  No card showed it before Elrond of the White Council. Guard: the instruction
  itself now takes the voters in turn order, so no card can ask for another.

- Aboleth Spawn copied nothing if the entering creature's ability was countered
  first, copied nothing for a creature that died before its ability was put on
  the stack, and gave a stack of identical tokens a copy for each other token
  that entered. The trigger recorded no source for the ability it copies, the
  kernel kept no last known information for the creature, and the entry was
  compared with the token stack rather than with one token of it. The missing
  source also affected Firebender Ascension's trigger. Guard: the Spawn's
  scenarios in `engine/crates/vellum_cards/src/library/causes_and_batches.rs`,
  and `each_token_of_a_stack_causes_its_own_ability_once` in
  `vellum_rules_tests`.

- While Illusion of Choice let one player choose how everyone votes, that player
  learned the creature another player had secretly chosen for Negan, the
  Cold-Blooded. The code that hides earlier answers in a state dealt for one
  player took the choice for a vote, and so for the chooser's own answer.
  `votes_in_secret` in `vellum_kernel` now names every secret choice that is no
  vote. Guard: `a_player_who_chooses_votes_does_not_learn_a_secret_choice` in
  `vellum_rules_tests`.

- A new "enters from anywhere other than your hand" trigger read every card's
  owner as the ability's controller in a shared-zone format, so a land put in
  from another player's hand would not have triggered The Lost and the Damned
  (see CR 400.3). The owner helper takes a flag for "a card leaving a shared
  zone", and hands are never shared. No guard: it takes a shared-deck game with
  a card that puts another player's land in under your control, and no scenario
  plays that yet.

- Elsha of the Infinite lets a noncreature spell be cast from the top of the
  library as though it had flash. While the card was being written, a sorcery
  could also be cast in an opponent's turn for life, by the permission of
  Bolas's Citadel, which says nothing of flash. The timing check asked whether
  any permission gives flash, not whether the one used does. The check of each
  way to cast now refuses a way that Elsha's permission doesn't offer. Guard:
  Elsha's scenario with Bolas's Citadel in
  `engine/crates/vellum_cards/src/library/restricted_plays.rs`.

- A Primeval Spawn put onto the battlefield face down, or while an effect took
  its abilities, was exiled, and a token copy of one that a replacement effect
  came with took the added tokens with it. The new replacement read the front
  face's printed abilities, and token creation skipped the token instead of
  moving it. It now reads the face that would enter, leaves out an ability the
  permanent would lose, and lets the token be moved as any object is (CR
  614.12). Guard: the scenarios of Primeval Spawn for a token copy and under
  Humility. No type keeps a new entry replacement from reading printed
  abilities, and no scenario turns a Spawn face down.

- Existing events such as cycling hashed to different numbers after
  `DiceAssigned` was inserted between two variants of `Event`. The new event now
  comes last. The kernel's `layout_contract` test checks the numbers used to
  hash the older events and caught the change.
  [`dbbb76eac3`](https://github.com/thurn/vellum/commit/dbbb76eac3792b416bacd0ee31bb47471598b9fd)

- A player casting Daze with one Island was asked to pick it, beside a disabled
  "Submit 0", though there was no other answer: the stop rules asked a human
  about every lone return-to-hand cost. A lone permanent that a spell's printed
  alternative cost returns is now taken unasked. Guard:
  `returning_a_permanent_cost_uses_an_on_table_picker_for_either_seat` covers
  one and two permanents.

- The reverse held for the hand: the only Swamp card that could pay for Outbreak
  was discarded unasked, which showed it to the opponents without its player
  picking it (see CR 601.2h). A lone card in hand that a spell's printed
  alternative cost discards or exiles is now asked for. Guard:
  `a_lone_card_in_hand_is_still_picked_to_pay_an_alternative_cost`.

- A creature wearing Trailblazer's Boots or Vectis Gloves kept its landwalk
  after Hammerheim took all landwalk abilities from it, because the Equipment
  said the landwalk as its own rule about the creature instead of granting the
  creature an ability (CR 613.1f). Both now grant it. A Ring-bearer that had
  left the battlefield also lost its designation, so a Wraith under Lord of the
  Nazgûl was not protected from it (CR 608.2h). The last-known row now keeps it.
  Guard: the scenarios of Hammerheim and Lord of the Nazgûl for both cases
  (commit d9110f6 landed the two cards).

- A number saved across instructions (`with_saved_count`) was cut to zero when
  negative, so Serene Master, which saves a power before it exchanges it, would
  have given the other creature 0 power instead of a negative one (see CR
  107.1b). The saved number now keeps its sign, and whatever counts with it
  still takes a negative one as zero. Guard: the negative-power scenario of
  Serene Master.

- A token that The Eleventh Hour made as a copy of a crewed Vehicle was still a
  Vehicle. The card said `CopyChange::CreatureType`, which replaces creature
  types only, though its ruling says the token loses every non-Alien subtype. It
  now says `CopyChange::OnlySubtype`. Guard: the card's scenario copying a
  crewed Vehicle. No check reads rulings against definitions.

- Sacrificing a fetch land changed a saved Lucca benchmark position when the
  deck included Consign to Memory. Its color restriction applies only to spells,
  but the engine kept the land's color for its activated ability. The engine now
  checks whether the ability's source has a restriction of its own. The original
  state hash in `corpus_never_changes` guards that position.
  [`a068deaf28`](https://github.com/thurn/vellum/commit/a068deaf28c704a22dff81e17fdae5e7141d0547)

- Diseased Vermin dealt no upkeep damage if it left the battlefield in response.
  The target check forgot which players the creature had damaged. The source's
  last known information now includes those players. The generated scenarios
  compare resolution with and without the source.
  [`a068deaf28`](https://github.com/thurn/vellum/commit/a068deaf28c704a22dff81e17fdae5e7141d0547)

- A kicked creature that entered as a copy of another card, got the counters
  that the copied card, such as Pouncing Wurm, enters with if it was kicked. The
  entry condition asked only whether a kicker was paid, not whose. A copy of
  another card now counts as not kicked (see CR 607.2a). Guard:
  `a_kicked_creature_that_enters_as_a_copy_has_neither` in `vellum_rules_tests`.

- An ability that prevents damage "by sources of the chosen color" compiled and
  prevented nothing. The damage rules read its filter of the source without what
  the permanent chose as it entered, so no source had the chosen color. `it` in
  `replacement/damage/modifiers.rs` now passes that choice to every such filter.
  Guard: none in general, because a filter read without its choice accepts
  nothing and says nothing. Prismatic Ward is the first card to use it.

- Evil Twin could never destroy anything: "target creature with the same name as
  this creature" found no legal target. Choosing a target reads its filter with
  no resolution to name objects, and `Filter::SameNameAs(&Objects::This)` was
  one of the filters that answers no there. The reader now passes the ability's
  source to the filter, on the battlefield or as it last was. Guard: the
  scenarios of Evil Twin and Callidus Assassin, and `Filter::reads_source_name`,
  which the definition check uses to refuse the comparison beside a number.

- With Magnetic Web and a one-attacker limit, the declaration omitted creatures
  with magnet counters even when attacking with one obeyed as many requirements
  as the other legal choice. The search now measures each set of matching
  requirements from the start of the declaration, including requirements an
  attacker would set off by attacking (see CR 508.1d). Guard: the combat toll
  tests compare every offered declaration with the reference model under
  one-attacker and two-attacker limits.

- A four-player game panicked while the engine checked its attack options
  against its reference list of declarations, with a Curse or a similar
  permanent in play. The reference asked every rule of every permanent who it
  was for, including rules whose players only an attachment or a resolution
  names. It now asks only the rules about spending mana. Guard:
  `the_reference_reads_a_cost_to_attack_beside_a_rule_about_the_enchanted_player`
  in `vellum_rules_tests`.

- A game with Duplicant panicked when the layers ordered two type effects. The
  dependency trial settles each effect's changes, and settling read the creature
  types borrowed from an exiled card as a number. It now leaves that change as
  it is. Guard: the scenario of Duplicant in which a second one enters.

- A creature that lethal damage or deathtouch killed did not count as destroyed
  for an ability that triggers when a permanent is destroyed, unless something
  in the game could replace a destruction. The state-based check worked out
  which creatures were destroyed only for a regeneration shield or umbra armor.
  It now does so for such an ability too. Guard:
  `a_creature_that_damage_kills_is_destroyed` in `vellum_rules_tests`.

- An ability of "whenever one or more creatures fight or become blocked" never
  triggered, because no code set the game capability that its matcher tests
  first. The capability now comes from every event of a trigger, including the
  second of two joined ones. Guard:
  `one_or_more_creatures_that_fight_trigger_once` in `vellum_rules_tests` and
  the scenarios of Neyith of the Dire Hunt.

- Absorb Identity returned its target creature and then never asked whether
  Shapeshifters become copies of it. The may step took a target that had moved
  for one that was never chosen. It now offers the choice if the moved target's
  copiable values were saved (see CR 608.2h). Both prompt checks play the copy
  scenario of Absorb Identity.
  [`b0adbb6a56`](https://github.com/thurn/vellum/commit/b0adbb6a565db5ee3613e6080eded9821e218a74)
  [`a068deaf28`](https://github.com/thurn/vellum/commit/a068deaf28c704a22dff81e17fdae5e7141d0547)

- A permission to play exiled cards with mana of any color could pay for a spell
  that it did not allow. `Spends::from_exile` in `vellum_rules` asked what the
  permissions say of the card, not of the face being cast, so a permission for
  noncreature spells also paid for the creature spell of a card with an
  Adventure when a second permission allowed that spell. It now asks about the
  face. Guard: `an_adventure_is_cast_with_any_color_but_its_creature_is_not` in
  `vellum_rules_tests`.

- In the `Large` layout, several copies of a spell with the same targets made
  ward trigger once, so all but one of them went unpaid for. The copies shared
  one stack entry, which raised "becomes the target" a single time. Copies with
  targets now stay separate entries in a game with an ability that listens for
  that event, up to the cap on asked copies. Guard: the test
  `each_alike_copy_targets_a_player_apart_in_the_large_layout`.

- Mana Short made a player with Kruphix, God of Horizons lose their unspent
  mana, although "if you would lose unspent mana, that mana becomes colorless
  instead" says that they lose none. Only the end of a step or phase read the
  rule changes about unspent mana. Every loss of unspent mana now goes through
  `turn::unspent`, which reads them. Guard:
  `mana_that_becomes_another_color_instead_is_not_lost` in `vellum_rules_tests`.

- Kasla missed spells that gained convoke from Wand of the Worldsoul because
  casting removed the temporary keyword before checking cast triggers. The
  engine now checks cast triggers while the grant still applies, then removes
  it. Kasla's Wand scenario checks that the granted spell triggers her and the
  following spell casts without triggering her.

- An effect that took banding from a creature left it its "bands with other"
  abilities, so it could still attack in such a band and its controller still
  divided the damage dealt to it. Losing a keyword cleared only the keyword's
  bit, while "bands with other" is an ability of its own (CR 702.22b). The first
  fix marked a printed one as lost, but `LayerChange::removes_abilities` didn't
  count the loss of banding, so nothing read the mark. Guard:
  `losing_bands_with_other_leaves_banding_and_losing_banding_takes_both` in
  `vellum_rules_tests`, with a printed and a granted ability.

- `Kwain, Itinerant Meddler` and `Temporary Truce` asked a player who couldn't
  draw another card this turn whether to draw one, although CR 121.3 says that
  such a player can't choose to. The offer now reads how many cards each player
  may still draw. Guard: the `Narset, Parter of Veils` scenario of
  `simultaneous_results`.

- In the AI's rollouts, `Kwain, Itinerant Meddler` and `Temporary Truce` never
  had a player dredge or reveal a card with miracle. `Effect::draws_itself`
  answered no for every `ChoiceEffect`, so nothing expected the question. It now
  names the two draw offers. No guard: a new `ChoiceEffect` that draws must
  still be added there by hand, because its match has one arm for them all.

- The game table refused Hall of Gemstone, so no game with it could start. The
  table lists by hand the changes to mana that a resolving effect may make, and
  the new `ManaChange::ChosenColorInstead` was missing from the list. Guard: the
  play step of `just set check`, which builds a table with every card that a
  change touches.

- A creature spell cast during a resolution that then "gains haste until end of
  turn" entered without haste. `continuous::instruction` started such an effect
  on a spell only for a longer duration or for the object a trigger was about,
  and dropped it for `Objects::Those`, the spell just cast. Guard: the scenario
  of Alaundo the Seer in `exiled_groups` of the rules library, in which the
  creature attacks at once.

- "You may play lands and cast spells from among cards exiled with this
  creature" offered none of the cards that the creature had exiled "until this
  creature leaves the battlefield". `casting::exiled` read only the links of
  cards exiled for good. It now asks `State::exiled_by_abilities_of`, which has
  both. Guard: the scenarios of Intellect Devourer in `exiled_groups`.

- A static ability that asked which creatures had come under their controller's
  control this turn would have kept its effect into the next turn, or missed a
  change of control: neither marked the layer results stale. Both now do. A
  review found it before any card asked from a static ability. Guard: none, as
  nothing ties a filter that reads a memo of the turn to the inputs that make
  layer results stale.

- "Must attack with at least one creature each combat if able" (Seeker of
  Slaanesh) could force a player to pay to attack. With room for one attacker
  against one opponent, and a cost to attack the other, two creatures that can't
  attack alone had a legal attack only if one of them was paid for, and
  declaring no attacker was refused (CR 508.1d). Each creature was asked alone
  whether it could attack for free. The solver now completes the declaration
  with free attacks only, and so does the enumerating reference. Guard:
  `nobody_has_to_pay_for_the_company_of_a_free_attacker` in
  `vellum_rules_tests`' `any_attacker` tests.

- An optional "create a token that's a copy of it" or "you may have this become
  a copy of it" asked its yes-or-no question with no target chosen, when either
  answer did nothing. The may step now looks for the copied object before it
  asks. Guard: the "asks nothing" scenario of Court of Vantress.

- A creature that Balduvian Warlord had block again triggered no "whenever this
  creature blocks" ability, although CR 509.3a says that a creature which
  becomes a blocker by an effect does. `block_undeclared` treated it as a
  creature put onto the battlefield blocking, which never "blocked". It also let
  the creature block alone what has menace, or join a block of a creature that
  can't be blocked by more than one. `block_by_effect` now raises both events
  and remembers the block. Guard:
  `a_creature_an_effect_has_block_blocks_and_obeys_menace` in
  `vellum_rules_tests`' `reassigned` tests.

- With Arboria on the battlefield, a player could not be attacked although they
  had put a creature onto the battlefield during their last turn through another
  player's "each player returns ... from their graveyard" (Exhume, Living
  Death). The definitions moved every card in one instruction, so each permanent
  counted for the player resolving it. `Effect::OwnersPut` says that each owner
  puts their own cards. Found in review of the count of permanents put. Guard:
  `each_player_returning_their_own_counts_for_each_of_them` in
  `vellum_rules_tests`; no check can tell an "each player" instruction from one
  player's from the definition alone.

- In a game of three or more, once a player left during their own turn, a
  creature that became tapped after that was not remembered as having become
  tapped that turn. `State::has_met` was asked for the active player, but
  `State::note_met` remembers a fact only for the players still in the game.
  Facts that are true whoever asks are now read through
  `State::has_met_for_all`, for a player still in the game. Guard: the scenario
  "Boxing Ring counts a fight in the turn of a player who has left the game" in
  its card file, which reads a fight the same way.

- Treacherous Vampire and Rotting Giant asked whether to exile a card, then
  asked which card to exile. The card definitions now express the exile as a
  cost paid during resolution. The picker takes either a graveyard card or a
  decline, and an empty graveyard skips the question. The card prompt sequence
  check guards against the extra question. Treacherous Vampire's scenarios cover
  paying, declining, and having no card to exile.

- `Narci, Fable Singer` drained for 0 when the Saga left before its final
  chapter ability resolved. No card in the game said that a departed source's
  values are read, so the engine kept no last-known information for the Saga. A
  trigger on a final chapter resolving now says so. Guard: the scenario "Narci
  reads the mana value of a Saga that left before its final chapter resolved".

- After Stand or Fall, two Grizzly Bears of which only one was in the chosen
  pile would have counted as interchangeable, so a removal spell would have
  offered only one of them. The pile is kept on an entry for the player, and
  `EffectsOn::iter`, which `State::signature` compares two objects by, read no
  entry for a player. It now reads the piles too. Review found it before the
  cards landed. Guard:
  `a_rule_change_goes_on_without_the_permanents_it_leaves_alone` in
  `vellum_kernel`'s `effects/rule_among.rs`.

- Atalya, Samite Master would have asked for X before the mode. An activated
  ability with {X} always began with X, since the card table refused a modal
  one. It now asks for the mode first (see CR 602.2b). Review found it before
  the card landed. Guard: the scenario "The mode is chosen, then an X that only
  white mana pays for" in the card file.

- A static ability that gave control to anyone but its own controller would have
  left the creature with that controller: as layer 2 applied, `apply::settle`
  replaced the listed player with "you". Found while writing Fealty to the
  Realm, whose creature stayed put when the crown moved to a third player.
  Guard: the three-player Fealty to the Realm scenario in `library/monarch.rs`.

- Spectacular Showdown and Agitator Ant goaded a creature that could not get the
  counter, if the same player had put one on it earlier that turn. No reference
  named what an instruction put counters on, so both cards asked what had a
  counter put on it this turn. `Objects::GotCounters` names it. Guard: the
  "can't get" scenario in each card file.

- Abstruse Archaic could copy the ability of a blue source, though it says "from
  a colorless source". Targeting an ability on the stack read only whose it was
  and its source's card types, and took every other part of the filter as met.
  It now reads the source's colors. Review found it before the card landed.
  Guard: the definition check (`of_abilities` in `vellum_card`'s
  `check/scope.rs`) refuses any part that this targeting does not read, and the
  scenario "Abstruse Archaic can't copy an ability from a blue source" in
  `vellum_cards::library::loyalty_copies`.

- Leori would not have copied the ability of a planeswalker whose cost removed
  it, where its planeswalker type came from an effect or a copy: the type was
  read of the card where it had gone. It is now read as the permanent last was.
  Review found it before the card landed. Guard: none, because no two cards in
  the pool give a planeswalker such a type and remove it as a cost.

- `Library of Leng` was offered for a discard paid as "you may discard a card.
  If you do, ..." (`Kickoff Celebrations`, `Thrilling Discovery`, learn). CR
  118.12 makes that discard a cost. Only costs paid through a payment path were
  marked, not a discard instruction that an "if you do" follows. A sequence now
  marks such a discard (`discard::pays_for_next`), and learn marks its own.
  `Sauron, the Dark Lord` wrote its "If you do" with no condition, and
  `Chandra's Defeat` put it outside the branch that discards; both are fixed.
  Guard: the `Kickoff Celebrations`, learn and `Hag Hedge-Mage` scenarios of
  `EFFECT_DISCARD_TO_TOP`.

- Three unpaired copies of a token with "whenever this creature or a creature
  it's paired with is dealt damage" would have triggered nine times rather than
  three when all were dealt damage at once. Alike tokens share one slot in the
  large layout, and `pair_count` in `stack/trigger/times.rs` counted each token
  as the partner of the others. It now counts each for itself, and two paired
  stacks once for each pair. Review found it before the change landed. Guard:
  `each_unpaired_token_dealt_damage_triggers_for_itself_alone` in
  `vellum_rules_tests`.

- A player asked to discard for `Mog, Moogle Warrior`, then another decision,
  tripped an assertion when an observer re-dealt hidden cards. The pick is
  recorded as hidden, but `Effect::hidden_pick` named only choices and piles,
  not payments or the keep-in-hand and aura swap keywords. It now names them.
  Guard: `payments_and_keywords_name_their_hidden_picks_filter` in
  `vellum_kernel`. No type ties a recorded hidden pick to the effect that made
  it, so a new instruction that asks one must be added by hand.

- A spell paid with a priced source beside a land that had a printed one-mana
  ability and a larger granted one spent mana the pool did not hold. The plan
  counted the larger amount, and the multi-step payment and its pre-check
  activated the first ability that made the color. Both now activate the ability
  of the planned amount (`activate_class`). Guard: the scenarios of
  `Joraga Treespeaker`.

- A land whose unrestricted color came only from its land type, such as
  `Abundant Countryside` under `Yavimaya, Cradle of Growth`, was offered its
  restricted any-color ability at priority and then put it on the stack with no
  color chosen. The offer counted intrinsic mana and the classification did not.
  Both do now. Guard: the scenario of `Abundant Countryside` under Yavimaya.

- Elite Headhunter could not be sacrificed to its own ability while an effect
  made it an artifact. "Sacrifice another creature or an artifact" says
  "another" of the creature alone, but the cost left out the ability's source
  whatever it was. Skophos Warleader, Slaughter Priest of Mogis, Skullport
  Merchant and Anje, Maid of Dishonor had the same fault. A cost's filter now
  reads `Filter::ANOTHER` in one alternative (`leaves_out` in
  `casting/parts/eligibility.rs`). Review of Sivriss, Nightmare Speaker found
  it. Guard: the scenario "Sivriss can be sacrificed to its own ability while it
  is an artifact" in `vellum_cards::library::around_the_table`. Nothing yet
  refuses a card that writes the old form for such a text.

- Synthesis Pod counted the X of the spell exiled to pay for it as 0, so Blaze
  with an X of 2 found a card with mana value 2 rather than 4. The last-known
  row of a card that a cost took keeps no X. A spell that such a cost takes from
  the stack is now kept with its stack entry (`State::keep_departed_spell`), as
  one that a trigger names is. Guard: the scenario "Synthesis Pod counts the
  announced X of the spell exiled to pay for it" in
  `vellum_cards::library::permitted_affinity_and_exiled_spells`.

- `Cornered Market` stopped a player from playing a land from the top of their
  library that `Rootpath Purifier` had made basic, though it bans only nonbasic
  lands. `names_a_permanent` in `continuous/rule_change/named.rs` read the
  supertypes printed on the card. It now also reads those that effects give the
  card where it is. Review found it before the card landed. Guard: the scenario
  "a land made basic in the library is no nonbasic land to Cornered Market" in
  `vellum_cards::library::unchosen_and_basic`.

- A Clone that Desertion put onto the battlefield was not asked what to copy.
  The resolution is only asked choices when an instruction says it may put a
  permanent onto the battlefield, and a catch-all arm said no instruction about
  the stack does. Guard: `StackEffect::enters_itself` matches every variant, so
  a new one has to say.

- A free cast limited by card type or mana value read the card and not the face
  being cast (CR 601.3e), so a split card with a cheap half was not offered and
  a double-faced card with a costlier back face was. Guard: none for the class,
  since a filter on the cards a cast may choose among is often right. The limit
  belongs in `CastTerms::spell` or `free_below`.

- A target limited to what a target player's opponents control offered one
  target for each player, so only one of two attackers could be chosen.
  `restricted::most` in `casting/targets/restricted.rs` counts by player for any
  limit it does not list. Guard: the three-player scenario of
  `Portal Manipulator` moves two attackers of one player.

- An ability that only mana of a chosen color may pay for ("{3}, {T}: Draw two
  cards. Spend only mana of the chosen color") was offered for life when the
  color was black and K'rrik, Son of Yawgmoth let its controller pay 2 life for
  each {B}. The payment solver is given that {3} as three black symbols, and the
  code that pays life for symbols took them for {B} in the cost, which is still
  generic mana (CR 107.4b). `symbols_of_x` and `least_symbols` now leave such
  symbols out. Guard: the two scenarios of `NO_LIFE_FOR_GENERIC` in
  `engine/crates/vellum_cards/src/library/chosen_color_mana.rs`.

- A permanent that removes all counters as it enters recorded its owner as the
  player who removed them, even when it entered under another player's control,
  so a "whenever you remove" trigger would have read the wrong player. The
  removal took the object's controller before it was on the battlefield;
  `all_counters::remove` now takes the entering player. Guard: none yet, because
  no card both removes counters as it enters and is watched by such a trigger.

- "Shares a creature type with it", said of a creature that had died, compared
  the types of the card in the graveyard, so a dead copy of a Bear was compared
  as its own printed type. `shares_creature_type` now reads the creature as it
  last existed. Guard: the scenario of Heirloom Blade in which a Clone dies.

- An instruction to reveal cards until one shares a creature type with a
  creature that had died found none: the loop matched each card with the
  kernel's filter, which can't read the other creature. `until_instruction` now
  reads such a filter as the resolution names objects. Guard: the scenario of
  Heirloom Blade that expects the card in hand.

- The engine quoted {2}{W} for cycling Valor's Flagship with X equal to zero
  when Gavi, Nest Warden let the player pay {0}. The cost query now applies the
  same free alternative as announcing X. The session test
  `cycling_with_x_previews_the_mana_each_value_will_tap` checks both the cost
  and the lands tapped for zero and a positive X.

- A player who could take a creature's combat damage got one offer for an entire
  stack of tokens. The damage now reaches replacement as individual shares for
  stacks small enough to ask about each token. The regression
  `combat_damage_to_a_stack_is_offered_for_each_token_hit` in
  `vellum_rules_tests` checks the offers and counts the surviving tokens.

- A player dealt combat damage was not asked which of two prevention shields to
  use up first when one of them, such as Deflecting Palm's, deals the prevented
  damage back: the engine took the older one. Combat damage only stops for a
  question that the game's cards announce beforehand
  (`Capability::GrantsDamageReplacement`), and shields that deal damage back
  announced none. Guard: the test
  `shields_of_two_players_on_one_target_are_a_choice` in `vellum_rules_tests`.

- While cards that remember what they damaged "this game" were written, a token
  split off a stack of identical tokens forgot the planeswalkers that the stack
  had damaged, though it kept the players. The players are a memo of the token,
  which `State::split_token_stack` copies, but the planeswalkers remember the
  token by a link, which that function copies one `LinkKind` at a time. It now
  copies `LinkKind::DamagedThisGame` too. Guard:
  `a_token_split_off_keeps_what_the_stack_damaged_this_game` in
  `vellum_kernel::stacks`. It stops this bug and not its class, since which
  links each token of a stack shares is not something a type says.

- A Licid whose Aura effect was paid to end became a creature that stayed
  attached, so Calming Licid's "Enchanted creature can't attack" still applied.
  The state-based action that unattaches a creature (CR 704.5p) runs only in a
  game whose cards may need it, and only Equipment, Roles, bestow and a few
  others asked for it. `KeywordEffect::MayPayToEnd` now asks for it too
  (`table/capability/body/walked.rs`). Guard: the scenario "Paying to end the
  effect lets the creature attack again" in `calming_licid.rs`, whose game has
  no Equipment.

- A target limited both by a player that a trigger carries ("that player
  controls") and by an amount ("with power less than or equal to the tapped
  creature's power") compared the power with the player's seat number, so a
  creature with 2 power tapped for Nihiloor took one with 3. Both reach a filter
  as X, and `compared_with` in `casting/targets/compared.rs` passes only the
  player. Guard: the definition check refuses such a filter and names
  `TargetSpec::that_player_controls`, which keeps the player apart.

- A target compared with the power of a creature that an ability carries was
  never legal when that power was negative, though a creature with as little
  power is no stronger. The power now reaches the filter with its sign, as a
  life total does. Guard: the scenario "A creature with negative power tapped
  for Nihiloor takes one no stronger" in
  `engine/crates/vellum_cards/src/library/attack_causes.rs`.

- A "put into a graveyard from the battlefield" trigger read the card in the
  graveyard for "that permanent's" power, toughness, mana value, colors and
  counters. Grim Feast gained 2 life, not 3, for a creature that an anthem made
  3/3, and Joven and Chandler would have read a Sculpting Steel's own mana value
  and not the copied one. The trigger carries the card (CR 400.7e), and the
  permanent's last-known row was also forgotten at the next priority because
  nothing named it. `of_what_left_for_the_graveyard` now reads the row, and the
  kernel keeps it while the trigger waits. Guard: the scenarios for Joven and
  Chandler and Grim Feast in `zone_moves`.

- A creature chosen to block an attacker that costs life to block was then
  offered nothing to block, and the game stopped on a question with no answers.
  A chosen creature counts as declared before its attacker is picked, and the
  search for payable blocks read a declared creature as one with no blocks left.
  The generated scenarios of Heat Wave found it as the cost was added. Guard:
  `blocks_match_the_reference_on_1500_seeded_boards` in `vellum_rules_tests`,
  which answers both questions on random boards.

- A player who refused to pay for the blocks another player chose lost their
  free blocks too. The next blocks proposed were limited to fewer creatures, so
  one creature whose block of a strong attacker cost {1} could not be made to
  block a weak one for nothing. The limit is now on what the blocks cost, as it
  is for an attack. Review found it. Guard: the test
  `a_creature_whose_costly_block_is_refused_still_blocks_another_for_free` in
  `vellum_rules_tests`.

- A land that is a chosen type kept the types that older cards add to lands.
  With Urborg, Tomb of Yawgmoth already on the battlefield, a Multiversal
  Passage chosen as Plains was also a Swamp. The engine took "This land is the
  chosen type" for a characteristic-defining ability and applied it first in
  layer 4. It is not one, because it sets a type only if one was chosen, and CR
  604.3a excludes an ability that sets characteristics "only if certain
  conditions are met". `defines_itself` in
  `engine/crates/vellum_rules/src/continuous/layers/listing.rs` no longer counts
  a chosen type, so it applies in timestamp order. An entry here recorded the
  opposite reading as a fix (068a2f4bf5) and is removed. Guard: Multiversal
  Passage's scenarios with an older and a newer Urborg.

- In a shared-deck game, a player who chose to draw two cards for Temporary
  Truce drew them as two instructions to draw one card, so an effect that
  replaces a whole instruction to draw (CR 121.2a) applied to each card: Quantum
  Riddler added two cards instead of one. The loop that deals one card to each
  player in turn asked for a new draw each round. Those draws now go through
  `drawing::replaced_count::draw_each`, which rewrites every instruction before
  it deals a card. Guard: the scenario "From a shared library a number of cards
  a player says to draw is one instruction".

- When New Frontiers let each player search for basic lands, the first player's
  lands entered the battlefield before the next player searched, so that player
  chose knowing what had been found, and an ability that watches lands enter saw
  two events. Winds of Abandon, Veteran Explorer and Boldwyr Heavyweights did
  the same. `Effect::ForEachPlayer` carried out the whole search, with its move
  and its shuffle, for one player at a time. The players now all search first,
  then every card enters as one event, and then they shuffle
  (`Run::search_together`). Guard: the scenario "New Frontiers waits for every
  player's search before any land enters" in
  `vellum_cards::library::joint_choices`.

- Hollow Warrior was offered as an attacker when the only creature that could be
  tapped for it was also the only source of the mana that War Tax asked for. The
  creature was tapped for mana, and then Hollow Warrior was removed from combat
  with the mana spent. The declaration checked the two costs one at a time. Each
  attacker, blocker and payer is now offered only while some choice of creatures
  to tap leaves the mana payable, and those creatures are tapped before the mana
  is paid. Review found it. Guard: the enumerating reference now checks both
  costs together, on the boards of
  `seeded_boards_where_creatures_pay_both_ways_match_the_enumerating_reference`
  in `vellum_rules_tests`.

- Caller of the Hunt died as it entered. The creature type chosen as the spell
  was cast was remembered by the spell, and nothing handed it to the permanent
  that the spell became, so its power and toughness counted no type. The entry
  now carries the choice (`Entry::chosen_type`). Guard: the scenario "Caller of
  the Hunt counts the type chosen as it was cast".

- A payment tapped a Rebel for mana without sacrificing the land that Brutal
  Suppression adds to the cost. The planner of priced mana abilities read only
  the mana and the life that another permanent adds. It now leaves out an
  ability that costs a sacrifice too. Guard:
  `activation_costs::added::a_rebels_mana_ability_costs_a_land` in
  `vellum_rules_tests`.

- A land that Graceful Antelope made a Plains "until this creature leaves the
  battlefield" went back to its old type as the Antelope phased out, and the
  copy Secret Invasion makes ended the same way. Phasing out isn't leaving (CR
  702.26d). Both cards used `SourceBound::REMAINS`, "for as long as this remains
  on the battlefield", which does end then (CR 702.26f), and
  `data/card-text-allowlist.json` excused the different words as the same
  duration. `SourceBound::UNTIL_LEAVES` now says "until". Review found it while
  Gaea's Liege was written. Guard: the rendered text says which of the two it
  is, so the render check compares it with the Oracle text, and
  `phasing::an_effect_until_a_permanent_leaves_goes_on_while_it_is_phased_out`
  in `vellum_rules_tests`.

- "Choose a creature at random" chose a Dragon half the time beside 100
  identical Saproling tokens, where it should choose it once in 101 times. A
  large game keeps identical tokens in one slot, and `chance::pick_at_random`
  drew among the slots. It now counts each token of a stack, as targets chosen
  at random already did. Review found it while The Nipton Lottery was written.
  Guard: the test `a_random_pick_counts_each_token_of_a_stack` in
  `vellum_kernel`.

- Disharmony could not be cast in a turn's second combat phase, though it may be
  cast "during combat before blockers are declared" in each. Its definition
  joined "during combat" to `TurnPoint::BeforeStep`, which is over for the turn
  once its first declare blockers step begins. `TurnPoint::InPhaseBefore` now
  says it of the current phase. Guard: the scenario "Melee is cast in a second
  combat and lasts for one", for the same words.

- Life paid for blue mana could not pay for the `{U}` that "blue spells you cast
  cost {U} more to cast" adds to a spell cast without paying its mana cost, and
  a player who paid it anyway still owed `{1}`. The check of whether a spell can
  be cast took the symbols paid for with life off the cost before the increase
  was added. The payment kept the cost at a minimum that it found by pricing a
  cost of nothing, which counted the increase as a minimum. The check now takes
  off added symbols too (`Offers::any_before_changes`), and `least_spell_cost`
  reads only effects that set a minimum. Guard:
  `spell_costs::life_pays_for_an_added_symbol` in `vellum_rules_tests`.

- A `{1}{U}` spell was offered to a player with no mana whose blue spells cost
  `{U}` less and who could pay 2 life for a blue symbol. The check of whether it
  can be cast let life pay for the `{U}` first, so the reduction took the `{1}`.
  While casting, the reduction takes the `{U}` and leaves nothing for life to
  pay for. The check now lets life pay only for symbols that are in the total
  cost. Guard: `spell_costs::life_pays_for_no_symbol_that_a_reduction_took` in
  `vellum_rules_tests`.

- Two identical tokens that can't attack alone could not attack together, nor
  block together, while the engine held them as one stack. The search for a
  legal declaration listed the stack as a single creature, so it found no
  company for the first token. `list_tokens` in `combat/requirements/company.rs`
  and `BlockBoard::tokens_for_company` now count as many tokens as the
  restriction can ask for. Writing the same restriction for "at least two other
  creatures" found it. Guard: the tests in `combat/stacks/company.rs` of
  `vellum_rules_tests`.

- With a creature mutated over a permanent that gives spells a triggered ability
  as they are cast, casting such a spell stopped the game with an index out of
  range. `visit` in `stack/trigger/exile_grants.rs` read the ability from the
  top card of the merged permanent, while the rule change was that of the card
  under it. It now finds the face that makes the rule change. Review found it.
  Guard: the scenario "The creature mutated over Zhulodok gives both instances
  of cascade".

- A permanent that gives spells a triggered ability as they are cast, by their
  mana value, ignored the X of a spell with {X} in its cost: Walking Ballista
  cast with X as 4 has mana value 8, but the filter saw 0. `visit` in
  `stack/trigger/exile_grants.rs` passed 0 as X to `accepts_through`, which no
  card noticed until `Zhulodok, Void Gorger` asked for a mana value. It now
  passes the X announced for the spell. Guard: the scenario "X counts toward the
  mana value, and the spell cast from exile does not cascade", which the oracles
  play too.

- A creature with two regeneration shields lost its controller without a choice
  when the shield of Debt of Loyalty ("You gain control of that creature if it
  regenerates this way") came first and that card was no longer in a public
  zone, as after Regrowth or for a copy of the spell. The choice names a shield
  by the card that made it, and a shield with no visible card was counted among
  those that only regenerate, of which the earliest is used. The regenerated
  creature now stands for such a shield, so the plain answer always means a
  plain shield. Review found it in new code. Guard: the scenario
  `Debt of Loyalty's shield is told apart once its card is gone`.

- With `Celestial Dawn` and no white mana, a player was offered an ability that
  costs {R} because they had red mana, though that mana may only be spent as
  though it were colorless. `ActivationPayment::payable_with_funds` accepts a
  cost that the player can pay as printed, because every earlier rule about
  spending mana let more mana pay a cost, never less. `SpendsToActivate::limits`
  now says which rules do, and both shortcuts ask it. Guard: the test
  `an_activation_cost_is_paid_the_same_way` in
  `vellum_rules_tests::spend_only_as`, which tries the costs that such a rule
  forbids as well as those it allows.

- An instruction to copy the ability that a trigger is about ("copy that
  ability") could copy a spell instead. The trigger records the ability's source
  beside its place on the stack, and the source of "When you cast this spell" is
  itself a spell on the stack, which `objects/copy/targeting.rs` found first.
  With Agrus Kos, Eternal Soldier targeted by Elder Deep-Fiend's trigger,
  nothing was copied. `spells_named` now names no spell where the trigger
  recorded an ability. Review found it in new code. Guard: the rules library's
  scenario "Agrus Kos copies an ability of a spell still on the stack".

- A card that asks how many cards a player cycled this turn always read none,
  unless some other card of the game triggered on cycling: Gavi, Nest Warden
  offered {0} for every card, and Spellpyre Phoenix never returned. The cards
  are counted where a cycling event is raised, which a game does only when a
  card listens for one, and `Tallies::listens` did not say that a kept
  `Count::CardsCycled` listens. It now does. Review found it before the cards
  landed. Guard: the scenarios of both card files, whose games have no card that
  triggers on cycling.

- A game stopped with "the keyed slots disagree with the stores" as a turn began
  after a permanent had a note of the last turn on it, such as which ability put
  it onto the battlefield. `Effects::forget_turn_notes` ended the notes and told
  nobody, although a note on a permanent may be the only thing that a store
  keeps about it. It now returns what ended, and the turn settles it
  (`State::settle_ended`). Guard: the invariant check itself, which the
  scenarios of `Glyph of Reincarnation` reach.

- A permanent whose power is set to the total power of the cards exiled with it
  read a total below zero as 0, so `Mastercraft Raptor` crafted with a creature
  card of power -1 had power 0. CR 107.1b keeps a negative number where an
  effect sets a power or toughness. The layers read the signed number only for
  "the last creature card exiled". `amounts::signed_of_exiled` now reads every
  such total, for each part of an ability that sets a power or toughness. Review
  found it. Guard: the scenario "Wretched Bonemass crafted with negative power
  dies under Glorious Anthem" in `vellum_cards::library::craft_materials`.

- "When The Pandorica becomes untapped or leaves the battlefield" triggered
  twice as it left. The definition marked only the first of the two events as
  delayed, so the permanent also had "when this leaves the battlefield" as an
  ability of its own, which carried no permanent to phase in. Guard: the
  definition check refuses an ability with one delayed event and one that is
  not, and the test `it_phases_in_once_as_the_artifact_leaves_or_untaps` in
  `vellum_rules_tests`.

- "You and defending player each discard a card" (`Cait, Cage Brawler`) moved
  the first player's card to the graveyard before the second player chose, and
  so did the other "you and" groups without a target, because `move_cards` in
  `actions/discard.rs` did not list them among the groups that discard together
  (CR 101.4). Guard: a scenario in Cait's file that the first card is still in
  hand while the second player chooses.

- "The greatest mana value among the cards discarded" read 0 for a card revealed
  and put into a library (`Nephalia Academy`), because `Scene::greatest` and
  `Scene::least` read only cards in public zones. Guard: a scenario in Cait's
  file.

- Removing counters "from among" permanents took a counter from every token of a
  stack when the stack was the only permanent able to give one, because
  `remove_counters_among.rs` split a token off only after the player picked.
  Guard: the rules test
  `counters_are_removed_from_one_token_of_a_stack_at_a_time`.

- Turning a permanent face up in a game with Kaust, Eyes of the Glade panicked:
  "derived read while dirty". The new note that a permanent turned face up this
  turn asks who controls it, and `turned_up` in `objects/face_down/turn_up.rs`
  wrote the note before it refreshed the layer results that the turn had made
  stale. It now refreshes them first. Found by the first scenario of the new
  code. Guard: the debug assertion that reported it, which every scenario of
  `library/turn_up_events.rs` that turns a permanent up now reaches.

- A Dog given unleash by Tesak, Judith's Hellhound stopped the game with a panic
  as blockers were declared. Unleash's second ability is a rule change with a
  condition ("can't block as long as it has a +1/+1 counter on it"), and
  `interpret::static_condition_holds` read the condition of a permanent's own
  abilities only, taking it that no card grants such an ability, though
  `read_when_granted` accepts one. It now reads a granted ability's condition
  for the permanent that has it, in the words of the card that grants it. Guard:
  the scenarios of Tesak in `library/granted_keywords.rs`, which give another
  Dog unleash and declare blockers with and without the counter.

- With the Blood of the Martyr of two players in force, the player whose spell
  resolved first was always asked first whether to be dealt a creature's damage.
  Both effects were shown as the same card, so the creature's controller had
  only one option and was not asked which applies first (see CR 616.1).
  `may_take::candidate` now shows each player's own card. Review found it in new
  code. Guard: the test
  `the_creatures_controller_orders_the_offers_of_two_players`.

- When each creature deals damage to each creature and a stack of alike tokens
  is among them in a `Large` game, the tokens split off to be dealt damage one
  at a time dealt none themselves: 3 tokens and a giant dealt a creature 2
  damage instead of 4. `deal_from_to_any` counted the tokens of each source only
  when that source's turn came, after damage from an earlier source had split
  its stack. It now counts them before any damage is dealt. Guard: the test
  `each_token_is_asked_about_with_the_damage_of_every_source`.

- Two legendary creatures that each got a chosen name no card of the game has
  ("Another card") would have been taken for two with the same name, so the
  legend rule put one into the graveyard. Readers of `State::permanent_name`
  compared the text that stands for such a name as if it were a name. They now
  ask `State::compared_name` or `count_different`, which know that it is the
  same as no other. Review found it in new code for Psychic Paper. Guard: the
  scenario "Two Psychic Papers that each name a card outside the game give no
  shared name" in
  `engine/crates/vellum_cards/src/library/chosen_as_attached.rs`.

- A creature with "all activated and triggered abilities of the exiled card" had
  none of them where the card was exiled "until this creature leaves the
  battlefield", though the same creature counted that card's mana value. The
  readers of `LentFrom::ExiledWithThis` looked only for the memo of a card
  exiled for good (`LinkKind::ExiledWith`), and the reference check made the
  same mistake, so it agreed. All of them now ask
  `State::exiled_by_abilities_of`, which reads both memos. Guard: the scenarios
  of Idris, Soul of the TARDIS in
  `engine/crates/vellum_cards/src/library/chosen_as_attached.rs`.

- Two players each chose a creature in secret for Negan, the Cold-Blooded, and
  nothing was sacrificed. The new `secret::selections` read each answer with
  `Candidates::option`, which is always empty for a decision among objects, so
  no choice counted. It now reads them with `Candidates::object`. No type tells
  the two kinds of decision apart, since one `Decision` holds either. Guard: the
  tests in `multiplayer::secret_choices` in `vellum_rules_tests` and Negan's
  scenarios in `library/votes.rs`, which both oracles play too.

- A copy of a spell that creatures had convoked treated no creature as having
  convoked it, so a copied Lethal Scheme had no creature connive. `put_copy`
  copied the choices made for the original and left out the objects that paid
  for it, which the copy's effects read too (CR 707.10). `State::copy_what_paid`
  now gives the copy the original's convoking creatures and their number, and
  the toughness of the creature its emerge cost sacrificed. Guard: the scenarios
  "a copy of the spell spares what the original does" and "a copy of the spell
  counts the same creature" in `library/costs/what_paid.rs`.

- None of a stack of identical tokens could attack where each had to pay and
  only some could be paid for: with five tokens barred from every opponent whom
  it was free to attack, and mana for three, no token was offered. The
  declaration of attackers priced the whole stack for a creature that must pay
  wherever it attacks. `attack_cost::attacks_one_by_one` now counts such a stack
  one token at a time. Review found it in new code for a cost to attack
  planeswalkers alone. Guard: the test
  `some_of_a_stack_attack_a_taxed_planeswalker_where_the_player_is_barred`.

- "You may pay {2} and sacrifice an Aura attached to Three Dog" never offered
  the payment. `controlled_by` in `casting/payment/optional/sacrificing.rs`
  matched the cost's filter without the resolving ability, so a filter that
  names the ability's source ("attached to this creature") accepted nothing. It
  now asks `Scene::passing`, which knows the source. A sacrifice paid that way
  was also not kept for `Objects::Sacrificed`. Instructions and payments now
  keep it through one helper, `Run::sacrificing`. Guard: the scenarios in
  `engine/cards/cards_2024_h1/pip/three_dog_galaxy_news_dj.rs`, which both
  oracles play too.

- When a player left a game of three or more while another player was answering
  the same question about each player in turn (whose life total each player
  gets, as Reverse the Sands asks), the answer given for the player who left was
  taken for the next player. A resolution that starts over matches its old
  answers to the new questions with `alike` in `stack/resolve/restarted.rs`,
  which did not compare the player that the question is about (`Prompt::count`).
  It now does, for the two purposes that ask so. Guard: the test
  `an_answer_for_a_player_who_left_is_not_given_to_another` in
  `vellum_rules_tests`.

- A spell that a card under a mutated permanent makes cost more ("Spells your
  opponents cast that target this creature cost {2} more to cast") was offered
  with that permanent as a target to a player who could not pay the tax.
  `TargetPrices::of` in `continuous/spell_cost/raises.rs` read only the top
  card's rule changes, though the payment read those of the cards under it. Two
  creatures that exchange text boxes made the fault easy to reach, and a review
  found it. Both now read the same rule changes, and "An exchanged tax on
  targeting is counted before a target is offered" checks the offer.

- A payment could tap a land by an ability that is activated only as an instant.
  `Rhystic Cave` that `Urborg, Tomb of Yawgmoth` makes a Swamp was planned as a
  source of {B}, but `mana::pay` looked for any of its abilities that makes {B}
  and found the Cave's own first, so other players were asked to pay {1} in the
  middle of the payment. Review caught it before landing; `Lion's Eye Diamond`
  with a second mana ability shared the fault. Guard: an activation now says
  which ability it takes (`mana::pay::Which`), and only one that names the
  ability, at priority, may take an instant-only one. A test pays with such a
  land.

- A resolving effect that offered a cast of a commander from the command zone
  offered it even to a player who could not pay the commander tax, because
  `Ways::of` in `casting/legal/ways.rs` added the tax only to casts made at
  priority. No card made such an offer before `Geode Golem`. Both kinds of cast
  now take the tax from one function, `taxed`. The scenario "Geode Golem offers
  no commander whose tax can't be paid" checks it.

- A creature that "becomes a copy of this creature", as `Permeating Mass` says,
  stayed as it was if the source had left the battlefield before its ability
  resolved. `copied_off_battlefield` in `vellum_rules::continuous::become_copy`
  read last-known information of targets, paid objects and triggering objects,
  but not of the ability's own source, and the card table did not ask for the
  source to be kept. Both now cover the source. Guard: the scenario "The Flood
  of Mars is copied as it last was once it has left".

- A game with several opponents stopped with an assertion when a player conceded
  while a permanent had an ability that triggers on a player losing: the match
  in `game::leave::leave` read who controls each permanent before the layer
  results were worked out again. It now refreshes them first. Guard: the
  scenario "Share the Spoils exiles a card from each library when an opponent
  loses" concedes at such a position, where the kernel's "derived read while
  dirty" assertion fails without the refresh.

- "If excess damage was dealt this way" never held after an instruction by which
  a named creature, rather than the spell, deals the damage. `deal_from` in
  `interpret/fight.rs` worked out no excess damage for one recipient and dropped
  what it worked out for several, so `Amount::ExcessDamage` read 0. Both paths
  now keep it for the next instruction, as `Effect::DealDamage` does. The
  scenarios of `Contest of Claws` in `library/prevented_and_excess.rs` check the
  amount, a deathtouch source and damage that is just lethal.

- While a spell with split second was on the stack, a player was not offered
  foretell, a special action that split second allows (see CR 702.61b): the scan
  that offers special actions from the hand is the one for activated abilities,
  which split second skipped whole. A ban on activating the abilities of a card
  by its name took the card's special actions from the same scan.
  `special_actions_from_hand` in `casting/legal/activation/options.rs` now
  offers them in both cases. Guard: the scenario "split second does not stop the
  discard" in the file of `Circling Vultures`.

- A card with no mana cost in a graveyard could be cast for nothing but three
  other cards exiled while an effect gave it escape (`Underworld Breach`,
  `The Master of Keys`), because `graveyard_sets` in
  `vellum_rules/src/casting/legal/ways.rs` read its missing mana cost as {0}. It
  now asks for a mana cost, as granted mayhem and harmonize do. The same
  function never offered an alternative cost with a condition beside a granted
  retrace. Guards:
  `escape::a_card_with_no_mana_cost_is_not_cast_for_granted_escape` and
  `retrace::granted_retrace_is_paid_beside_a_conditional_alternative_cost`. The
  options are listed by hand for each grant, so no lint covers the class.

- A game stopped at a target question with no option when a player left while
  "for each opponent, up to one target" was being answered. The caster had
  announced one target for each of two opponents, and one of them left.
  `choices_left` in `casting/departed.rs` counted both cards of the opponent who
  stayed as two possible targets, though only one of them can be chosen. It now
  counts one for each player whenever the spec takes one for each. Guard: the
  test `a_poisoned_opponent_leaves_while_the_cards_are_chosen` in
  `vellum_rules_tests`.

- A creature that prevents damage and removes that many counters from itself
  triggered "when one or more counters are removed this way" even while an
  effect said that its counters can't be removed. `change_each` in
  `replacement/damage/prevented/follow_ups.rs` worked out the number before the
  removal and never looked at what was removed. It now compares the counters
  before and after. Guard: `counters_that_cant_be_removed_trigger_nothing` in
  `prevented_to_distribute.rs`, since the removal functions return nothing that
  a type could make the caller read.

- `Raging River` gave an attacker the label "right" without asking its
  controller when the planeswalker it attacked had left the battlefield, or when
  only another defending player had creatures in a pile. `label_attackers`
  skipped the question whenever `State::defending_player` named nobody or that
  player's piles were empty, though such an attacker stays in combat (CR 506.4c)
  and an effect can make it attack another player. It now skips the question
  only when no creature is in any pile. Guard:
  `an_attacker_whose_planeswalker_left_is_labelled` and
  `each_defending_player_divides_their_own_creatures` in `vellum_rules_tests`.

- `C.A.M.P.` created Junk for a creature sharing only a colour that an Aura such
  as `Wild Growth` added when the fortified land was tapped, which the land did
  not produce. The colours were read from everything that reached the pool. A
  tapped-for-mana event now leaves out what other objects added, and two
  triggers that don't read the colours stay interchangeable. Guard: the scenario
  "mana an Aura adds to the fortified land isn't mana the land produced".

- An attacker that enlisted a creature got +0/+0 if that creature left the
  battlefield before enlist's "+X/+0" ability resolved. A trigger carries the
  tapped creature as the object it is about (`TriggerInfo::object`), but
  `keep_paid_objects` in `stack/trigger/kept.rs` kept last-known information
  only for what an activated ability or a spell records as paid. It now also
  keeps the object of a trigger that names what a cost took (`Objects::Paid`),
  whichever ability that is. The scenario "Aradesh gains double strike after the
  enlisted creature has died" checks the bonus.

- An instruction to draw whose draws a replacement changed counted no card as
  drawn, so "if you didn't draw cards this way" held after drawing and "for each
  card drawn this way" counted none. One list of cards served both as the count
  and as the cards a later instruction may reveal. Guard: the instruction now
  keeps the number apart from the revealable cards, and scenarios of
  `Mr. Foxglove` and `Communal Brewing` against `Quantum Riddler` check it.

- A permanent with both an unrestricted and a restricted tap-for-mana ability of
  the same color (`Tablet of Discovery`, which taps for `{R}` or for restricted
  `{R}{R}`) collapsed both into a single `Opt::Mana` option at priority, so
  activating the restricted ability always ran the unrestricted one instead.
  `mana::priority` now offers a restricted tap-for-mana ability by ability index
  whenever it shares a color with a plain tap-for-mana ability on the same
  permanent, and dispatches it via `pay::activate_as::<_, true>`. Guard:
  `Tablet of Discovery`'s generated differential scenario activates its second
  mana ability and checks the mana pool against XMage and Forge.

- A card with More Than Meets the Eye that was given miracle {0} could be cast
  with its back face up for {0}, though that face is cast only for its own cost.
  `only_sets` in `vellum_rules/src/casting/costs/only.rs`, which lists the ways
  to cast a card for a miracle, refused prototyped and bestowed faces but not
  one that `Face::casts_converted` accepts. Review caught it before landing.
  Guard: the library scenario "a card cast for the miracle it is given is not
  converted" counts the ways that are offered.

- "Their controllers" of the permanents a triggering spell targets
  (`Players::ControllerOf(Objects::Carried)`) named nobody for a target that had
  left the battlefield, so "another opponent" would have included that target's
  controller. Found while writing `Exterminator Magmarch`, the first card to
  read it there. The controllers are now read from the spell's own targets, with
  last-known information. Guard: the departed-target scenario in
  `engine/crates/vellum_cards/src/library/copy_exceptions.rs`, which XMage and
  Forge play too.

- A spell cast from a graveyard by foraging, whose own additional cost was
  "exile two cards from your graveyard or pay {1}{W}", was offered with four
  other cards there and no mana for {1}{W}, although the two costs exile five
  cards together. `cost_choice` picked the alternative to pay by looking at that
  alternative alone, while `parts::spell_parts_payable` accepted the spell
  because the mana alternative needs no cards. Every reader of a spell's choice
  of costs now asks `parts::alternative_payable`, which shares the objects out
  among all the parts. Guard: the two foraging scenarios of Soaring Stoneglider
  in `vellum_cards/src/library/targeted_discounts_and_hand_grants.rs`.

- A new effect that unblocks what one removed blocker alone had blocked
  (`CombatEffect::RemoveFromCombatUnblocking`) asked for the memory of earlier
  blocks without the step that records declared blocks
  (`Capability::BlockDeclarationRules`), so a card with no block trigger would
  have unblocked an attacker that another creature still blocked. Review caught
  it before landing. Guard: its capability arm is now shared with `MoveBlocker`,
  which needs the same record; no test can fail yet, because the only card with
  the effect listens for blocks and so records them anyway.

- Two game positions hashed the same when a creature that had left the
  battlefield had the same power but a different base power in each, and two
  waiting triggers that named two such creatures counted as interchangeable. No
  card had shown a wrong result. `LastKnown::alike` and the hash of `LastKnown`
  left out `base_power`. Both now read it, and
  `departed_creatures_of_different_base_powers_are_not_alike` checks the
  comparison.

- A choice every player makes before anything moves (Sadistic Shell Game,
  Exhume, Temporary Truce, Tempt with Discovery) went wrong in four cases found
  by review before it landed. A second player could not pick the other of two
  identical creatures, because the two were offered as one. A card picked from a
  shared graveyard entered under the caster's control. A draw that a replacement
  doubled counted as no cards drawn. A player who could not search could accept
  an offer to search, and the caster got a card for it. Guard: the rules library
  scenarios for offers and picks cover a replaced draw and a creature picked
  twice; the other three have no guard beyond the review, because no generic
  check knows which choices must stay distinct.

- A "one or more cards are put into your graveyard" ability that counts the card
  types among those cards read them when it resolved, so a card that had left
  the graveyard since was not counted. The count is now taken as the cards
  arrive. Guard: a rules-library scenario mills and returns a creature before
  the ability resolves.

- "Exile any number of cards with four or more card types among them" offered a
  card only if it added a type, until the types were reached, so some legal sets
  could not be chosen. None can be expressed as a type or lint: the guard is the
  comment on `casting::parts::totals::options`, which says when every card that
  can still complete the total is offered.

- In a game with both Raiding Schemes, which gives conspire to noncreature
  spells, and Zinnia, Valley's Voice, which gives offspring to creature spells,
  paying for the conspire of an artifact or enchantment spell charged the
  offspring cost and gave the spell offspring. `KeyedGrants::past_list_option`
  took every option that a rule change gave a permanent spell for offspring
  whenever the game had a card that gives offspring. The keywords that a game
  gives spells now take the places past a face's own options in turn, and each
  reader asks which keyword a place is. Guard: the unit test
  `conspire_is_told_from_offspring_on_a_permanent_spell`.

- A mana ability implemented with a custom Rust body (`Behavior::Custom`) was
  excluded from tap-for-mana payment planning and skipped during resolution,
  causing `Test Choice Mana` to fail to pay for a cast offer in
  `payment_and_cast_triggers_commit_when_the_enclosing_resolution_finishes`.
  `Ability::is_effect_mana` in `vellum_card/src/ability/then.rs` used a negated
  `matches!` on `Behavior::Data(...)`, so it returned `true` for
  `Behavior::Custom`. It now matches `Behavior` exhaustively and returns `false`
  for `Behavior::Custom`, so any future `Behavior` variant must be classified
  explicitly, and the replay test keeps checking that the custom mana ability
  pays for the offered cast.

- A Commander game could panic when a player chose a Squad payment after an
  opponent conceded. The casting prompt kept the number of payments the caster
  could afford before the opponent's cards left. The engine now recalculates the
  limit when it refreshes the prompt. The test in `commander.rs` removes an
  opponent's Helm of Awakening mid-cast and checks that each offered count is
  affordable, including when only the base spell can be paid. The fix was
  [`d9a2df1cc5`](https://github.com/thurn/vellum/search?q=%22refresh%20repeatable%20spell%20costs%20after%20concessions%22&type=commits)
  before rebasing.

- A spell could panic when casting it recorded mana from two different kinds of
  sources. The memo store treated these counts as duplicates. It now compares
  source marks, and `mana_spent_stays_separate_by_source_mark` checks that each
  mark keeps its own total and that repeated payments add to that total. The
  fixing commit before rebasing was
  [`4f2c35c7cb`](https://github.com/thurn/vellum/search?q=%22key+mana+spent+memos+by+source+mark%22&type=commits).

- A deck assignment for Commander with 35 starting life failed before the deal.
  The session validated saved mode metadata while reading the human seats for a
  fresh deal. The deal now reads the seats directly, and saved replays still
  validate their mode metadata. The test in `commander_start.rs` checks that the
  custom format deals a 99-card library and a commander.

- Rhino, Terrible Trampler asked how to divide its counters as the enters
  trigger resolved. Its card definition used the effect for dividing counters
  among untargeted permanents. It now uses `Amount::Divided`, which requires
  shares when the trigger goes on the stack. The unequal-share scenario checks
  that the player can announce two counters for one creature and one counter for
  another before either receives counters.

- Blade of the Sixth Pride returned when the owner of a phased-out Colossal
  Whale lost. The engine collected returns for every departing permanent,
  including those the effect could no longer see. It now ends the exile links
  for phased-out sources before removing them (`26e99683c9`). The scenarios in
  `changing_objects.rs` check that the Blade stays exiled in that case and
  returns when the Whale is visible.

- Redirect could not swap Arc Trail's targets because the first choice excluded
  the second target before the player could move it. The engine now checks that
  each offered choice leaves a legal way to finish. The scenario in
  `numbered_examples.rs` checks that Llanowar Elves dies and Runeclaw Bear
  survives the swapped damage.

- A permanent entering the battlefield with a keyword counter from `Effect::Dig`
  under `Taken::ChooseThenRevealed` (such as `Wakanda Forever!`) kept the
  counter but did not gain the keyword in layers. `Effect::placed_counter` in
  `vellum_card/src/walk/effect.rs` only inspected `Taken::Choose`, so
  `Effect::walk` never visited `Node::PlacedCounter` for other `Taken` variants
  and `Capability::KeywordCounters` stayed disabled in `GameTable`. Guard:
  `dig_placed_counters` now matches exhaustively on both `Taken` and `PutTo`, so
  the compiler refuses any new variant that is not classified.

- A spell targeted by `Chaoslace` still counted as its original color on the
  stack. The engine stored the change but skipped it when reading the spell's
  characteristics. The color layer now applies those changes in timestamp order.
  A scenario in `chaoslace.rs` checks the spell before it resolves.

- The engine failed to detect that Throw on Captain America, First Avenger reads
  the mana value of the Equipment unattached to pay its cost.
  `Amount::names_paid` now checks the expression that computes the total for
  both chosen and even divisions. The registry test in
  `vellum_cards/tests/paid_targets.rs` checks that spells and activated
  abilities that refer to an object used to pay their cost report that use. The
  fix was
  [`64733db713`](https://github.com/thurn/vellum/search?q=%22detect+paid+objects+in+divided+totals%22&type=commits)
  before rebasing.

- Players could not add creatures once they met a Vehicle's crew cost unless a
  card in the game tracked the crew. The engine now lets a player keep picking
  until they submit. The session tests in
  `vellum_session_tests/tests/payments.rs` add and remove an extra creature
  after meeting the cost, and `cost_replay.rs` checks older saves that ended
  payment automatically. The fix was
  [`418ef5d6d0`](https://github.com/thurn/vellum/search?q=%22keep+crew+open+for+extra+creatures+until+Submit%22&type=commits)
  before rebasing.

- When two opponents cast `Comeuppance`, the second spell missed tokens that the
  first had split from a stack. `Lukka, Coppercoat Outcast` also counted the
  stack as one creature when it dealt damage to each opponent. The engine now
  counts each token and keeps the groups in order until all shields finish
  dealing damage back. The three-player tests in
  `vellum_cards/tests/reflected_damage.rs` check how many tokens survive and how
  much damage each has marked, including when both opponents cast
  `Healing Salve`. The fix was
  [`b8eb514397`](https://github.com/thurn/vellum/search?q=%22reflect+damage+to+every+token+in+the+original+stack%22&type=commits)
  before rebasing.

- In a shared-deck game, Sepulchral Primordial could panic while choosing
  targets. The target search read a controller from a card in the shared
  graveyard, where cards have no owner or controller. The search now counts the
  shared graveyard as the opponent's graveyard and offers at most one target for
  that opponent. Guard: the Sepulchral Primordial regression in
  `vellum_cards/tests/graveyard_targets.rs` chooses between two cards and puts
  the chosen one onto the battlefield. The controller query still checks for
  ownerless cards in debug builds.

- With two Islands, a tapped `Molten Slagheap` and `Chromatic Star`, a player
  could pay `{1}{U}{U}` but the solver offered no payment. It treated the Star
  as redundant because it let the Slagheap pay its activation cost with the mana
  it was about to produce. The
  [fix](https://github.com/thurn/vellum/commit/e2015df2c35c883445fa10015dfa68fa2be90ce3)
  checks activation order when omitting a source and limits the search to the
  counters the plan spends. The `payment_references` scenarios cast
  `Phantom Warrior` through the Star and `Gray Ogre` without it. Both check that
  the player keeps one storage counter.

- When a token doubler created two creatures, the Equipment always attached to
  the one in the lowest slot. The trigger controller now chooses which new
  creature to equip. A session test chooses each Rebel in turn and checks that
  only that Rebel gets the toughness bonus, even when the engine stores
  identical tokens together.

- Casting Venerated Loxodon could panic when several creatures had to convoke it
  from one stack of tokens. The cast counted every token, but checking a choice
  beside a mana creature excluded the whole stack. The
  [fix](https://github.com/thurn/vellum/commit/ee6e2e24b946e3b514425952c38aafe9f2f8fb73)
  simulates tapping just one token. The regression test
  `two_tokens_from_one_stack_convoke_beside_a_mana_creature` pays a white symbol
  and a generic mana with tokens from a stack of two or six, leaving the mana
  creature to pay the green symbol.

- When `Slip Out the Back` phased out `Ledger Shredder` before its connive
  ability resolved, its controller skipped the draw and discard. The lookup for
  the last controller required a zone change, but phasing preserves the object's
  identity. The
  [fix](https://github.com/thurn/vellum/commit/c9962f634a1350cc6599c70fa043f16cc20b4855)
  uses the reference the ability kept. The `Slip Out the Back` scenario in
  `library/interactions.rs` checks the draw, the discard and that the creature
  returns with only the counter the spell gave it.

- While writing `Turtles Forever`, a player with `Panglacial Wurm` was offered
  the cast after finding a card, and its costs could mill that card, which still
  counted as found. The new search offered casts before every pick. It now
  offers them before the first one alone. Guard: the scenario on
  `Turtles Forever` in which nothing may be cast once a card is found. No type
  stops another search from asking `search_pick` after a pick.

- `Necroskitter` asked whether to put a dead token onto the battlefield, and
  whether to put an instant card there that had died as a face-down creature.
  Neither can be done (CR 608.2d), and for an ability that says "Do this only
  once each turn" a "yes" would have used up the turn's action. The question was
  asked without looking at the card. It is now skipped when no card can enter.
  Guard: the scenarios of `The Reaper, King No More` in the library's
  `departed_values`. No type tells an optional instruction that can do nothing
  from one that can.

- Two world enchantments, such as `Concordant Crossroads` and `Gravity Sphere`,
  stayed on the battlefield together. The state-based actions had no world rule
  (CR 704.5k), and nothing said so when the cards were written, because each
  works by itself. The check now leaves only the newest. An object's timestamp
  can't say which that is: permanents that enter together get different
  timestamps, and a moved Aura gets a new one. So each world permanent remembers
  its place in the order in which they got the supertype. Guard:
  `rust:vellum_rules_tests::world_rule` and the scenario on
  `Concordant Crossroads`, which the oracles play too. No check finds a rule
  that a printed supertype needs and the engine lacks.

- While writing `Blitzball Stadium`, "draw a card for each kind of counter on
  it" drew nothing once the creature that dealt the damage had left the
  battlefield. The count of different kinds of counter read only objects that
  are still in play, although the total of an object's counters already fell
  back to what the object last had. The count of kinds now does the same for the
  ability's own source. Guard: the scenario on the card in which the creature is
  destroyed in response. No type makes each amount say what it reads of an
  object that left.

- While writing `Ripples of Potential`, "permanents that had a counter put on
  them this way" would have named every permanent chosen to proliferate, also
  one that got no counter because `Vorinclex, Monstrous Raider` halves one
  counter to none. A proliferate now reports the permanents that have more
  counters than before. Guard: the card's scenario with
  `Vorinclex, Monstrous Raider`. No type separates what an instruction chose
  from what it changed.

- While permissions for some of the cards exiled with a permanent were being
  added (`Dawnhand Dissident`), a card that an effect lets a player cast only as
  its Adventure could no longer be cast in a game with such a permanent. The
  legality code asked whether an effect allows the card's front face, found none
  and took the card for one that only a permanent's permission covers. It now
  asks whether such a permission covers that card. Guard:
  `rust:vellum_rules_tests::linked_casts`. No type stops a permission being
  asked of the front face alone, since `start::permission` takes any face.

- A target limited by "the number of counters among permanents you control"
  (`Dimension X Pizzasaur`) counted a stack of identical tokens once, so the
  limit was too low. The target reader summed one total per slot without the
  stack's size. It now multiplies by it, and the permanent count beside it does
  too. Guard: `rust:vellum_rules_tests::counter_total_targets`.

- "Each player may shuffle their hand and graveyard into their library. Each
  player who does draws seven cards" (`Step Between Worlds`, `Turtles in Time`)
  shuffled and drew for one player before the next had shuffled, so with a
  shared library a player could draw from an empty one while another still held
  the cards due to go back. Shuffles now all happen first. Guard: the
  shared-library scenario on `Turtles in Time`. No type says which instructions
  of an "each player may" happen together.

- While writing `Wakka, Devoted Guardian`, "if a counter was put on Wakka this
  turn" was never true in a game with no other card about counters. The engine
  marks a permanent as counters are put on it, but it raises that event only for
  a game that listens for it. The older conditions that read the mark are always
  part of a trigger on counters being put, which listens by itself. Now the
  capability that writes the mark (`Capability::FirstCounters`) makes the game
  listen too. Guard: the scenarios on the card, whose games have no other
  listener. No type ties a capability to the events its notes depend on.

- A power-up ability activated the turn its creature entered cost too much when
  something raised its cost or it had {X}. With `Suppression Field`, "Power-up —
  {3}" of a {4} creature cost {2} instead of {1}, and `Stature, Size Shifter`
  would not have had X reduced by a more expensive mana cost. The creature's
  mana cost was taken off the printed cost alone, before the increases and the
  mana of X were added. It is now taken off last. Guard: two tests in
  `first_power_ups.rs`. No type tells a cost with its increases from one
  without, since both are a `ManaCost`.

- While `Comeuppance` was being written, a player dealt damage that both it and
  `Healing Salve` could prevent was never asked which applies first (CR 616.1),
  and the older shield was always used. A step or resolution can stop to ask
  only if the game's table says that damage may bring up a choice. The table
  said so for a shield that does something for what it prevents only when that
  something itself asks a question, so `Awe Strike` and the other cards with
  such a shield had the same fault. Every one of them now counts. Guard:
  `tokens_whose_damage_another_shield_prevented_are_dealt_none`. No type links a
  choice to the table that has to foresee it: a choice met in a run that can't
  stop still takes its first option without a warning.

- "This creature's controller" named nobody once the creature had left the
  battlefield while its ability was on the stack, so `Xantcha, Sleeper Agent`'s
  controller lost no life. The rules read the last known controller of a
  triggering, enchanted or granting permanent, but not of the ability's own
  source, and the source's last known information was kept only for abilities
  that ask about costs. Guard: the scenario on `Xantcha, Sleeper Agent`. No type
  stops another reference from lacking last known information, since each
  reference finds its row its own way.

- An Aura's "target creature other than enchanted creature" could target the
  enchanted creature (`Due Diligence`, `Kjeldoran Pride`). The target search
  applied that filter only to "any target" specs, because a filter alone can't
  tell what the source is attached to and only the first card to need it was of
  that kind. The search now applies it to every kind of spec. Guard: the
  scenario on `Due Diligence`. No type stops another spec kind or filter being
  left out, since filter evaluation is not given the source.

- Declining to cast the creature card `Descendants' Path` revealed left it on
  top of the library, so its controller drew it. The instruction that puts it on
  the bottom read `those()`, which after a cast offer means the spell cast, and
  a declined offer casts nothing. It now names the top card of the library.
  Guard: the card's scenario that declines. No type separates what an earlier
  instruction revealed from what the last one produced. The other cards that
  read `those()` after a cast offer mean the spell cast, or follow an exile that
  sets `those()` again.

- `Garland, Royal Kidnapper` took a second creature from a player who already
  was the monarch when another effect told them to become it. The engine treated
  the monarch as it treats the initiative, which a player who has it can take
  again (CR 727.5). An ability that triggers as a player "becomes the monarch"
  does not trigger for one who already is (CR 603.2e and the rulings of
  `Custodi Lich`). Guard: the test
  `the_monarch_does_not_become_the_monarch_again` in `vellum_rules_tests`, which
  had asserted the opposite. No type can say which designation may be taken
  again.

- A token that an effect had an opponent create "tapped and attacking" did not
  attack when that opponent was the attacking player: with
  `Najeela, the Blade-Blossom`, the token of an opponent's Warrior entered
  tapped and out of combat. The rules read whom it could attack as the opponents
  of the ability's controller. It may attack any defending player (CR 508.4),
  which `zones::arrival::defending` now gives to every token and card that
  enters attacking. Guard: the library scenarios
  `an opponent's Warrior token attacks Najeela's controller` and its
  three-player counterpart. The type has none, because every other card names
  the attacking player as the controller.

- While `Scourge of the Throne` was being written, a scenario showed that an
  attacker destroyed in response to its own ability was forgotten, so "if it's
  attacking the player with the most life" failed and nothing untapped. The
  rules test one list of capabilities before they keep anything about a
  departing permanent and a second list before they keep how it attacked, and
  the first list lacked `RemembersAttacks` and `AttackedThisCombat`. Cards that
  ask whom or whether a departed source attacked had the same fault in a game
  with no other card that opened the first test. Guard: both tests now read one
  constant, `MARKED_SOURCES`, and the library scenario
  `Scourge of the Throne that died still untaps the other attackers`.

- A creature that left before it connived did so for the wrong player, or not at
  all. When an opponent stole `Raffine's Informant` and killed it with its
  enters ability on the stack, the ability's controller drew and discarded,
  though the thief last controlled the creature (CR 701.50b). When a Villain
  died before `Baron Strucker, HYDRA Overlord` had it connive, nothing happened.
  Only exploring kept a permanent's last known information.
  `explores_or_connives` now keeps it for both actions. Guard: a scenario for
  each. No type says which instructions read a permanent that has left.

- `Burn Together` costs {R}, but a copy on the stack was black, the color of the
  creature it is printed on. The inset spells of 41 Adventure, Omen and
  preparation cards had their creature's colors, so protection, hexproof from a
  color and "red spells you cast" read them wrongly. Scryfall lists colors for
  such a card but not for its inset spell, and `store_faces` in
  `tools/src/vellum_tools/cards.py` then used the card's. It now reads the inset
  spell's own mana cost. Guard: the test
  `test_an_inset_spell_uses_the_colors_of_its_own_cost`, and a build script that
  refuses two cards that print one spell with different characteristics.

- When both players agreed to `Wheel of Potential`, the first exiled their hand
  and drew before the second exiled theirs. "Each player may \[do several
  things\]" asked every player first, but then carried out all the steps for one
  player before the next (CR 101.4). Each step now happens for every player who
  agreed before the next step begins. Guard: the type has none, because the
  order shows only in the events between two steps; `each_step_together` in
  `vellum_rules` is the one place that carries such steps out.

- While `Old Fat Spider Can't See Me` was being written, review found that the
  new "for as long as this remains on the battlefield" prevention shield would
  have ended with the turn on a player or a group of permanents, which are
  covered by paths that don't take its duration. No card said it. Guard: card
  validation refuses that shield except on a target or the source
  (`Malformed::WhileSource`), with the test
  `only_a_shield_on_a_target_or_its_source_lasts_while_the_source_remains`.

- While `Head of the Hunt` was being written, review found that its "when you
  do" ability was queued as an ordinary trigger, so an effect that makes a
  creature's abilities trigger an additional time would have made a second Wolf.
  It now uses `enqueue_reflexive`. Guard: the card's scenario with
  `Roaming Throne`. No type separates reflexive abilities from other triggers.

- `Ares, God of War` was reported to ignore attackers that died: "Whenever an
  attacking creature you control dies, return that card to its owner's hand"
  left the card in the graveyard. The ability did trigger, because a dies
  trigger is matched while the creature is still attacking (CR 603.10a), but the
  draft returned `that_card()`. For "a creature dies" that names the permanent,
  which has left, so the instruction moved nothing. The card it became is
  `that_card_from_your_graveyard()`. Guard: card validation refuses an
  instruction that moves `Objects::TriggeredOn` in an ability that triggers on a
  permanent dying or leaving the battlefield (`Malformed::Departed`), except
  where the reference does find the card, with a test in `vellum_card`'s
  `check/tests/departed.rs`. Scenarios of `Ares, God of War` and
  `Kardur, Doomscourge` hold the trigger itself. The new check found
  `Kaya's Ghostform` making the same mistake for "dies or is put into exile", so
  it returned nothing either. It now has a scenario for each of the two zones.

- `Protean Raider` offered to enter as a copy of a creature in a turn in which
  its controller had not attacked, although its raid ability says "if you
  attacked this turn". The other replacements of entering read their ability's
  condition, but the search for an ability that has the permanent enter as a
  copy (`Offer::of` in `vellum_rules/src/replacement/entering/copying.rs`) did
  not. It now asks the same `condition::holds`. Guard: two scenarios in the
  card's file, one without an attack and one after an attack. No type tells an
  ability whose condition was read from one whose condition was not.

- While `Ultron, Artificial Malevolence` was being written, review found that
  its copy of a Food that `Shelob, Child of Ungoliant` had made from Ultron's
  own token would have stayed a noncreature. The copied values already carried
  "if it isn't a creature", and a copy exception that would change nothing made
  again is skipped, so the condition was not asked again after Shelob's
  exception had taken the creature type away. `Copiable::with_addition_read` now
  asks it every time. Guard: the test
  `a_copy_that_stopped_being_a_creature_becomes_one_again`. No type tells a
  conditional exception from one whose second application changes nothing.

- While `Radagast of Rhosgobel` was being written, a player who had cast a
  creature spell could still cast a second one as though it had flash, although
  only the first creature spell of a turn may be cast so. The rule changes in
  force for each player are found with the layers, whose results are recomputed
  when a count of the turn changes only if some card needs it. The engine asked
  that of static abilities that change a permanent and of a few kinds of rule
  change, and not of every rule change for a player that has a condition.
  `Captain Mar-Vell, Space-Born` had the same fault. The engine now asks it of
  each of them (`player_rule_asks_tally` in
  `vellum_kernel/src/table/capability/facts/tallies.rs`). Guard: the test
  `a_permission_until_a_spell_is_cast_ends_with_the_cast`, and the existing
  comparison of the stored rules with a fresh recompute, which now meets such a
  card.

- While `Nils, Discipline Enforcer` was being written, review found that no
  token of a stack could attack a player who taxes attacks if the tokens also
  cost mana of their own to attack with, unless there was mana for the whole
  stack. The total counted the tax once for each token of the stack, but the
  tokens' own cost once, though such tokens are only offered one at a time. Both
  now count one token, and the same function, `attacks_one_by_one` in
  `vellum_rules/src/combat/attack_cost.rs`, decides whether a whole stack is
  offered. Guard: the test
  `one_token_of_a_stack_attacks_where_its_own_cost_and_the_tax_can_be_paid`. No
  type tells a stack from one of its tokens in a declaration.

- While `Channel` of `Yavimaya Bloomsage` was being written, review found a
  payment by hand that could not be finished. With four {G} floating and a cost
  of {3}{C}, "Pay 1 life" was no longer offered once the {G} had paid the
  generic mana, because one more mana was floating than the cost still asked
  for, and that {G} can't pay {C}. Only floating mana of the color that the life
  makes now counts. Guard: the test `life_pays_what_other_floating_mana_cannot`.

- While `Seifer, Balamb Rival` was being written, review found that attacking
  two players with `Bitter Work` would have asked for the order of two identical
  draws. A trigger that fires once for each attacked player had begun to record
  that player, so that "that player" and "defending player" could be read, and
  triggers that record different players are not taken as alike. The player is
  now recorded only for an ability that names them
  (`Ability::names_the_attacked_player`). Guard: the scenario "two attacked
  players that an ability does not name give no order to choose".

- A creature that `Out of Time` had phased out phased in as `Out of Time` left
  the battlefield, even while the last ability of `Teferi, Timeless Voyager`
  said that it couldn't. The untap step asked which permanents can't phase in,
  and the end of "until this leaves the battlefield" did not. Both now ask
  `held_out` in `vellum_rules/src/objects/phasing.rs`, and a permanent held so
  phases in at a later untap step (CR 502.1). Guard: the test
  `a_permanent_released_while_none_can_phase_in_waits_for_an_untap_step` and a
  scenario of `The City on the Edge of Forever`. No type tells one way of
  phasing in from another.

- While `Okoye, Mighty and Adored` was being written, the game crashed when the
  creature that her delayed ability watches ("whenever that creature attacks the
  monarch this turn") left the battlefield. The code that asks whether a leaving
  permanent triggers the ability read whose permanent the trigger names before
  it asked what event the ability waits for, and "the monarch" there names the
  player attacked. It now asks for the event first. Guard: the card's generated
  scenarios, in which that creature leaves.

- While `The Spear of Bashenga` was being written, a definition that says
  "whenever equipped creature attacks the monarch" passed the card table's check
  and would then have crashed the game as attackers were declared. The check
  admitted a trigger on attacking `Players::Who`, the players for whom a
  condition holds, but the matcher read the attacked player with `is_for`, which
  can't evaluate a condition and says it is unreachable. The matcher now asks
  the interpreter who those players are. Guard: the scenarios of
  `vellum_cards/src/library/monarch.rs`, where the player attacked is the
  monarch, is not, and becomes the monarch after the attack. No type can hold
  this, because `is_for` takes every `Players` value.

- An ability that several events trigger, such as `Trouble in Pairs`' "draws
  their second card each turn, or casts their second spell each turn", never
  triggered on an event after the first that has a number, unless another card
  in the game had those spells or draws counted. The game facts that turn on the
  counts read only the trigger's first event (`cast_facts`, `draw_facts` and
  `counted_casts`). They now read each of `Trigger::events`. This also held for
  the third draw of `Mindless Conscription`. Guard: a scenario of
  `Trouble in Pairs` in `second_draws_and_other_deaths.rs`.

- `Teysa Karlov` had "whenever a creature dies this turn" trigger twice while
  the permanent that made it was on the battlefield. A delayed ability is not
  one that its source has, but the matcher of leaving permanents queued it as
  though it were. It now queues it as reflexive abilities are. Guard: a scenario
  with `Electric Seaweed` in `second_draws_and_other_deaths.rs`.

- In the large layout, where alike tokens share one stack, "whenever a creature
  dies this turn" triggered too often if its source was such a stack: with three
  source tokens, one ability triggered three times for each death. The delayed
  store has an entry for each ability, but `look_back` counted the entry again
  for each token of the source's stack, as is right for an ability printed on
  each of them. `delayed_batch` now counts only the permanents that leave. Found
  while adding "whenever another creature dies this turn". Guard:
  `a_token_of_a_stack_hears_the_others_die`. No type tells the two kinds of
  ability apart, because one matcher reads both.

- `Graceful Reprieve`, `Saffi Eriksdotter` and `Adarkar Valkyrie` returned
  nothing when the creature they watched died. A trigger on a creature's death
  names the creature as it was on the battlefield, so that "its controller" can
  be read, and `that_card()` then finds the card it became in the graveyard (CR
  400.7e). `Scene::objects` looked there only for an Aura's "when enchanted
  creature dies", not for a delayed ability that carries the creature it
  watches. It now does for both. `Saffi Eriksdotter` also returned a creature
  put into an opponent's graveyard, because it was written as "dies": a carried
  creature may now be watched for being "put into your graveyard". Guard: a
  scenario in each of the three card files, one of them with an opponent's
  creature. No type tells the dead creature from its card, because one reference
  names both.

- While `Turncoat Kunoichi` and `Karai, Future of the Foot` were being written,
  Turncoat cast for her mana cost and killed with her enters trigger on the
  stack still exiled the target for good, as though her sneak cost had been
  paid. Karai, killed the same way in the turn she was sneaked, returned a card
  to a hand and not to the battlefield. `Condition::Paid` answered "yes" of any
  source that had left, which is right only of an intervening "if", since such
  an ability triggers only where the cost was paid. `Condition::EnteredThisTurn`
  answered "no" of one. Both now read the source's last-known row, which keeps
  the costs paid for its spell. Guard: `Capability::ReadsDepartedCosts` is found
  from any triggered ability whose instructions ask `Condition::Paid`, so each
  such card keeps the row, and the scenarios `DEPARTED` and `DEPARTED_THIS_TURN`
  in `vellum_cards/src/library/casting/sneak_permits.rs`.

- `Targ Wrangler` attacked, was destroyed while its end-step trigger was on the
  stack, and its controller sacrificed nothing. The trigger asks "if this
  creature attacked this turn" again as it resolves (CR 603.4), and for a source
  that has left the answer is its last known information (CR 608.2h). The row
  kept of a leaving permanent noted an attack only in a game with a card that
  asks whom it attacked or how often, and the condition did not read the row at
  all, so it was false. The row now notes the attack wherever a card asks for
  it, and `reads_characteristics` in `vellum_kernel` accepts
  `Filter::AttackedThisTurn`, which also makes the game keep the row. Guard: the
  scenario of `Targ Wrangler` destroyed with its trigger on the stack. No type
  makes a filter that a row cannot answer an error for a source that can leave.

- While `Champions of the Perfect` was being written, a cast of it with the
  delve that `Teval, Arbiter of Virtue` gives would have returned the delved
  cards to their owner's hand along with the beheld Elf. The cards that delve
  exiled were linked to any spell whose permanent speaks of cards "exiled with"
  it, but CR 607.2q links only what an ability printed on the spell exiled.
  `delve::link_delved` now links nothing for a spell without printed delve.
  Guard: `only_the_card_beheld_returns_after_a_granted_delve` in
  `vellum_rules_tests/tests/all/behold_and_exile.rs`. No type tells a printed
  keyword from a given one once the cost is being paid.

- A player who had left a game of three still lost life to an effect that said
  "that player loses 2 life", so an ability that triggers on life loss could see
  it. `life::change` went through the players an effect named without asking
  whether they were still in the game. It now passes over one who has left.
  Guard: the same test as the entry below, which reads the life of the player
  who left.

- While `Damocles Base, Sword of Kang` was being written, a player whom its
  damage had just eliminated in a game of three was still asked its villainous
  choice, and the next player in turn order answered for them. That could be the
  Vehicle's own controller, who then drew two cards. `ChoiceEffect::OneOfBy`
  read the player with `Run::one`, which keeps a player who has left. It now
  uses `Run::chooser`, which picks another opponent (CR 800.4g). Guard:
  `another_opponent_faces_the_choice_of_a_player_the_damage_eliminated` in
  `vellum_cards/tests/departed_chooser.rs`.

- In a game that had moved to the `Large` layout, two token copies of a creature
  with a prepare spell, created together, shared one slot. When an effect
  prepared them, only one copy of the prepare spell appeared in exile, and
  casting it unprepared both tokens. `can_stack` in `vellum_rules` now gives
  each token of a preparation card a slot of its own, as it does for Rooms.
  Guard: the test `each_of_two_identical_tokens_gets_a_prepare_spell`.

- With "Frog" changed to "Elf" by `Artificial Evolution`, `Quina, Qu Gourmet`
  still added a Frog token, `Dreadhorde Invasion` still amassed a Zombie Army
  after "Zombie" was changed, and `Mirrorhall Mimic` still entered as a Spirit
  after "Spirit" was. The Spirit token of `Realm of Koh` became an Elf and still
  could be blocked only by Spirits. Each of these built what it created from the
  printed definition. A token that a replacement or prevention effect creates is
  now a `ReadToken`, which holds the words of the effect's source. Amass reads
  only its subtype, since "black" and "Army" are the rule's words. An exception
  of an entering copy goes through `Copiable::with_addition_read`. A token whose
  own abilities name a changed word keeps the set of words among its copiable
  values (`Addition::read_words`), so a copy of it has them too. Guard: the
  scenarios in `vellum_cards/src/tests/text/created.rs`, and `AddedTokens` and
  `TokenKind::instead` take a `ReadToken`, so a new caller has to say whose
  words they are.

- While `Raph & Mikey, Troublemakers` was being written, their attack trigger
  stopped a debug build and could not have waited for a player's answer in a
  release build. The creature they reveal enters attacking what its controller
  chooses, but `Effect::asks` in `vellum_card` still answered that such a reveal
  asks a question only when the card found may be cast or the rest go to the
  bottom in any order. It now counts a card that enters attacking too. Guard:
  the assertion in `Resolution::answer_with_stop` that a body which asks a
  question said it would, met by the scenarios of `REVEALED_ATTACKER` in
  `vellum_cards/src/library/multiplayer/arriving_attackers.rs`.

- A player who activated `Words of War` twice with different targets and then
  drew a card was not asked which activation replaced the draw: the older one
  always applied, even when its target had left (CR 616.1). Each replacement was
  offered as the object it came from, and a second one from the same object was
  dropped. Activations from one object are now offered as their targets. Guard:
  the scenarios of `Words of War` with two activations. No type makes two
  choices that look alike an error.

- A delayed ability that remembered only the creature sacrificed to pay a cost
  lost track of its card. The delay looked for the original permanent, even
  though the sacrifice had already moved it. It now finds the new object with
  `paid_card`, just as a delay that also remembers a target does (`0563e43ed8`).
  The end step scenario for `The Guardian of Forever` checks both the card in
  the graveyard and its return to the battlefield.

- Hone counters did nothing: `Dwalin, Weaponmaster` put one on each Equipment,
  and the equipped creatures' power stayed the same. The card was landed from a
  generated draft whose text matched, but no rule gave the counters their effect
  (CR 122.1j), and no scenario looked at the creature's power. Layer 7c now adds
  it (`layers/apply/hone.rs`). Guard: the scenarios in
  `vellum_cards/src/library/hone_counters.rs`. No type says that a kind of
  counter whose meaning is in the rules has code that carries it out.

- While `Professor Hojo` was being written, a discount for what an ability
  targets, such as `Bladegraft Aspirant`'s, was counted before the targets are
  chosen only for an ability with one instance of "target". A modal ability, or
  one with two targets, that only the discount made payable was never offered,
  and neither was the X that it would pay for. An ability with "up to one
  target" could be begun with too little mana and then asked for no target, so
  that its cost could not be paid. A fixed discount would also have been taken
  off once for each of the targets it names, not once. `most_reduction` and
  `reduction_to_come` now look through every target still to choose, and
  `aimed_reduction` reads all the targets together. Guard: the tests in
  `vellum_rules_tests/tests/all/aimed_first_costs.rs`. No type ties what is
  offered to what can still be paid.

- `Ouphe Vandals` left the artifact on the battlefield when its ability couldn't
  be countered (`Spider-Punk`). The card destroyed `Objects::CounteredSources`,
  which names only the sources of abilities that were countered, so the separate
  instruction to destroy did nothing. It now names `Objects::SourcesToCounter`.
  Guard: `an_uncounterable_abilitys_artifact_is_still_destroyed` in
  `vellum_cards/tests/uncounterable_source.rs`.

- A creature that was a Ninja as it unattached `Shuriken` to pay for the
  ability, and had lost that type by the time the ability resolved, gave
  `Shuriken` away, and a creature that gained the type in response kept it. The
  card asked what the creature was as the ability resolved, but "unless it was
  unattached from a Ninja" asks what it was as the cost was paid.
  `Condition::UnattachedFrom` records the answer at payment. Guard: the tests in
  `vellum_rules_tests/tests/all/unattached_from.rs`. No type tells a question
  about the moment a cost was paid from one about now.

- A draft of `Species 8472`'s "can't be the target of abilities from artifact
  sources your opponents control" asked who controlled the ability, not who
  controlled its source. An artifact whose control had changed after its ability
  was activated was judged by the wrong player as the ability resolved. What is
  choosing or checking targets now names the controller of the ability's source
  (`Targeting::source_controller`), read as it last existed if it has left.
  Guard: `it_asks_who_controls_the_source_as_the_ability_resolves` in
  `vellum_rules_tests`. No type tells the two players apart.

- After chapter I of `World War Hulk`, every red or green creature spell of the
  turn could be cast without paying its mana cost, not only the next one. A mark
  for a player's next spell is taken off as a spell becomes cast only in a game
  with `Capability::ProtectsNextSpell`, and the list of instructions that need
  it (`next_spell_capabilities`) left out the new
  `NextSpellEffect::NextSpellFree`. Guard: the scenario "World War Hulk lets
  only the next red or green creature be cast free" casts one free creature and
  finds no offer for a second. No type can hold this, because the list is a
  `matches!` that a new variant does not have to join.

- With `Sasaya's Essence` in play, a spell that two basic lands and a permanent
  sacrificed for mana could pay for together was not offered. A payment that
  sacrifices something is tried on a copy of the game, where the mana of each
  land that counts other permanents is worked out again. That looked up the
  land's printed mana ability, and a land that makes mana by its basic land type
  has none, so the land was taken to make no mana. The second count now works
  out what the additions to such a land's mana have changed by. Guard:
  `a_basic_land_type_makes_its_mana_beside_a_sacrifice` in
  `vellum_rules_tests/tests/all/namesakes/mana.rs`, whose land has a land type
  and no printed ability. No type can hold this, because the test `ISLAND` used
  elsewhere has a printed ability and hid it.

- With `Swirl the Mists` on the battlefield and white chosen, mana from a
  permanent that says "Spend this mana only to cast black spells" still paid for
  black spells and not for white ones, and an effect of such mana on "a black
  spell" was given to the wrong spells. A restriction on mana is known by a
  number that every permanent with the same text shares, and its filter was read
  as printed. It is now read through the words of the permanent that makes the
  mana (`Paying::accepts_from`), and mana in a pool names the words that its
  source had as it was made (`RememberedMana::words`), which the state keeps
  until no such mana is left. Guard: the tests in
  `vellum_rules_tests/tests/all/land_types/words_of_all/mana_made.rs`, and
  `Paying::accepts` and `Paying::rides` now take the words as an argument, so a
  new caller has to say whose they are.

- While `Lost in Thought` was being written, paying to ignore one copy of it
  would have left its creature unable to activate abilities as long as a second
  copy was on the battlefield, and one payment would have lifted the ban for
  every player. The ban on activating was first written as a condition on the
  ability, which the list of locked permanents never read for each permanent.
  The attack and activation bans now ask, for each permanent that makes them,
  whether the player ignores it (`ignoring::ignores`), as the ban on searching
  does. Guard: the scenario on `Lost in Thought` with two copies. No type makes
  a ban ask who ignores it.

- While `Floating Shield` was being written, sacrificing it would have given
  protection from nothing unless another card in the game read a chosen value,
  because only those cards made the game keep what a permanent that left had
  chosen. `Protection::SourceChosenColor` now sets `Capability::ReadsChosen`.
  Guard: the scenario on `Floating Shield`, in which no other card reads a
  choice. No type ties a read of a departed permanent to the capability that
  keeps it.

- `Fellwar Stone` could make green mana from an opponent's Forest although an
  effect had every land make black mana, and with `Damping Sphere` out it did
  not count the colorless mana that a land making two or more would make. CR
  106.7 says that what a permanent could produce takes "into account any
  applicable replacement effects", and `could_produce` read each ability as
  printed. It now runs each ability with {T} through the replacements that apply
  to its permanent, as the independent payment reference does. Guard:
  `what_a_land_could_produce_is_what_replacement_effects_leave_it` in
  `vellum_rules_tests`, as XMage and Forge have the same bug. No type tells the
  types an ability names from those it would make.

- While an effect changed the mana of lands, as `Mana Flare` does, a player with
  priority was not offered the ability of `Crystal Vein` that sacrifices it. A
  payment could still use it. A source that an effect changes leaves the plain
  list of sources, and priority then looked for a sacrifice with {T} only beside
  an ability that has a condition, a limit or a price. It now looks beside a
  live change too. Guard: the scenario about a sacrificed land in
  `vellum_cards/src/library/land_mana.rs`.

- Once a card in a graveyard could give permanents an ability, the card table
  accepted any ability there, also a static one, which the layers would apply
  only from their next run, and a mana ability with restricted mana. The check
  of emblems already refused those, and the check of cards in graveyards had its
  own copy of the list of changes, without that test. Both now ask
  `gives_an_ability`. Guard: `the_table_refuses_one_that_gives_a_static_ability`
  in `vellum_rules_tests`.

- Gorex, the Tombshell cast from a graveyard with Kotis, Sibsig Champion
  returned one of the lands exiled for Kotis's cost, because every card exiled
  while paying for a spell was linked to it. Only the cards that a cost printed
  on the spell exiled are linked now (CR 607.2q). The same cast could also exile
  so many creature cards for Gorex's own reduction that too few were left for
  Kotis's cost, since the choice was checked only against the mana. It now
  leaves what the other parts of the cost need (`Gives::beside_others`). Guard:
  `only_what_the_spell_itself_exiled_is_exiled_with_it` and
  `cards_another_cost_needs_take_nothing_off` in `vellum_rules_tests`.

- In a game in the `Large` layout, which keeps identical tokens in one slot, a
  player assigning a large stack of tokens to sectors (CR 704.5u) ran the game
  out of slots, because each token answered for was left in a slot of its own.
  Tokens in the same sector are alike, so they now share a slot again when none
  is free. Guard: `a_stack_larger_than_the_token_pool_is_assigned` in
  `vellum_rules_tests`. No type says that a loop over single tokens has to give
  their slots back.

- In a game in the `Large` layout, which keeps identical tokens in one slot,
  combat damage to one token whose own ability prevents it and removes that many
  +1/+1 counters, as `Protean Hydra` does, removed them from every token in the
  slot. An ability that removes one counter, or puts that many on its own
  creature, did the same. The change was made to the slot, and only counters
  that another permanent's ability puts were given to single tokens. Every row
  of `Prevented` now says whether the damage was combat damage to a stack, and
  `change_counters` splits off the tokens that were dealt it. Guard:
  `combat_damage_to_one_token_of_a_stack_removes_only_its_counters` in
  `vellum_rules_tests`. No type tells a slot from one token of the stack in it.

- With `Herigast, Erupting Nullkite` on the battlefield, `Patron of the Akki`
  could be cast for the emerge cost that Herigast gives it or with its Goblin
  offering, but never with both. Offering is an additional cost (CR 702.48a) and
  emerge an alternative one (CR 702.119a), so a player may pay both. A casting
  remembered one permanent that reduces its cost, so a cast with two was
  refused. It now asks for a permanent for each cost in turn, and the order of
  the choices says which cost each is for. Guard: the tests about a given emerge
  in `reducing_costs/offering.rs` in `vellum_rules_tests`. A cast that pays any
  other two such costs is still refused (`reduces_twice`), and no card has one.

- An effect that changes every target of a spell or ability changed nothing when
  the later targets had to belong to the target player, as those of
  `Yosei, the Morning Star` do, and that player had no others. Changing the
  player and the permanents together was legal, but
  `TargetChange::ChangeTheTarget` first asked whether each target could change
  while the others stayed. It now uses the search of
  `TargetChange::ChangeEveryTarget`, which looks for a complete change and
  already handled this, and the separate question is gone. Guard: the tests in
  `retarget_linked.rs` in `vellum_rules_tests` run both ways to change targets,
  and the scenarios of `Goblin Flectomancer` in the rules library cover "that
  player controls" and "from their graveyard".

- A player who cast `Radiate` on an opponent's spell that targeted a creature
  its controller controlled got an extra copy. Both target checks used the
  original spell's controller. `every_other` now checks the original and the
  copy using their respective controllers (CR 707.10d). Guard:
  `a_spell_for_its_controllers_creatures_gets_no_copy_from_an_opponent` in
  `vellum_rules_tests` checks the stack before the copy could fail to resolve.

- An object that assimilated the same permanent twice wrote the link between
  them (`Memo::AssimilatedWith`) twice, which stops a debug build and leaves two
  equal memos in a release build. `linked::link` writes a memo for every object
  it is given, whether or not that object has one. The assimilate instruction
  now links only what is not linked to its source yet. Guard: the assertion in
  `State::remember` refuses a duplicate, and
  `an_object_names_only_what_it_assimilated_itself` in `vellum_rules_tests` now
  assimilates one creature twice from one source.

- A first version of the choice of which cards to keep in a hand
  (`ChoiceEffect::KeepInHandDiscardRest`) picked them with `choices::pick`,
  which records a place in the candidate list. A state dealt to another player's
  view holds other cards there, so an AI search replaying the answer could keep
  other cards or find no card in that place. It now uses `choices::pick_shown`,
  which records the card. Guard: none. A pick does not say whether its
  candidates are hidden from other players, so no type or assertion tells which
  call is wrong.

- A trigger on damage dealt to its own creature ("whenever a creature deals
  damage to this creature") never fired, because the matcher asked a filter that
  can't name the ability's own permanent. The first scenarios also showed that a
  trigger that keeps the damage source keeps no player, so a spell's controller
  is recorded as the trigger's player instead. Guard: the two hand-written
  scenarios of `Tephraderm`.

- A cost that put several graveyard cards on the bottom of a library moved them
  one at a time, so "whenever one or more cards leave your graveyard" triggered
  once for each. It now moves them in one batch. Guard: the scenario on
  `Battlefield Scrounger` with `Teval, the Balanced Scale`. Nothing stops a new
  cost arm from looping over single moves.

- A mana ability that discards could eat cards owed to "discard X cards at
  random", and fewer than X were discarded while X stayed. The mana payment now
  rechecks the hand after each mana ability. No guard: the random-discard arm in
  `casting/parts/moving.rs` is reached only by spells, and no card makes the
  needed mana beside a tax in a scenario.

- A new instruction with a player was listed among the instructions with no
  operands, so checks that walk a card never saw its player. Guard: none, since
  the match forces each instruction into some arm but not the right one.

- With three untapped Plains, `Granite Shard`'s "{3}, {T} or {R}, {T}" was never
  offered. Whether an activation could be paid was asked only of the alternative
  with the least mana, {R}, although a spell's choice of costs already tried the
  others too. `some_choice_pays` now tries each alternative that the player has
  the parts for. Guard:
  `the_dearer_alternative_is_offered_where_only_it_can_be_paid` in
  `vellum_rules_tests`.

- A lasting replacement of a player's next draw can deal damage from the
  permanent that made it, but the game threw away the last known information of
  that permanent once it left, so the damage had no lifelink and no controller
  (CR 608.2h). The state now keeps it while the replacement is in force. Guard:
  the scenario "it deals the damage after it has left" of `Words of War`.

- Three new prompt purposes were added in the middle of `purposes!`, which
  renumbered every later purpose and so changed the hash of each game state with
  such a question pending. They are now at the end of the list. The purpose for
  a bid of life had the same fault and was moved to the end later. Guard: the
  test `purposes_keep_their_numbers` already catches this, but the landings left
  it to tip verification, so it did not stop either change.

- `Spectral Searchlight` and `Valleymaker` could not be activated while a cost
  was being paid, so a spell that only their mana could pay for was not offered.
  Their controller chooses who gets the mana, which no payment may decide, and
  they were left out of payments to keep it from deciding. The payer now
  activates them as they do any other mana ability with a choice, and is asked
  even where nothing else can pay. Guard: the payment reference now counts such
  abilities, so it disagrees with a payment that leaves one out.

- `Goblin Flectomancer` changed no target of a spell with two targets where two
  identical tokens were the only new targets. The large game layout keeps
  identical tokens as one object, and the search for a complete change counted
  it once. It now parts one token from the rest before it looks for the next
  target, as the choice itself does. Guard:
  `two_targets_can_move_onto_two_tokens_of_one_stack` in `vellum_rules_tests`.
  No type stops this class: an object does not say that it stands for several.

- A choice of one land for each basic land type offered one of two identical
  dual lands twice over, so the other could not be chosen and only one was
  destroyed. A pick collapses identical permanents into one answer without
  knowing that one of them is already chosen. `ChoiceEffect::ChooseOneOfEach`
  now collapses the chosen and unchosen permanents apart and uses
  `pick_prepared`. Guard:
  `an_identical_twin_can_be_chosen_for_the_second_land_type` in
  `vellum_rules_tests`. Nothing stops the next instruction that picks twice from
  the same permanents, because `pick` cannot tell that the picks are related.

- With `Master Warcraft` cast by another player, its caster was offered the
  picks that put the chosen creatures in attacking bands, and the active player,
  who declares the attack and so its bands (CR 702.22c), was never asked. The
  whole list of picks went to the player who chooses the attackers. That player
  now chooses creatures only, and the active player is offered the bands
  together with what each creature attacks. Guard: the tests about bands in
  `attack_chooser.rs` in `vellum_rules_tests`.

- With only an Island, a player could not activate the "{R/W}" ability that
  `Quicksilver Elemental` borrowed from `Figure of Destiny`, though it lets blue
  mana be spent as mana of any color. "{2/W}" took two mana, and an {R} beside
  an {S} could not be paid either. One cost can't say that three colors pay a
  symbol, so these symbols were left as printed. `SpendsToActivate::ways` now
  gives every cost that such a symbol stands for, and each payment tries them.
  Paying by hand now keeps the printed symbols, so what is left takes every mana
  it did before, and an ability with {S} under any such permission now asks for
  snow mana. Guards: the tests in `lent_by_target.rs` of `vellum_rules_tests`,
  and `check_ability_payments`, which now compares these payments with a match
  of the printed symbols to mana that may be of any color.

- When an opponent's `Mind Rot` made the caster of `Pure Intentions` discard two
  cards, two abilities went onto the stack, one for each card, so countering one
  with `Stifle` still returned the other card. The Oracle text gives one ability
  that returns both (CR 603.2c). `TriggerEvent::DiscardedByOpponent` was matched
  only card by card. It now has a batched form, matched once with all the cards
  that one instruction discards, and delayed abilities can wait for it. Guard:
  the scenarios of `Pure Intentions` count the abilities and counter the one.
  Forge confirms them, and XMage also triggers once for each card.

- La Forge, Thoughtful as Ever made no Faeries unless another card in the game
  triggered on counters. The engine raises the event of counters being put only
  in a game where something listens for it, and `Filter::PutCounterOnThisTurn`
  recorded who put them from that event without asking for it.
  `Tallies::listens` now asks for it. Guard:
  `each_player_puts_their_own_counter` in `vellum_rules_tests` plays with no
  card that triggers on counters.

- Soulshift X could return nothing above mana value 0.
  `Kodama of the Center Tree` counts its Spirits as it leaves, but a "dies"
  trigger did not carry that number to the stack as its X, which its target's
  filter reads. `bounds_by_carried` now includes `Amount::WerePermanents`.
  Guard: the card's scenario returns a five-mana-value card.

- A lasting replacement effect in the text of a card spliced onto a spell
  stopped the game with "the instruction is in the ability it came from". The
  effect is stored by its place on a card, and the code looked for it on the
  spell, whose own text doesn't have it. `Resolution::text` now names the card
  whose text is running, and every instruction that stores such a place uses it,
  as does the source of the effect. Guard:
  `a_spliced_cards_lasting_replacements_apply` in `vellum_rules_tests`.

- A lasting change to the damage that one target deals accepted no damage,
  because the target was no longer known when the damage was dealt. No written
  card said this before `Overblaze`. The effect now keeps the object. Guard: the
  two scenarios of `Overblaze`.

- A spell that returns "up to three target creature cards of the creature type
  of your choice", `Aphetto Dredging`, could ask for a creature type with no
  types to answer: with no creature card in the graveyard, in a game where a
  card prices spells by their targets (`Terror of the Peaks`). Each type offered
  had to leave a target that could be paid for, though "up to" needs none. That
  test now applies only where a target is required. Guard: the scenario "Aphetto
  Dredging is cast with no creature card while targets are priced".

- The name of a spell cast this turn was forgotten once its caster left the
  game. Each name is now noted on the player who cast the spell, so that a card
  can ask about one player's spells, and every effect on a player ends as they
  leave. In a three-player game `Twinning Glass` then no longer found the spell.
  `State::end_effects_of_departed` now keeps these notes until the turn ends, as
  it does the notes of damage. Guard:
  `a_name_is_the_casters_and_outlasts_their_leaving` in `vellum_rules_tests`.

- Game states with an existing prompt pending could hash differently after the
  engine added the prompt for paying extra mana for counters. Inserting
  `Purpose::PayMoreForCounters` in the middle shifted the numbers used to hash
  later purposes. The new purpose is now last. The existing
  `purposes_keep_their_numbers` test checks the order.

- `Perplex`'s question named its destination in the second place of the prompt,
  not the first, so a player holding three cards was asked to exile them, not to
  discard them. Guard: the `counter_unless_hand` rules tests assert the prompt's
  destination and count. No type stops this class: both places are a `Place`.

- With `Djinn Illuminatus` and no blue mana, `Gitaxian Probe` was offered no
  replicate, and with blue mana its caster could not pay life for the
  replicates. The granted cost repeated a Phyrexian symbol as a plain one of its
  color. The caster is now asked how many of the repeated symbols are paid with
  life, and `owed` counts that life. Guard:
  `granted_replicate_is_paid_with_life_where_no_mana_pays_for_its_phyrexian_symbol`
  in `vellum_rules_tests`. No type stops this class: a cost is a count of
  symbols, and adding two costs does not say that a choice is still open.

- With two permanents that each give a spell replicate, one of them sacrificed
  for that spell, the copies could be those paid for with the permanent that had
  left. The spell remembered how often each replicate was paid and not which
  permanent gave it, and triggered the first payments. `Memo::GrantedReplicate`
  now holds the permanent beside the count, so a payment can't be recorded
  without it. Guard:
  `the_granted_replicate_whose_source_stayed_is_the_one_that_copies`.

- An instruction that chose its objects by comparing them with what the
  ability's cost took compared them with nothing. `Sanguine Praetor` ("Destroy
  each creature with the same mana value as the sacrificed creature") destroyed
  the creatures of mana value 0. The engine records what a cost took only when
  `Objects::names_paid` says that the ability reads it, and that function did
  not look inside the filter of `Objects::All`, `Objects::InZoneOf` or
  `Objects::Matching`. It now does. Guard:
  `every_reference_to_what_a_cost_took_is_counted` in
  `vellum_cards/tests/paid_targets.rs` compares its answer with a walk of every
  written ability, and the scenario of `Sanguine Praetor` plays the case.

- A mana ability whose cost is {T} alone and that is activated only as an
  instant was still tapped by the payment solver, which would have tapped
  Spectral Searchlight by itself and skipped its choice of a player. The
  predicates that say what the solver taps did not read the ability's timing,
  and every earlier such ability had a cost beyond {T}. `is_simple` and
  `is_planned` now read it. Guard: the payment reference, which already left
  such abilities out, disagreed in Spectral Searchlight's generated scenarios.

- Ink-Treader Nephilim made no copy for a creature that the spell could target
  but the Nephilim's controller's copy could not, as "destroy target creature an
  opponent controls" cast by an opponent does. What a spell "could target" was
  asked from the side of the copies' controller. It is now asked from the
  spell's controller's side. No type stops this class: the guard is the scenario
  "an opponent's spell copies to the creatures that it could target".

- "Change the targets" tried every combination of new targets before answering,
  which takes exponential time with many targets, and refused two linked
  "another target" choices that trade places. It now stops at the first complete
  change and ignores what a later target names, since that changes too. No guard
  stops this class.

- A search for up to four cards of any kind with different names, which an
  opponent splits, made the player find as many as they could. The search read
  "any kind" as a search that can't fail to find, though different names are a
  quality (CR 701.23b). No type stops this class: the guard is the scenario
  "Gifts Ungiven that finds one card puts it into the graveyard".

- `Candles' Glow`'s shield of 3 damage was never used up, so it prevented all
  damage to its target for the turn and gained that much life. A shield that
  does something for what it prevents was built only for shields of all damage,
  and so skipped the step that uses up an amount. It now goes through that step.
  Guard: the card's scenario "A second Shock gets only what is left of the 3
  damage prevented".

- A shield on what two or more targets would deal prevented nothing.
  `Soul Parry` with two targets let all the damage through, because a shield on
  what deals the damage was made only when the instruction named exactly one
  permanent. Each target now has a shield. Guard: `next_damage_event::by_source`
  in `vellum_rules_tests` prevents the damage of both of two targets and not
  that of a third creature.

- Cylian Sunsinger that left the battlefield before its ability resolved gave
  nothing to the other creatures with its name. `Filter::SameNameAs` of the
  ability's own source read only a source that was still where it had been. It
  now reads the name from the source's last known information, and a game with
  such an ability keeps that information. A countered spell with ripple reads
  its name the same way. No type stops this class: guards are the scenarios "A
  Cylian Sunsinger that has left still pumps its namesakes" and "Ripple still
  finds the spell's name after the spell is countered".

- `Merciful Mandate`, cast in the beginning of combat step, offered to end the
  combat phase and then did nothing. The effect asked `combat::in_combat`, which
  is true only once attackers may have been declared. It now asks which phase
  the step belongs to, and ends the effects that last until end of combat itself
  when the turn plan would not. Guard:
  `ending_the_combat_phase_before_attackers_skips_the_declaration` in
  `vellum_rules_tests`. No type tells the two meanings of combat apart.

- A card that can be cast only from its owner's graveyard, as Haakon, Stromgald
  Scourge, was offered to another player that an effect let cast it from there,
  because the check compared the zone and not whose graveyard it was. It now
  compares both. Guard:
  `an_opponents_card_is_not_cast_though_an_effect_permits_it`. No type stops
  this class: a zone does not say whose it is.

- Jhoira's Timebug asked whether to adjust a time counter, then which adjustment
  to make. The optional instruction and the choice between instructions each
  opened a prompt. When the same player makes both choices, the instruction
  chooser now offers Decline. The Timebug scenarios exercise adding, removing,
  and declining in a single choice, and the prompt sequence check catches a
  redundant question before that choice.

- Seven tokens dealt 56 damage instead of 14 after a spell triggered all seven
  of their abilities and then had them each deal damage again. Each trigger's
  power read multiplied the power of its own source by the stack size. An amount
  now reads one token when it refers to the ability's own source.
  `a_token_of_a_stack_that_deals_damage_itself_deals_it_once` checks the total
  from both the individual triggers and the spell.

- Splicing a card whose cost has an opponent gain life, together with one whose
  splice cost sacrifices or returns a permanent, crashed the engine: the check
  of parts that move objects listed the new part as unsupported. A spliced tap
  cost was also missing from mana planning, which read the face's parts alone,
  so a mana creature the splice needed could be tapped for mana. Both were found
  in review before landing. Guard: `splice::cost_parts` is now what planning
  reads, and `vellum_rules_tests/tests/all/splice_costs.rs` covers both.

- In a game in the `Large` layout, which keeps identical tokens in one slot, a
  player who controlled two identical Jace tokens and empowered Jace put the
  loyalty counters on both. The instruction took the only candidate slot without
  asking for a choice, and only the choice (`choices::pick`) splits one token
  off a stack. It now always goes through `choices::pick`, which answers a
  choice with one candidate by itself. Guard:
  `one_token_of_a_stack_gets_the_counters` in `vellum_rules_tests`. No type
  tells a slot from one token of the stack in it.

- The kernel layout test saw `Memo::ExileViewers` hash as 97 instead of 96.
  Inserting `AttackedOrBlockedSinceUpkeep` before it shifted the hash number of
  every later variant because the derived hash uses declaration order.
  [`60de04f67e`](https://github.com/thurn/vellum/commit/60de04f67ef53fb44036c8e96286512e126ed5c3)
  moves the new variant to the end. The `layout_contract` test now checks every
  memo number from 29 through 113.

- Zealot il-Vec dealt no damage when it left before its attack trigger resolved.
  The instruction for damage from a group of permanents could no longer find it.
  [`81969033d7`](https://github.com/thurn/vellum/commit/81969033d7080fdc4f1c663c3993c311d6409f63)
  uses the source's last known information when it deals its own damage. The
  departure test compares the damage and life gained with lifelink before and
  after the source leaves.

- A static ability that lends the abilities of permanents with a counter kept
  what it lent when the counters changed. A Forest that is a creature, for
  example, gave the borrower no mana ability when it got its first +1/+1
  counter. The layers list what an effect reads, so that a change in it marks
  their results stale, and that list left out the filter of the permanents that
  lend (`Modification::Lend`). `affected_mentions` now reads that filter as well
  as the one of the permanents an effect applies to. Guard:
  `a_forest_lends_its_mana_ability_while_it_has_a_counter` in
  `vellum_rules_tests`. No type ties a filter to the inputs it reads.

- With `Rain of Gore` on the battlefield, `Exquisite Archangel` still raised its
  controller's life total as they would lose the game. A gain is replaced only
  when a spell or ability of the player who gains the life causes it, and the
  engine named that spell or ability only while one resolved. It now names the
  permanent's controller there too, and wherever the replacement effect of an
  ability that is on no stack has a player gain life (`life::gain_by`,
  `interpret::resolve_apart`). Guard: the `Rain of Gore` scenario with the
  Archangel. No type makes a new caller of `life::gain` say what causes the
  gain.

- `Circle of Solace` prevented the damage of a whole stack of identical
  attacking tokens instead of one token's. A shield that prevents the next
  damage took all the damage it was offered, and the damage of a stack is
  offered in one amount. Such a shield with no chosen source now takes one
  token's share and the rest is dealt. Guard:
  `a_shield_from_creatures_of_a_type_prevents_the_damage_of_one_token`. No type
  says that an amount of damage belongs to several sources.

- A player with three `Force Bubble`s was offered only two of them as the one to
  take the counters. The choice between damage replacements held a fixed number
  of places for each kind of effect. Every ability that puts the counters on its
  own permanent is now offered. Guard:
  `one_of_three_enchantments_takes_all_the_damage`. A new kind of replacement
  whose copies differ needs a test with three copies.

- In a combat with banding, an attacker with trample blocked by a stack of
  identical tokens could send all but one damage past them. The exact division
  of damage counted lethal damage to the stack as that to one token. It now
  counts each token, as the ordinary division does. No type stops this class: a
  slot that stands for several creatures looks like one that stands for a single
  creature, so a sum over combatants has to ask for its multiplicity.

- While `Chorus of the Conclave` and `Djinn Illuminatus` were being written, the
  prompt for how much to pay offered the wrong greatest number. After a
  Phyrexian payment that needed no question it offered only 0, it ignored cost
  reductions, and in a game where targets change what a spell costs it had no
  limit. The payments were added to a total that had already been worked out,
  and one place settled only the printed replicate. `extra_payments::most` in
  `vellum_rules/src/casting/` now tries each number on a copy of the game with
  the full cost calculation, and every place goes through
  `settle_optional_payment`, whose match must name each step. Guard: the
  `extra_payments` tests in `vellum_rules_tests`.

- In the same work, a replicate from `Djinn Illuminatus` still copied a spell
  that the Djinn had been sacrificed to pay for, and a copy of a creature spell
  lost the counters paid for with `Chorus of the Conclave`. Guard: the same
  tests. No type makes a new memo of what a spell's caster paid follow the
  spell's copies.

- With `Sasaya's Essence`, two lands with one name that each sacrifice
  themselves for {R}{W} could pay {R}{R}{R}{R}{W}. The payment planner tries a
  plan on a copy of the state when a sacrifice changes a counted amount, and it
  took the missing mana from the first color of the plan, even mana that the
  land makes itself. It now takes only what was added for the other lands
  (`recount::kept`) and refuses the plan when that is not enough. A payment by
  hand also offered a first step that left the rest unpayable, because
  `floats_first` did not know that an effect can count a land's namesakes.
  Guard: the tests in `namesakes/mana.rs`, which pay with each land sacrificed.

- `Flickerform` would have returned a creature that `Swords to Plowshares`
  exiled in response to its ability, and an ability activated twice could strand
  the Auras in exile. The delayed ability looked for the enchanted creature's
  card in exile and did not ask which effect had put it there. It now carries
  the card only if the exiling instruction of the same ability moved it. Guard:
  the two `Flickerform` scenarios with a response and with two activations. No
  type tells an object this effect moved from one that something else moved the
  same way.

- "The next time that creature would deal damage this turn, prevent that damage"
  (`Dazzling Reflection`) prevented what the creature dealt to only one
  recipient. The rest of what it dealt at that time, as with trample or an
  ability that damages each player, was dealt as usual, because the shield ended
  at the first recipient it was asked about. All that one source deals at one
  time is one instance of damage (CR 615.8), so such a shield now ends once all
  the damage of that time has been replaced (`Prevented::used_up`). Guard:
  `prevented_by_a_target` in `vellum_rules_tests` damages each player at once,
  with and without an effect that follows. No type tells a shield about a source
  from one about a recipient.

- `Jester's Scepter` countered nothing. Its "if it has the same name as that
  card" compares a name with the card its cost took, and `Ability::names_paid`
  counted only a comparison of card types, so the engine neither recorded the
  card nor refused the definition. It now counts every filter that compares with
  such an object. Guard: `every_reference_to_what_a_cost_took_is_counted` in
  `vellum_cards`' tests compares `names_paid` with a walk of every card.

- An ability that costs mana and puts a card from exile into its owner's
  graveyard, as `Cryptic Cruiser`'s does, moved the card before its mana was
  paid. Where the card was a random one of a face-down pile, its player saw it
  while they still chose which lands to tap (CR 406.4). Such an ability now pays
  its mana first. Guard: `a_hidden_card_is_seen_only_once_the_mana_is_paid` in
  `vellum_rules_tests`. No type orders the parts of a cost.

- The game crashed when a player conceded while another player was choosing a
  card type for the conceding player's `Storage Matrix`. The open question named
  the permanent that asked by its place in a list, and the permanent had left
  with its owner. The question now keeps the permanents already answered, asks
  for the next one still there and closes itself when none is left. Guard: the
  `untap_type` tests in `leave_questions`, where the asking permanent leaves
  before, between and after the answers. No type stops a question from naming an
  object that can leave while it is open.

- A Sliver sacrificed for a cost while `Pulmonic Sliver` was on the battlefield
  went on top of its owner's library without asking its controller. An action
  runs where it can stop for a question only when `payment_may_ask` says that
  its payment may ask one, and that did not know of the new replacement; a run
  that can't stop takes the first answer. `payment_may_ask` now asks
  `death_may_ask`, and the choice of the legend rule runs the same way. Guard:
  the tests in `granted_library_top.rs` for a sacrifice and for the legend rule.
  No type yet stops a replacement that asks from being met by a run that can't.

- Three 1/1 tokens in one stack still dealt 2 damage to a player whom Gisela,
  Blade of Goldnight halves damage to, when a shield had prevented 1 of their 3
  damage first. `remaining::half` divided what the stack dealt by the number of
  tokens, rounded down, and never halved the remainder. It now halves the tokens
  that deal 1 more apart from the others. Guard: the test
  `each_token_of_a_stack_halves_what_it_still_deals`. No type can stop it, since
  a stack's damage is one number once a shield has taken some of it.

- `Pardic Firecat` and `Diligent Farmhand` in a graveyard were never counted by
  `Flame Burst` and `Muscle Burst`. The rules look for such cards only in a game
  with `Capability::CountsAsNamed`, and nothing gave a game that capability, so
  the check was always skipped. The rule change that says it
  (`Governed::CountedAsNamedBySpell`) now gives it. Guard: a scenario on each of
  the two cards casts the real spell, and `counted_names.rs` in
  `vellum_rules_tests` covers the cases that must not count. No type stops a
  capability from being read and never given. The fault was found before the
  cards landed.

- Casting a copy of a card made Null Profusion draw and could make Search the
  City trigger. The play trigger treated every spell as a card. Play triggers
  now distinguish cards from spells, and the Null Profusion scenarios cover both
  an ordinary card being played and a cast copy that still triggers Pia Nalaar,
  Consul of Revival.

- `Storm Entity` entered with one +1/+1 counter too many when another player had
  taken control of its spell. "Each other spell cast this turn" left the spell
  out only when its controller had cast it (`Condition::Cast`), so the spell
  counted itself. The amount now leaves it out when any player cast it. Guard:
  the `Storm Entity` scenario that takes the spell with `Invert Polarity`. No
  type stops an amount about any player from asking a question about the
  controller.

- A fetched Steam Vents entered tapped without asking its controller to pay two
  life. Only playing a land asked, and the engine treated a missing answer as a
  refusal. The entry replacement now asks when no answer came with the land and
  charges each payment before asking about the next land. Test entry choices
  both on a normal play and when an effect moves several cards at once. The
  Steam Vents scenarios cover searches, returns and insufficient life.

- `Seht's Tiger`'s "you gain protection from the color of your choice until end
  of turn" stopped the game with a panic when it was the only thing an ability
  did. The ability asks for a color as it resolves, but `Effect::asks` in
  `vellum_card` answered that no rule change ever asks a question.
  `Faith's Shield` hid the fault, because another instruction beside it does
  ask. `Effect::asks` now answers yes for this rule change. Guard:
  `resolution.rs` in `vellum_rules` refuses a question that was not declared,
  and `Seht's Tiger`'s generated scenarios resolve the ability alone. The fault
  was found before the card landed.

- While `Cephalid Snitch` was being written, the game crashed when it targeted a
  creature that had protection from its own colors. A creature that loses
  protection from one color keeps a record of the effect that took it, but the
  layers name the source of a resolved effect only for a list of changes
  (`list_resolved` in `vellum_rules/src/continuous/layers/stored.rs`), and the
  new change was not on it. Guard: `protection_from_own_colors` in
  `vellum_rules_tests`. No type ties a change that writes such a record to that
  list, so another new change can miss it.

- While `Nefarious Lich` was being written, damage that can't be prevented was
  dealt instead of exiling cards. Its replacement was listed among the effects
  that only prevent damage, which that damage skips. `only_prevents` in
  `vellum_rules/src/replacement/damage/modifiers.rs` now names that list. Guard:
  the card's scenario with `Leyline of Punishment`, which the oracles also play.

- The land or creature that `Eternal Dominion` found in an opponent's library
  entered under that opponent's control. A search of a named player's zones put
  each card it found onto the battlefield under its owner's control, although
  the instruction gives it to the player searching (CR 110.2a). It now does.
  Every earlier card with such a search looks in its own controller's zones, so
  none was wrong. Guard: `Eternal Dominion`'s scenario, and its generated ones,
  which XMage and Forge also play.

- `Nightmare Incursion` left its target's library unshuffled when its caster
  controlled no Swamp. A search of a named player's zones for X cards stopped
  before the search and the shuffle when X was 0, while a search of your own
  library already went on. Both now search and shuffle for a counted or chosen X
  of 0. Guard: `Neverending Torment`'s scenario with an empty hand, in which
  `Cosi's Trickster` triggers on the shuffle. The fault was found while
  `Neverending Torment` was being written.

- Each rollout that resolved Cabal Therapy allocated on the heap. Every choice
  of a card name was added to a list of the names chosen in the resolution,
  which only Conundrum Sphinx's "has the name they chose" reads. The list is now
  kept only in a game with a card that reads what was revealed
  (`Capability::ReadsRevealed`), as the list of revealed cards already was.
  Guard: `engine/crates/vellum_bench/tests/allocations.rs`, whose Deadguy Ale
  against Doomsday rollouts must allocate nothing. No type stops a new list in
  `Registers` from being filled in a game that never reads it. The list was
  added in 152241a884.

- `Dichotomancy` would have put one Grizzly Bears onto the battlefield for two
  tapped ones, because its second search of the opponent's library could find
  the same card again. A search inside "for each" that leaves its card in the
  library skips what the earlier ones found, but only a search of your own
  library (`Effect::Search`) did so. A search of several zones, or of another
  player's library (`Effect::SearchZones`), now does too. It was found before
  the card landed. Guard: the card's scenario with two tapped creatures of one
  name. No type makes the two search instructions share the rule.

- While `Agonizing Memories` was being written, its caster was asked to order
  two cards the engine thought they no longer knew. A card put from a hand into
  a library unrevealed is forgotten, with the rest of that hand, by everyone but
  its owner, even by the player who chose it. The new placement now has that
  player look again at what they knew. Guard: the debug assertion that a player
  asked to order cards knows them, which the card's generated scenarios reach.
  No test reads that they still know the rest of the hand, and no type stops
  another effect that moves a chosen card out of a hand from forgetting it.

- "Skip the untap step of that turn" on an extra turn did nothing: the player
  untapped as usual. The kernel turns on the check for skipped steps
  (`Capability::TurnStructure`) only in a game with a card that needs it, and it
  did not look at the rule that an extra turn brings with it.
  `changes_turn_structure` in `vellum_kernel` now reads the rules an instruction
  starts beside its own (`Effect::shared_rules`). Guard: the generated scenario
  of `Savor the Moment` that goes into the extra turn, which XMage and Forge
  also play.

- `Lurebound Scarecrow` was sacrificed as soon as it entered, even if you
  controlled a permanent of the chosen color. `Ability::walk`, which finds what
  a game's cards read, left out the condition of a state trigger. The game then
  did not keep chosen values for that condition to read, and the condition
  matched no permanent. The walk now visits it. Guard: the card's scenario
  checks that nothing triggers while a green creature is there. No type makes
  the walk visit a new part of a trigger.

- A creature that became a copy of `Lurebound Scarecrow` was sacrificed at once.
  A copy has no chosen color, no permanent matched the missing color, and so
  "you control no permanents of the chosen color" was true. A state trigger
  whose condition reads a choice that its source never made now doesn't trigger
  (`reads_an_unmade_choice` in `vellum_rules/src/stack/trigger/state.rs`), for
  every kind of choice. Guard: the card's scenario with `Mirrorweave`.

- A land that `Ultima, Origin of Oblivion` had blighted still made only {C}
  after it phased out and in, because its counter stayed. An effect "for as long
  as" that tracks a permanent ends when the permanent phases out (CR 702.26f),
  but phasing ended only the effects bound to a tapped permanent or to a source.
  It now ends every effect whose duration follows the permanent it is on. Guard:
  `phasing_out_ends_the_effect_though_the_counters_stay` in
  `engine/crates/vellum_rules_tests/tests/all/counter_durations.rs`. No type
  makes a new duration of this sort name itself in `State::end_held_by_phasing`.

- A player whose next draw two other players had each replaced with the same
  card was never asked which effect applies first (CR 616.1), and the first
  always did. The choice showed both effects as the same object, so the second
  was dropped. Each is now shown as the card its own player owns. Guard:
  `a_player_whom_two_others_hijack_chooses_who_draws` in
  `engine/crates/vellum_rules_tests/tests/all/each_draw_replaced.rs`.

- `Soulblast`, as first written, would have dealt 1 damage for a whole stack of
  identical tokens: the total power of the creatures a spell's cost sacrificed
  counted each slot once, and a `Large` game keeps identical tokens in one slot.
  Only costs that split one token off a stack had summed powers this way before.
  The sum now multiplies by each slot's multiplicity. Guard: the scenario
  "Soulblast counts every token it sacrifices". No type stops another sum over
  slots from forgetting the multiplicity.

- `Battletide Alchemist`'s controller was not asked whether to prevent the
  damage a pain land deals as it is tapped for mana, and the damage was
  prevented in their name. A mana ability ran without a way to stop for a
  question about damage, and such a run takes the first answer, which was yes. A
  game with an optional prevention now runs its mana abilities and its payments
  so that they can stop (`run_asks::prevention_may_ask`). Guard:
  `the_damage_of_a_mana_ability_is_asked_about` and
  `the_damage_of_a_land_tapped_for_a_spell_is_asked_about` in
  `prevented_counted.rs` in `vellum_rules_tests`. No type says which runs can
  stop. The fault was found before it landed.

- `Weight of Conscience`, made to cost mana by another card, could be activated
  when the only creatures that could pay its tap were also the only source of
  that mana. The search that keeps permanents back from the mana knew only costs
  that tap a number of them, and not two that share a creature type. It now
  tries each such pair. Guard:
  `a_creature_taps_for_the_mana_or_as_one_of_the_pair` in `tap_sharing_type.rs`
  in `vellum_rules_tests`. The fault was found before it landed.

- The Elves of `Gilt-Leaf Ambush` did not gain deathtouch when its controller
  won the clash. "Those creatures" names what the instruction before acted on,
  and the clash, which acts on no object, replaced the two tokens with nothing.
  A clash now leaves "those" as they were. Guard: the scenario "Gilt-Leaf
  Ambush's Elves have deathtouch after a won clash". No type says which
  instructions leave "those" alone.

- A player attaching Equipment as an ability resolved, as Gilgamesh,
  Master-at-Arms has them do, was offered creatures with protection from it.
  Choosing one did nothing, though a player can't choose an impossible option
  (CR 608.2d). `possible_hosts` in `vellum_rules/src/interpret/choose.rs` now
  offers only what the attachment can go on. Guard: every `Purpose::AttachTo`
  choice goes through it, and the scenario "Nettlevine Blight can't be put on a
  creature with protection from black".

- An ability that read the mana value of its own source read 0 once that source
  had left the battlefield, unless the source had been a spell. No card in the
  repository showed it: the first two were `Fleshwrither`, which its own cost
  sacrifices, and `Drift of Phantasms`, which its own cost discards.
  `Amount::ManaValue(Objects::This)` now reads the source's last known
  information (CR 608.2h) as its power and toughness did. Guard: the scenarios
  of those two cards in `swaps_and_mana_value_searches.rs` in `vellum_cards`,
  whose mana values are 4 and 3. No type stops a new amount from leaving out a
  source that has left.

- `Triton Tactics` did not tap a creature, or keep it from untapping, if the
  targeted creature that blocked it had died before the end of combat. The
  delayed ability asked what its carried creatures had blocked through the
  objects still in the zone, which leaves out one that has left. It now asks
  about every carried reference. Guard: the card's two scenarios with a blocker
  that dies. No type stops another reading of a departed object's past from
  going through the current objects.

- A creature whose multikicker cost was paid counted as never kicked once it
  left the battlefield, so its "when this creature enters" ability did nothing.
  Killing Deathforge Shaman in response to its trigger stopped all of its
  damage. The rules use the creature's last known information (CR 608.2h). The
  ability read the number from the creature, and only squad's ability kept a
  copy of it. Now every enters ability that counts the kicks of its own creature
  keeps the number as it triggers (`Ability::counts_kicks_as_it_enters`). Guard:
  the scenario "Deathforge Shaman killed in response still deals 6 for its three
  kicks" in `engine/cards/cards_2010/wwk/deathforge_shaman.rs`. No type covers a
  new amount that is read from a source which may have left.

- A kicked Comet Storm could reach a target question with no answers. A spell
  with one target for each kick had its number of kicks priced with one target
  only, so a tax on targeting a permanent that the last kick forced it to target
  made the chosen number unpayable. Each number of kicks is now priced with that
  many targets. Guard:
  `kicks_stop_where_the_targets_they_force_cant_be_paid_for` in
  `engine/crates/vellum_rules_tests/tests/all/kicked_targets.rs`. The fault was
  found before it landed.

- The engine panicked with "a decision with no candidates" for "X target cards
  from target player's graveyard" when a player's graveyard held fewer than X
  cards: X and the player were checked without the later spec. X is now limited
  to what one legal player's graveyard holds, and only such players are offered.
  Guard: `x_cards_come_from_a_graveyard_that_holds_x` in
  `engine/crates/vellum_rules_tests/tests/all/graveyard_targets.rs`.

- The engine panicked with "a body asked a question without declaring that it
  pauses" when a reveal put the rest on the bottom "in any order":
  `Effect::asks` did not name it. Guard:
  `the_rest_is_put_on_the_bottom_in_an_order_its_player_chooses` in
  `engine/crates/vellum_rules_tests/tests/all/reveal_until.rs`.

- The reference check of granted abilities failed for a grant to permanents
  "attached to" a set of permanents, which it read as attached to nothing while
  the layers read the host. It now reads the host. Guard:
  `an_aura_on_your_permanent_is_granted_umbra_armor` in
  `engine/crates/vellum_rules_tests/tests/all/shields.rs`, which runs the
  reference.

- `Monstrous Step` stopped forcing a block when its first target became illegal
  before it resolved, though the second target still has to block that creature.
  The rule change read the attacker as a target that the effect acts on, and an
  illegal target is left out of those. The requirement is on the blocker alone,
  so a requirement to block now names the attacker while it is the same
  creature. Guard: the `illegal_attacker` test in `vellum_cards`, in which
  `Feral Contest`'s attacker gains protection from green, as its ruling
  describes. Both oracles get it wrong, so it is no scenario of the card file.

- `Kazuul, Tyrant of the Cliffs` made no Ogre when a creature attacked a battle
  that its controller protects. Its trigger looked for a creature attacking you
  or a planeswalker you control, which leaves out the battle, though you are the
  defending player then. It now asks `Condition::IsPlayer`, "if you're the
  defending player". Guard: the card's scenario with a protected Siege, and the
  text renderer, which says "you're the defending player" only for that
  condition. The card's old wording exception is gone.

- A creature that says "If X is 5 or more, it enters with an additional X +1/+1
  counters on it" never got the additional counters, whatever X was. The
  condition of an entering replacement was read as if X were 0. It now reads the
  X chosen for the spell that becomes the permanent. No implemented card had
  such a condition. Guard:
  `a_condition_on_x_reads_the_x_of_the_spell_that_enters` in
  `engine/crates/vellum_rules_tests/tests/all/entry_conditions.rs`.

- A stack of identical tokens with "Activate no more than three times each turn"
  was planned for three mana from each token, but the payment took a new token
  off the stack for every activation and used each once. Two tokens could then
  be asked for a fifth activation that neither had left. A token taken off a
  stack is now used until its limit is reached before the next one is taken.
  Guard: `each_token_of_a_stack_makes_mana_three_times` in
  `engine/crates/vellum_rules_tests/tests/all/mana_stacks.rs`, and
  `State::mark_limited_use` asserts that a use is left.

- A cost that taps creatures with total power N, but is not crew or saddle,
  counted "crews Vehicles as though its power were 2 greater", and a creature
  with negative power could be tapped for it without lowering the total. Every
  such cost was read as crew's. The ability now says which of the three it is, a
  creature adds only its own power to an ordinary cost, and one with negative
  power is not offered. Guard:
  `a_cost_that_is_not_crews_counts_a_creatures_own_power` and
  `a_creature_with_negative_power_does_not_pay_a_total` in
  `engine/crates/vellum_rules_tests/tests/all/crew_ban.rs`. The fault was found
  before a card with such a cost landed.

- Several copies of an ability whose source has wither or infect resolved as one
  in the `Large` layout even where an effect replaces counters, so "that many
  minus one" applied once to all of them instead of once to each. Such copies
  now resolve one at a time. No guard: no type links the damage of a source to
  the counters it puts, so the condition in `stack/batch/mod.rs` names both.

- In a game with many objects, several alike creature tokens could convoke for
  one mana only, so a spell that they could pay for was not offered. Alike
  tokens share one slot there, and the count of what objects can pay read each
  slot as one object. It now reads how many tokens the slot holds. Guard:
  `stacked_tokens_pay_for_conspire_and_convoke_the_spell` in
  `engine/crates/vellum_rules_tests/tests/all/given_conspire.rs`.

- A spell with convoke or delve was not offered with conspire unless mana alone
  could pay for it, although four red creatures can convoke a red spell that
  costs {2} and conspire it. Where mana could pay, convoke could tap a creature
  that conspire still needed. The check of the whole cost counted no payment by
  objects, and convoke did not know of the parts of a cost that are paid after
  it. `casting::parts::kept` now names the creatures that such a part taps, and
  convoke, improvise, waterbend and delve leave them alone. Guard: the convoke,
  delve and token stack tests in
  `engine/crates/vellum_rules_tests/tests/all/given_conspire.rs`.

- When a creature died to state-based actions while two replacement effects
  applied to it, such as one that exiles it and one that puts it into its
  owner's library, its owner was not asked which applied, and the first was
  taken. A check of state-based actions could stop for a question only when a
  player was about to lose the game. It now also can when a permanent with such
  a replacement is on the battlefield and something is about to be put into a
  graveyard. Guard: `a_dying_creatures_owner_chooses_between_it_and_an_exile`
  and `creatures_that_die_to_state_based_actions_are_arranged` in
  `engine/crates/vellum_rules_tests/tests/all/put_on_bottom_instead.rs`. No type
  stops the class, because a run that can't stop takes the first answer by
  design.

- The client panicked when Flameblast Dragon attacked. Smart stops checked
  whether its controller could pay for the trigger before they chose X. The
  check now prices the minimum payment and preserves mana restrictions. Guard:
  `smart_stops_check_the_minimum_payment_before_x_is_chosen` in
  `engine/crates/vellum_session_tests/tests/pointless_targets.rs`.

- The rules crate stopped compiling on the shared branch: one change split the
  "can't cause you to discard cards or sacrifice permanents" question into one
  for sacrifices and one for discards, while another added a call to the old
  name. The optional discard-or-sacrifice payment now asks the question that
  matches the way being paid, so a rule about sacrifices alone stops no discard.
  Guard: the compiler reports the missing name, and the `clippy` check builds
  the crate before a change lands; why both reached the branch is not
  established.

- An ability of a creature that had died, naming "each creature it blocked this
  combat", named no creature. `Objects::BlockedEarlierBy(This)` looked the
  blocker up as a current object, and a dead blocker is none. It now reads the
  blocks of the ability's source as it last existed. Guard:
  `Cathedral Membrane`'s scenario, in which it dies blocking. No type tells a
  reference that needs a current object from one that needs last known
  information. The fault was found before it landed.

- A spell that a player cast from an opponent's hand, as some effects let them
  while they resolve, counted as cast "from your hand": it rebounded, "if you
  cast it from your hand" held, and a ban on casting "from anywhere other than
  your hand" let it through. The rules compared the zone alone and not whose
  hand it was. `State::cast_from_own` and `played_from` in
  `engine/crates/vellum_rules/src/continuous/rule_change/zone.rs` now ask the
  owner too. Guard: `an_opponents_hand_is_not_your_hand` and
  `a_rule_about_other_places_than_your_hand_reaches_an_opponents_hand` in
  `engine/crates/vellum_rules_tests/tests/all/their_hand.rs`. No type covers a
  new reader of `State::cast_from`.

- With K'rrik, Son of Yawgmoth, a player could be offered a larger X for Crypt
  Rats than they could pay for, and then be asked to pay more life than the cost
  has {B} symbols. The mana for an {X} that only black mana pays for is counted
  as black symbols, and the offers of life took those for {B}. They now leave
  out the symbols that stand for X (`symbols_of_x`). Guard: the scenarios
  "K'rrik does not let life pay for the X of Crypt Rats" and "life pays for {B}
  under K'rrik but not for X".

- Ral Zarek's last ability could trigger abilities that care about winning a
  coin flip. Oracle text counts heads without anyone winning a flip. The coin
  instruction now distinguishes counting faces from winning flips. The
  `counting_heads_does_not_win_flips` test checks both outcomes.

- When several identical tokens had dealt a creature damage and one of them was
  then equipped, that token was no longer taken for a source of the damage, so
  "whenever a creature dealt damage by equipped creature this turn dies" did not
  trigger. Identical tokens share one slot, and equipping one moves it to a slot
  of its own, but the damaged creature remembered only the old slot.
  `State::split_token_stack` now has it remember both. Guard:
  `a_token_split_off_a_stack_dealt_the_damage_the_stack_dealt` in
  `engine/crates/vellum_kernel/src/stacks/tests.rs`. No type covers a new link
  that names a source which may be split.

- A state trigger about a planeswalker's own loyalty, such as Garruk
  Relentless's "When Garruk has two or fewer loyalty counters on him, transform
  him", did not trigger when damage removed the loyalty, because damage marked
  the layer results stale only for abilities that read other permanents'
  counters. Damage now does so for a permanent that reads its own too. Debug
  builds assert that no state trigger began to hold unnoticed
  (`none_would_trigger`), and the card's scenarios reach that assertion.

- A game never came back from an instruction to repeat a process while a
  condition holds, if the passes stopped changing anything. The loop had no end
  of its own, and the check for a loop of mandatory actions (CR 104.4b) looks
  only between resolutions. The repeat now compares the game after two passes in
  a row once there have been 1,024, and draws it when they are the same. Guard:
  `a_mandatory_process_that_changes_nothing_draws_the_game` in
  `engine/crates/vellum_rules_tests/tests/all/repeat.rs`.

- Devouring from a stack of identical tokens (which a large game keeps as one
  object) sacrificed the whole stack for one pick and counted it as one
  creature. The other choices to sacrifice take one token off its stack for each
  pick, and the choice a permanent makes as it enters did not. It now does, and
  offers the stack once for each token. No type tells a stack from one token, so
  the guard is `some_tokens_of_a_stack_are_devoured_and_the_rest_stay` in
  `engine/crates/vellum_rules_tests/tests/all/devoured.rs`.

- An enters ability that counts what its creature devoured counted 0 once that
  creature had left the battlefield, because only the creature remembered the
  number. The ability now carries it (CR 608.2h). No card had read the number
  before. Guard: `the_ability_counts_what_a_creature_that_has_left_devoured` in
  the same file.

- Curse of the Pierced Heart's damage to one of several identical planeswalker
  tokens would have been marked on the whole stack of them. The new damage
  choice did not split the chosen token from its stack. It splits it now. Guard:
  none; only the large game layout stacks tokens, and no card here makes stacked
  planeswalker tokens.

- Metallic Mimic missed a counter when Master Biomancer made Grizzly Bears a
  Mutant as it entered. Other replacements now see the types already granted.
  The Master Biomancer scenario checks both types and all three counters with
  Metallic Mimic on the battlefield first.

- Destroying Curse of Misfortunes in response to its trigger let its controller
  find a duplicate Curse and left the card in the library. The engine remembered
  only attached objects. It now keeps the enchanted player when an Aura leaves
  with an ability pending. The Curse of Misfortunes scenario checks the search
  choices and who takes double damage. Fraying Sanity checks who mills and how
  many cards they mill.
  [Fix](https://github.com/thurn/vellum/commit/861c1411731994ba1c1081ee9c29a6b1c21d5689).

- `State::allow_exile_look` called `State::remember` with a new
  `Memo::ExileViewers` without checking for an existing entry on the slot, so
  granting a second player permission to look at the same face-down card in
  exile tripped the duplicate-variant assertion in `State::remember`.
  `allow_exile_look` now unions the new viewers into any existing
  `Memo::ExileViewers` entry (and skips the write when unchanged). Guard:
  `a_new_controller_can_look_at_face_down_cards_exiled_with_a_permanent` in
  `engine/crates/vellum_rules_tests/tests/all/link_exiled.rs`.

- An ability that reads what its source chose as it entered read nothing once
  the source had left: Belbe's Portal destroyed in response to its ability put
  no creature onto the battlefield. The chosen value was forgotten as the
  permanent left, and its last known information did not include it. That
  information now keeps the value, `State::chosen_by` reads it, and the source
  is remembered whenever an ability of it waits or resolves. Guard:
  `departed_choice.rs` in `engine/crates/vellum_rules_tests/tests/all/`. No lint
  finds a read of a memo that ignores a departed source.

- Marneus Calgar drew a card for every kind of token in one instruction. Card
  definitions now create the kinds together, and a rules-library scenario checks
  that Mascot Exhibition triggers only one draw.

- A shield from a spell for "creatures other than target creature" prevented
  nothing. It was recorded by the ability's index, which a spell's stack entry
  does not have, so it returned without starting a shield. It now finds the
  resolving ability among its face's own. Guard: the Terrifying Presence
  scenario attacks into the shield.

- Killing Wave paid life once for each creature kept, so "whenever an opponent
  loses life" triggered once per creature. Each player now pays their total
  after everyone has chosen. Guard: none; no card here counts those triggers in
  a scenario with it.

- While a shield left out one of two creatures of the same name ("prevent all
  damage that other creatures would deal"), the player was offered only one of
  them to act with, and it could be the one whose damage was prevented. The
  engine merges choices that are alike, and `Effects::names` in
  `engine/crates/vellum_kernel/src/effects/store.rs`, which lists the objects
  that an effect singles out, did not know the new kind of shield. Guard:
  `other_creatures_shield.rs` in `engine/crates/vellum_rules_tests/tests/all/`.
  No lint makes a new payload that holds an object add it there.

- In a game of three or more, "prevent all combat damage that creatures would
  deal this turn" (Hunter's Ambush) stopped working when the player who cast it
  left the game. The shield about a group of permanents is kept on its
  controller, and every effect kept on a player ended as that player left.
  `ShieldFilter::is_of_a_group` now keeps such a shield until it expires. Guard:
  `a_shield_about_creatures_outlasts_its_controller` in
  `engine/crates/vellum_rules_tests/tests/all/multiplayer/leave/durations.rs`.
  No lint covers other effects that are only kept on a player.

- "Prevent all combat damage that other creatures would deal this turn" would
  have stopped only the creatures on the battlefield as the ability resolved. It
  made one shield for each of them, so a creature that arrived later dealt its
  damage. `cover_permanents` in
  `engine/crates/vellum_rules/src/combat/damage/shields.rs` now makes one shield
  that reads the group as damage would be dealt, and the shield keeps the one
  object that "other" leaves out. Guard: `other_creatures_shield.rs` in
  `engine/crates/vellum_rules_tests/tests/all/` and the scenarios of Haze Frog.

- Restricted mana "to cast spells with flashback" (Altar of the Lost) counted
  toward a spell given flashback that was then cast by a graveyard cost of its
  own, and the payment refused it. The check before casting read any grant of
  flashback, and the payment only the permission the spell was cast under.
  `has_flashback` now asks both times for the permission casting would use.
  Guard: none beyond that shared lookup; no card here casts such a spell by a
  second graveyard cost.

- Seasoned Pyromancer made only one Elemental when a player discarded Darksteel
  Colossus and another nonland card. The discard count skipped the Colossus
  because it had shuffled into the library. The engine now keeps the revealed
  card's characteristics and who discarded it separately from the cards an
  effect can move. A scenario checks for two Elementals, and the `discarded_by`
  tests compare the types of two players' discards across a shared library
  shuffle.

- A game with a card that targets "player who lost life this turn" (Rix Maadi
  Guildmage) could not start. The target was accepted by the definition check,
  but the card table's `reads_players_of` keeps its own list of the players a
  filter may name and refused the new one. Guard: `just set check` plays the
  card's generated runs, which fail on a table refusal. The two lists are still
  separate.

- Under an effect that kept a player from searching their library, "search your
  library and/or graveyard" still asked which of the two to search, and choosing
  the library shuffled it although it had not been searched. The same question
  "you may search" was asked of a search of one library written as a search of
  zones. All four places that search now ask `cant_search` in
  `engine/crates/vellum_rules/src/continuous/rule_change/library_search.rs`, and
  a zone that can't be searched is no choice. Guard: `library_search_ban.rs` in
  `engine/crates/vellum_rules_tests/tests/all/`. No lint finds a new instruction
  that searches a library without asking.

- A delayed ability for "that card's owner's next upkeep" or end step, created
  when there was no card to carry (a token, or a card that had already left the
  graveyard), triggered at the next such step of whichever player came first and
  did nothing. `delayed_triggers::instruction` now creates no such ability.
  Guard: the card scenario "Phytotitan exiled before its death trigger resolves
  waits for no upkeep".

- While Inferno Trap was being written, five identical tokens whose abilities
  each dealt a player 1 damage counted as one creature that dealt them damage.
  The note of a source's damage said only whether it had dealt some as a
  creature, and a stack of tokens is one source whose abilities may resolve one
  at a time. The note now says how many of its tokens did. Guard:
  `tokens_of_a_stack_that_deal_damage_one_at_a_time_are_each_a_creature` in
  `engine/crates/vellum_rules_tests/tests/all/combat/stacks/sources.rs`.

- Soul of Emancipation destroyed permanents without giving their controllers
  Angels. The token instruction looked up the targets after they had changed
  zones. Token creation for each target's controller now includes legal targets
  whose information the resolution kept as they left. The card's scenarios cover
  two controllers, a stolen permanent, a shield counter and a target returned to
  hand before the trigger resolves.

- Elite Arcanist's "{X}, {T}: Copy the exiled card", where X is the mana value
  of the exiled card, could be activated for nothing with no card exiled,
  because the engine read that mana value as 0. X is undefined then, so the cost
  can't be paid. `unpayable` in
  `engine/crates/vellum_rules/src/casting/own_mana_cost.rs` now says so. Guard:
  `undefined_costs.rs` in `engine/crates/vellum_rules_tests/tests/all/`. No lint
  covers other costs that read an object which may not exist.

- "Destroy that creature. You gain life equal to that creature's toughness"
  (Engulfing Slagwurm) gained no life when the ability itself destroyed the
  creature. A creature's last known information was kept only for abilities that
  waited or were on the stack, and a resolving ability is on neither.
  `Run::remember` now keeps it for what the resolving ability triggered on.
  Guard: `departed_toughness.rs` in the same directory, and the card check,
  which refuses any other number read of what an instruction has moved.

- Siren Stormtamer's "counter target spell or ability that targets you or a
  creature you control" could counter an ability that targeted anything at all.
  The targets of a "spell or ability" filtered the spells and took every ability
  on the stack. `aimed_abilities` in
  `engine/crates/vellum_rules/src/casting/targets/on_stack.rs` now asks an
  ability what it targets. Guard: `aimed_abilities.rs` in
  `engine/crates/vellum_cards/tests/real_decks/`. No lint covers it, because
  most other parts of such a filter do describe the spells alone.

- Exiling two creatures of one player with Curse of the Swine triggered
  "whenever one or more creatures enter under your control" twice for that
  player. The tokens of "for each creature exiled this way, its controller
  creates a token" were created one creature at a time, each as an event of its
  own, but CR 608.2f has them created simultaneously. `Run::tokens_for_each` in
  `engine/crates/vellum_rules/src/interpret/run/each_object.rs` now has every
  player create theirs in one event. Guard:
  `tokens_for_each_exiled_creature_enter_in_one_event` in
  `engine/crates/vellum_rules_tests/tests/all/token_arrival.rs`. No lint covers
  other instructions repeated for each object that ought to be one event.

- A search for "up to X cards, where X is the number of permanents destroyed
  this way" neither searched nor shuffled when nothing was destroyed. The search
  skipped a count of 0 unless the amount was X or a count of objects. Guard: the
  scenario "Sylvan Primordial shuffles when nothing is destroyed". Nothing yet
  makes each new amount say whether 0 still searches.

- While "one target for each opponent who has one" was being written, a player
  leaving during the choice could leave a target question with no option,
  because the number still to choose was never lowered. The casting is now taken
  back and begun again. Guard: the test
  `an_opponent_leaves_while_one_target_of_each_is_chosen`.

- "Creatures with power less than the number of Islands you control can't block
  this creature" (Kraken of the Straits) stopped no creature from blocking. A
  block restriction read its blocker filter with no amount counted, so a counted
  number was 0. `refused_in_force` now counts it as blockers are declared.
  Guard: the card's scenario "A creature with power less than your Islands can't
  block the Kraken". Nothing yet refuses a counted amount in another rule that
  cannot read it.

- The new reference to what an enchanted Equipment is attached to still found
  the creature after the Equipment phased out, so Artificer's Hex destroyed it.
  Phasing keeps what a permanent is attached to, and `hosts_of` in
  `engine/crates/vellum_rules/src/interpret/scene.rs` did not ask whether the
  permanent it read was phased out. Guard: the scenario "an Equipment phased out
  in response leaves the creature alive". No lint covers other reads of a
  permanent's host.

- A player who chose a source of damage was not offered a spell that had left
  the stack and that a waiting prevention shield still made deal damage, such as
  Acolyte's Reward. CR 609.7a allows any object that a waiting prevention effect
  refers to. `State::replacement_references` listed only the shield's chosen
  source or target. It now lists the spell too. Guard: the scenario "Deflecting
  Palm can be chosen as a source by another Deflecting Palm".

- A shield on "permanents you control" against "sources of the color of your
  choice" passed the card check, and would have prevented nothing. Such a shield
  reads its filter again as damage would be dealt, and keeps no chosen color.
  The check now refuses it. Guard:
  `a_shield_against_a_chosen_color_is_on_a_target` in
  `engine/crates/vellum_card/src/check/tests/counters.rs`.

- While Havengul Lich was being written, two effects that lent one card's
  abilities to the same permanent could share one record of "activate only once
  each turn", so using one ability used up the other. The record was named after
  the lent card alone. Its name now also says which of the effects lent it.
  Guard: `two_effects_lend_one_card_twice` in
  `engine/crates/vellum_rules_tests/tests/all/lent_carried.rs`.

- A card that said "destroy each creature that player controls" as a filter of
  the targeted player's permanents passed the card check, and the engine
  panicked as it resolved with a creature on the battlefield. The check accepted
  any player in a filter of a set of objects, but nothing reads whose a
  permanent is for a targeted player or for an object's controller or owner.
  `set_filter` now refuses them. Guard:
  `a_set_of_objects_refuses_players_nothing_reads` in
  `engine/crates/vellum_card/src/check/tests/filter_players.rs`.

- With spell mastery, Dark Dabbling could save its target from destruction
  twice. The spell excluded the card just drawn from the second instruction to
  regenerate creatures. It now excludes the spell's target. The scenario "Spell
  mastery shields each creature once" deals lethal damage twice to both
  creatures after the draw.

- A spell or ability that divides X damage or counters "among any number of
  targets" made its controller choose at least one target when X was 1 or more.
  With Rolling Thunder and an X of 1, the player could not choose no target,
  which CR 115.6 allows. `target_count_decision` in
  `engine/crates/vellum_rules/src/casting/divide.rs` read "each of these targets
  must receive at least one" as if it demanded a target. The fewest targets now
  always comes from the card's `TargetSpec`. Guard:
  `a_positive_x_may_be_divided_among_no_targets` in the rules tests.

- A manifested or cloaked Ornithopter could not turn face up for `{0}`. The
  engine treated a cost of zero as a missing mana cost. It now checks
  `has_mana_cost` on the front face of the card the permanent represents. The
  regression test
  `manifest_and_cloak_allow_a_printed_zero_but_not_an_absent_mana_cost` checks
  that only Mastery of the Unseen triggers, its controller gains one life, and
  Dryad Arbor has no such action because it has no mana cost.
  [Fix](https://github.com/thurn/vellum/commit/c6542e2c6a29a188457827a8332729440cc4f34b).

- An ability that costs mana and "Sacrifice X creatures" offered too small an X
  to a player who needed one of those creatures for the mana. With Champion of
  Stray Souls, four Swamps and a Llanowar Elves, X could only be 0, although the
  Elves can tap for mana and then be sacrificed. `exactly_x_options` in
  `engine/crates/vellum_rules/src/casting/x_options.rs` kept the X creatures
  away from the mana, as is right only for creatures that the cost taps. It now
  does so for tapping alone, and the payment planner still stops a mana ability
  from sacrificing one of the last X. Guard: "A creature makes mana and is then
  sacrificed" in the card file of Champion of Stray Souls, and "Chatterfang
  keeps the Squirrels X counts from Phyrexian Altar" for the planner. No lint
  covers other costs that keep more permanents from the mana than they must.

- A creature that had lost its abilities before a card with cipher was encoded
  on it, such as one enchanted by Witness Protection, did not let its controller
  copy the card when it dealt combat damage. The trigger was matched directly
  from the encoded card and was skipped for any creature that had lost its
  abilities, whichever happened first. Layer 6 now grants the ability at the
  timestamp the card got as it was encoded, like every other granted ability.
  Guard: "encoding on a creature that already lost its abilities still grants
  the trigger" in `engine/crates/vellum_cards/src/library/cipher.rs`, and the
  reference calculation of grants, which now includes encoded cards.

- When a player left a game of three or more, each creature card in their
  graveyard triggered an opponent's Erebos's Titan, because the cards leave the
  game through the ordinary zone move. `graveyard::departure` now ignores the
  cards of a player who has left. Guard: "Erebos's Titan ignores the graveyard
  of an opponent who leaves the game" in
  `engine/crates/vellum_cards/src/library/watch_clauses.rs`.

- In the shared-deck format, an ability that triggers when a card leaves an
  opponent's graveyard (Erebos's Titan) never triggered. `graveyard::departure`
  asked `graveyard::owner(..., leaving = true)`, which always returned
  `Some(you)` for a card leaving the shared graveyard, so
  `Players::EachOpponent` never matched. `graveyard::departure` now checks
  whether any seated player matches `whose` in a game with a shared graveyard.
  Guard: "Erebos's Titan triggers when a creature card leaves a shared
  graveyard" in `engine/crates/vellum_cards/src/library/watch_clauses.rs`.

- While Back from the Brink was being written, it could be activated with mana
  that needed the card it exiles. Molt Tender makes mana by exiling a card from
  the graveyard, and the check of what a creature card costs counted the card
  itself as one the Tender could take. The cost then exiled the card first, and
  the engine stopped with "a spell offered is payable". `exiled_first` in
  `engine/crates/vellum_rules/src/casting/parts/paid_card.rs` now asks about the
  mana with the card already in exile. Guard: "Back from the Brink pays with no
  mana that needs the card it exiles" and "Back from the Brink offers no card
  that its own mana would take" in the card file.

- Chapter II of The Trickster-God's Heist, "exchange control of two target
  nonbasic, noncreature permanents that share a card type", never found a second
  target, so the chapter did nothing. Its second target had the filter
  `Filter::SharesCardTypeWith` naming the first target. That filter compares
  with card types that a resolving effect passes to it, and nothing passes any
  while targets are chosen, so it accepted no permanent. The card now says
  `TargetSpec::sharing_card_type_with`, which reads the first target. Guard: the
  load check refuses `Filter::SharesCardTypeWith` in the filter of any target
  (`compares_card_types` in `engine/crates/vellum_card/src/check/distinct.rs`),
  and the card has a scenario for the chapter.

- While Crawling Sensation was being written, a land creature whose death
  Hushbringer silenced still counted as that turn's first land to arrive, so a
  Forest destroyed with it made no Insect. The count of arrivals held the
  silenced land, but the batch it was compared with did not. The batch now holds
  silenced arrivals too. Guard: the card's scenario "A silenced land death does
  not hide the other land of the batch".

- "Whenever either of those creatures deals combat damage" never triggered for
  an ability that watched two creatures. `watching` in
  `engine/crates/vellum_rules/src/stack/trigger/delayed.rs` compared the source
  of the damage with the one object an ability can carry by itself, and an
  ability with two objects keeps them as a group. It now looks in the group too,
  for damage dealt and damage received. The game also raises the event for all
  the damage a source deals at one time when only a waiting ability listens for
  it. Guard: "Tamiyo draws once for each of two creatures that deal combat
  damage" in the card file of Tamiyo, Field Researcher, and
  `a_delayed_ability_may_wait_for_all_the_damage_a_carried_creature_deals` in
  the kernel's listener tests.

- A draft of Eternal Scourge gave it "You may cast this card from exile" as
  `Ability::cast_self_from(Zone::Exile)`, and every game with the card stopped
  with `TableError::Zone`, because the engine looks for that ability in a
  graveyard alone. Guard: the constructor now refuses any other zone as the card
  compiles and names `CastingOption::FromExile`, and the draft translator
  refuses the clause with the same advice.

- Plow Under put two lands on top of the same library in a fixed order. Its
  definition used the single-card placement, which never asks the owner to
  arrange the cards. It now uses the placement that asks each owner to order
  their own lands under CR 401.4. The card's scenario checks that the opponent
  chooses which land goes on top.

- While Hedonist's Trove was being written, a debug build stopped once a
  creature with mutate was put on top of the enchantment. The use of its "one
  spell this way each turn" is kept for each player, and the key that names the
  use put the player's seat in bits that hold the card's place in a merged
  permanent. `AbilityKey::used_by` now gives such a card a kind of key of its
  own. Guard: the kernel test `a_use_by_one_player_is_not_another_players` and
  the scenario "A card under another card of its permanent still lets one spell
  be cast" in `engine/crates/vellum_cards/src/library/exiled_as_it_enters.rs`.

- Swift Spiral ("Exile target nontoken creature") could not target Gemrazer
  after it had mutated over a Soldier Token. A merged permanent stays in the
  slot of the permanent it was, and `Filter::Token` read whether that slot holds
  a token. The permanent is a token only if its top component is (CR 731.2d).
  Token filters on the battlefield, the "is a token" condition and populate now
  read `Object::is_token_permanent`, the permanent's answer. Guard: the
  scenarios in `engine/cards/cards_2023_h2/woe/twining_twins.rs`. No lint can
  tell a reader that asks about the permanent from one that asks about the
  component in its slot, as a zone change does.

- Populating an X/X token created a 0/0 that died at once, because
  `keyword/populate.rs` created the copy without the X that the original
  remembers. An X/X token's size is a copiable value (CR 707.2). Populate now
  creates its copy with `tokens::create_copy_of`, which takes all that a copy
  remembers of the original (`memos::Inherited`). Guard: "populate copies the
  size of a sized token" in
  `engine/crates/vellum_rules_tests/tests/all/token_creator.rs`. The copy paths
  now carry one `Inherited` value in place of a bare X, so a new thing that a
  copy must remember is a field there and reaches all of them.

- In a shared-deck game, a card such as Jack-o'-Lantern in the shared graveyard
  made no mana. Nobody owns a card there, and `mana/graveyard.rs` took the payer
  from the card's owner, so the engine did not offer a spell that the player
  could pay for. It now takes the player whose graveyard it is. Guard: "in the
  shared graveyard it pays for the creature of the player casting" in
  `jack_o_lantern.rs`. The shrinking shared-deck fuzz games found it.

- A game stopped with "a spell offered is payable" when the only payment was to
  tap Mox Opal and then sacrifice an artifact creature to Phyrexian Altar. The
  spell was offered, but the payment never offered to tap the Opal first,
  because `floats_first` did not count a mana ability with a condition, which
  the sacrifice can switch off. It now does. Guard: "Mox Opal taps before
  Phyrexian Altar sacrifices the third artifact" in `mox_opal.rs`.

- While Vampire Nocturnus was being written, a debug build stopped as a player's
  top card was revealed. The reveal marks the layer results stale, because the
  card's color can change a power, and the engine then read the next player's
  rules from those results. `look_at_tops` now returns after such a reveal, and
  the engine applies the layers and checks the state-based actions before it
  goes on. Guard: the debug assertion in `State::rules_for`, which the tests in
  `library_top_condition.rs` reach.

- "You may sacrifice it" sacrificed the triggering permanent even when another
  player had gained control of it in response, so Gorbag of Minas Morgul's
  controller got a card for a creature an opponent then controlled. The
  instruction in `actions/sacrifice.rs` had each permanent sacrificed by whoever
  controlled it, and checked that this was "you" for only three references. It
  now checks it for `Objects::TriggeredOn` too, and "you may sacrifice" asks
  nothing when nothing could be sacrificed (CR 608.2d). "Its controller
  sacrifices it" is `Objects::Matching(&Objects::TriggeredOn, Filter::Any)`.
  Guard: "an Orc that an opponent took in response is not sacrificed" in
  `engine/crates/vellum_cards/src/library/control_changes.rs`. No lint covers
  `Objects::This`, because Soul Ransom uses it for "this Aura's controller
  sacrifices it".

- Aberrant Researcher did not transform when it milled several cards and only
  some were instants or sorceries, as under The Water Crystal. The definition
  asked whether every milled card matched (`Condition::Is`), where the card asks
  whether one did. It now counts the matching cards. Guard: the card's Water
  Crystal scenario.

- A card that a search was to put onto the battlefield, and that an effect kept
  out (Grafdigger's Cage), was still "it" to the next instruction, so Nahiri,
  the Harbinger's delayed return took it from the library to hand. A search's
  result was every card found. A search that puts cards onto the battlefield now
  hands on only those that arrived. Guard: the Grafdigger's Cage scenario of
  Nahiri.

- When an opponent cast a creature card out of your graveyard (Tinybones, the
  Pickpocket), your "if it entered from your graveyard or you cast it from your
  graveyard" ability (Prized Amalgam's) would trigger, though you had not cast
  it. `Condition::EnteredOrCastFromYour` checked who owned the card and where it
  was cast from, but not who cast it. It now also requires that you control the
  permanent the spell became. Guard: the scenario of Prized Amalgam and
  Tinybones.

- While "that player copies that spell for each other creature they control" was
  being written, the copies went to whoever controlled the spell as the ability
  resolved. A player who took control of the spell with Invert Polarity would
  have got the caster's copies. The copies now go to the player the cast trigger
  recorded. Guard: the Invert Polarity scenario of Mirrorwing Dragon in
  `engine/crates/vellum_cards/src/library/copies.rs`.
  `engine/crates/vellum_cards/src/library/control_changes.rs`.

- "Sacrifice it" about the ability's own source sacrificed it after another
  player had gained control of it, so Impaler Shrike's first controller drew
  three cards for a creature an opponent then controlled. `actions/sacrifice.rs`
  left `Objects::This` out of the references that must be "yours", because Soul
  Ransom used it for "this Aura's controller sacrifices it" in an ability that
  its opponents activate. It now includes it, and Soul Ransom says
  `Objects::Matching(&Objects::This, Filter::Any)`. Guard: "a creature that an
  opponent took in response can't be sacrificed by its trigger" in
  `engine/crates/vellum_cards/src/library/control_changes.rs`.

- While "can't be the target of nongreen spells or abilities from nongreen
  sources" was being written, a green creature's ability aimed at Gaea's Revenge
  would have done nothing once that creature died in response. The colors of a
  source that leaves are kept only in a game with `Capability::Hexproof`, and
  the new rule change `Governed::TargetedBySource` did not ask for it, so the
  source counted as colorless (CR 608.2b). `facts_read_by_rule` in
  `engine/crates/vellum_kernel/src/table/capability/rule_facts.rs` now asks for
  it. Guard: "a green creature's ability still helps Gaea's Revenge once the
  creature died" in `engine/crates/vellum_cards/src/library/source_colors.rs`.
  No lint covers a new rule change that reads the source of an ability.

- Altered Ego cast with X=2 could copy Quicksilver Gargantuan, then use the
  Gargantuan's own copy ability on Endless One, and the Endless One entered with
  2 counters of its own. An `{X}` of a copied creature is 0. Only the first copy
  marked the cast X as replaced, so choosing a second copy brought the cast X
  back. The second copy now keeps the mark. Guard: Altered Ego's scenario
  "copying a copier gives the next creature an X of 0".

- While Divine Deflection was being written, Pyroclasm dealt no damage to any of
  ten identical tokens behind a shield of 3, because damage to a stack of tokens
  is replaced once, for one token's amount. Shields of an amount had always been
  on one permanent until then. Each token is now split from the stack and dealt
  its own damage for as long as such a shield lasts (CR 615.7). Guard:
  `a_shared_shield_prevents_damage_to_one_token_after_another`.

- A replay could untap a creature that had just lost its last stun counter. The
  save records the board at upkeep, but a rebuild runs the untap step again. The
  rebuild now marks the active player's tapped permanents to stay tapped for
  that step. The session test
  `a_rebuild_keeps_the_result_of_the_untap_step_once` checks both the saved
  board and the next untap step.

- Activating the second of two copies of Soul of Theros in a graveyard could
  exile the first instead, changing which card was on top. The engine grouped
  the copies even when another card lay between them. It now groups graveyard
  copies only within a run of interchangeable cards. The session test
  `cancelling_a_graveyard_activation_restores_the_selected_copy_in_order` checks
  both sources, cancellation and payment.

- A condition that compares two numbers raised each negative one to 0 first, so
  a creature with 0 power counted as no more powerful than a card with -1 power.
  CR 107.1b has a comparison use the negative value. Guard: the scenario of
  Titan's Presence revealing Spinal Parasite.

- When a player accepted damage from a "you may have it deal damage" and the
  damage was then prevented, the engine treated the player as having declined.
  An opponent who took Risk Factor's damage behind a prevention shield still let
  its controller draw three cards. The question's code counted accepted damage
  as done only for the one shape that Combustion Man uses. It now counts any
  accepted damage, because the clause checks what the player chose "regardless
  of what events actually occurred" (CR 118.12). Guard: the prevention scenario
  of Pia's Revolution.

- Declining the damage of Spark of Creativity gave no permission to play the
  exiled card. The definition named the card with `those()`, which after a "you
  may" means what that choice did, and so nothing. It now uses
  `Objects::ExiledThisWay`. Guard: the card's scenario "declining the damage
  lets the exiled land be played".

- While emblems whose effect has several parts were being written, an older
  effect that took all abilities from creatures with haste would have applied
  between the two parts of Arlinn Kord's emblem, "Creatures you control have
  haste and '{T}: ...'": the creature lost the haste and kept the activated
  ability. The order of dependent effects (CR 613.8a) in
  `engine/crates/vellum_rules/src/continuous/layers/dependency.rs` grouped the
  parts of a permanent's static ability into one effect, but not those of an
  emblem's. Guard:
  `an_effect_that_depends_on_an_emblem_waits_for_both_of_its_parts` in
  `engine/crates/vellum_rules_tests/tests/all/emblem_parts.rs`.

- An effect that reads the mana value of a card its cost discarded or exiled
  counted only the first half of a Room, so discarding Painter's Studio //
  Defaced Gallery to Mercurial Chemister dealt 3 damage instead of 5. The card
  has moved by then, and `known_mana_value` in `interpret/scene/amounts.rs` read
  the mana cost of one face from the row kept of it, although a split card off
  the stack has the mana costs of both halves (CR 709.4b). It now reads
  `Copiable::mana_cost`, which combines them. Guard:
  `a_discarded_split_cards_mana_value_is_that_of_both_halves` in
  `vellum_rules_tests/tests/all/paid.rs`.

- "Each opponent sacrifices an artifact creature and a nonartifact creature",
  while it was being written, listed only the first of its two filters among the
  instruction's operands, so a later card whose second filter needed a
  capability, such as matching names, would not have had it turned on. It now
  lists both, and the card check allows exactly two filters. Guard: the existing
  debug check that panics when a question reads a filter `Effect::operands`
  leaves out, which the card's own scenarios reach.

- Two different limits on untapping, as "one nonbasic land" beside "two
  permanents", were settled one at a time, so a player could fill the second
  with two nonbasic lands and then untap only one of them (CR 502.3). Every
  limit now applies to each pick in `turn/untap_limit.rs`, and the player is
  asked for one permanent at a time while some combination would break a limit.
  Guard: "the emblem and a nonbasic land limit still untap two permanents" in
  `engine/crates/vellum_cards/src/library/hand_limits_and_untap_emblem.rs`.

- A player could not choose a sacrificed Mogg Fanatic in response to its
  ability. The source picker discarded references to objects that had left their
  zones and overlooked face-up objects in the command zone. It now keeps the
  exact object a player chose, even when another object occupies its slot. The
  Consulate Surveillance scenarios cover the sacrifice, a token that ceased to
  exist and a creature that left and returned.

- Bogslither's Embrace could disappear from the casting options when Blood
  Vassal had to die for mana. Adding {3} to the already reduced cost lost the
  second Jace's Sanctum reduction. Each alternative now gets its own total cost.
  The blight test in `vellum_rules_tests` checks that two Sanctums let the spell
  resolve and one leaves it a mana short.

- Twinblade Geist could be cast from a graveyard for its disturb cost by a
  player with one land, although Lavinia, Azorius Renegade stops noncreature
  spells with mana value greater than the number of lands. The upper limit read
  the mana cost of the back face, which has none, instead of the front face's
  (CR 712.6b). `prohibits_face` in
  `engine/crates/vellum_rules/src/continuous/rule_change/cast_limit.rs` now
  takes the face that gives the mana value as an argument of its own. Guard: "A
  spell cast transformed has its front face's mana value under a casting limit"
  in `engine/crates/vellum_cards/src/library/casting/cast_limit.rs`.

- Corpse Explosion dealt 1 damage instead of 2 when it exiled Tarmogoyf from a
  graveyard containing Tarmogoyf and a land card. Paying an exile cost deferred
  `record_paid` until after the card moved to exile, so `entry.paid()` pointed
  at the new object in exile and `record_paid_card` never kept the graveyard
  row's last-known information (CR 608.2h). `record_paid` now runs before
  `pay_with_all` for `CostAction::Exile` as well; copying the exiled card
  already falls back to the last-known copiable values in `zones/tokens.rs`.
  Guard: the Tarmogoyf scenario in `library/costs_that_read_payment.rs`.

- Sword-Point Diplomacy asked opponents about its three revealed cards in the
  order the engine held them, so its controller could not choose which card was
  asked about first, as its ruling of September 29, 2017 allows.
  `Effect::ForEachObject` offered an order only where each object's controller
  carries out the effect. It now also asks the controller of the spell where
  each card is offered to opponents to pay for. Guard: the card's scenario "its
  controller orders the cards". The fault came in with the card, in e5cbdd8.

- A target "with power less than this creature's power" was compared with the
  wrong power when the creature left the battlefield and came back before its
  ability resolved. The power was looked up by the creature's place in the game
  state, which the card that returns takes again, although it is a new object
  (CR 400.7). `source_power` in
  `engine/crates/vellum_rules/src/casting/targets/compared.rs` now takes the
  reference that names one object. Guard: "Yasova Dragonclaw blinked in response
  still counts her earlier power" in
  `engine/crates/vellum_cards/src/library/taken_and_handed_over.rs`.

- Riverwheel Sweep put no stun counters on a creature that was tapped already,
  and Axgard Braggart got no +1/+1 counter from its boast if it was untapped, as
  after it attacks with vigilance. Kiora Bests the Sea God, Wicked Slumber and
  Aerith Rescue Mission also passed over permanents that were tapped already.
  "It" and "them" after an instruction to tap or untap named only the permanents
  that turned, not every permanent the instruction named (CR 608.2c). The
  outcome of both instructions now keeps the two apart (`turned` in
  `engine/crates/vellum_rules/src/actions/tap.rs`). Guard: the scenarios of
  those two cards and Mob Rule in
  `engine/crates/vellum_cards/src/library/taken_and_handed_over.rs`.

- An ability that carries the objects its trigger was about still moved or
  changed one that had phased out before it resolved: "exile those creatures"
  exiled a phased-out blocker. A permanent that phases out keeps its
  incarnation, and `carried_objects` compared only that. It now leaves out every
  phased-out permanent (CR 702.26b). Guard: the test
  `a_blocker_that_phased_out_is_not_one_of_those_creatures`.

- "Cards exiled with this permanent" were wrong in three cases. An ability that
  resolved after its source had left linked nothing, so Currency Converter's
  last ability found no card to put into the graveyard when the artifact was
  destroyed first. A token counted as a card for the rest of the resolution that
  exiled it. Of a melded or mutated permanent only one card was linked, so
  Parallax Wave returned Gisela and left Bruna in exile, and so did a permanent
  that exiled Brisela until it left the battlefield. `linked::link` is now the
  one place that links cards to what exiled them. Guard: the scenarios in
  `library/linked.rs` and
  `a_token_is_not_among_the_cards_exiled_with_a_permanent_in_the_same_resolution`.

- A copy of Chandra, Pyromaster's first ability, while it was being written,
  could not be moved to a player with no creature after the creature it also
  targeted had left. `narrow_host` offered a new first target only where the
  "that player controls" target could follow it, even when that target was
  already illegal, though CR 115.7d lets an illegal target stay unchanged. Only
  a target that is still there now holds the first one back. Guard: the
  Lithoform Engine scenario in `library/target_and_creatures.rs`.

- A player who paid "exile one or more creature cards from your graveyard" with
  cards that were all alike, such as three Grizzly Bears, was not asked for the
  first one. The engine offers one of several interchangeable cards, saw a
  decision with one answer and took it, so the prompt opened with one card
  already spent, and submitting none exiled one. "Sacrifice one or more" and
  craft had the same fault. A human is now asked whenever several such objects
  are left (`any_number_alike`). Guard: the session test
  `cards_just_alike_are_each_a_pick_of_their_own`.

- A card discarded to pay a cost that an opponent's resolving spell or ability
  offers beside mana ("may pay {1} and discard a card") did not count as
  discarded because of an opponent, so Wilt-Leaf Liege would have gone to the
  graveyard. `may_pay_with_cards` paid without naming who causes the discard
  (`Sink::moved_by`), which the discard instructions do. No implemented card
  showed it. Guard: the rules test
  `a_payment_an_opponents_spell_offers_is_a_discard_they_cause`. No type stops
  another payment path from forgetting the cause, because a cost paid for a
  player's own spell rightly has none.

- A creature kept tapped by name for one player's next untap step (Sleep) kept
  that effect after the player left the game. It changed nothing anyone could
  see, but the effect never ended: the departure cleanup ended only effects
  stored on the player, and this one is stored on the creature. It now ends with
  the player. Guard: none, because no decision or view differs.

- Under New Perspectives a cycling cost with {X} could not be paid with {0}, so
  Shark Typhoon could not be cycled without mana, and Street Wraith's player was
  never asked whether to pay the 2 life instead. The engine treated "you may pay
  {0} rather than pay cycling costs" as a change of the cost and not as a
  choice. An X of 0 is now free, a larger one costs what is printed, and a cost
  that takes life or an object is asked about. Guard: the scenarios of
  `engine/cards/cards_2017/akh/new_perspectives.rs`.

- Combat Celebrant was not offered exert on a later turn if no untap step had
  come since it was last exerted, as under Stasis. "Hasn't been exerted this
  turn" read the exert mark, which only an untap step clears. The exert now uses
  the ability up for the turn. Guard: a scenario of
  `engine/cards/cards_2017/akh/combat_celebrant.rs`.

- With two copies of As Foretold, a spell whose additional cost sacrificed the
  copy that offered it used up the other copy's offer too. The offer was used up
  after the costs were paid, when only the other copy was left. It is now used
  up before they are paid. Guard: the rules tests in `once_a_turn_offers.rs`.

- An exert ability offered only to a creature not yet exerted this turn did not
  trigger its "when you do" ability: the engine marked the creature exerted and
  then looked for the ability, which the mark hides. It now looks first. A
  scenario of `engine/cards/cards_2017/akh/combat_celebrant.rs` guards it.

- When an activated ability was countered while a trigger that copies it waited,
  the copy did not know what the ability's cost had sacrificed or discarded: a
  copy of Necromancer's Stockpile's ability made no Zombie for a discarded
  Zombie card. The countered ability is kept for the copy, but
  `forget_unnamed_rows` looked for the paid object only among the entries still
  on the stack, and dropped what it was. Guard: the scenario in
  `library/costs_that_read_payment.rs` that counters the ability first.

- With a shared graveyard, each player returning two lands for Fall of the Thran
  could choose the cards an earlier player had chosen. The exclusion matched
  `Objects::CardsIn`, but `cards_in` builds `Objects::InZoneOf`, so it never
  ran. Guard: the shared-graveyard scenario for Fall of the Thran in
  `engine/crates/vellum_cards/src/library/zone_triggers.rs`.

- Five identical red tokens attacking under Torbran, Thane of Red Fell dealt 7
  damage instead of 15 while any prevention shield waited in the game. A shield
  makes combat replace the damage of a whole token stack as one amount, and the
  addition was made once for it and not for each token. Guard: the rules test
  `each_token_of_a_stack_deals_the_added_damage_while_a_shield_waits`.

- Harvest Season skipped its search and shuffle when no creatures were tapped. A
  search for up to X now resolves both instructions at zero (CR 608.2c). The
  card's scenarios check that Archivist of Oghma sees the search, Cosi's
  Trickster sees the shuffle, and both lands stay in the library.

- Equipment survived the end of combat when its wearer died, and a creature
  killed in response to its trigger counted no Auras or Equipment. The delayed
  ability looked for a living wearer, and a count of surviving attachments would
  also miss Auras put into the graveyard. The engine follows the former host's
  identity for actions and saves counts as it leaves for amounts (CR 608.2h).
  The Corrosive Ooze and Valduk scenarios cover both cases.

- Curator's Ward drew no cards when the enchanted artifact left, and a Wizard
  killed in response dealt only one damage with Sorcerer's Wand. Conditions
  tested the remaining battlefield for the triggering permanent or the source of
  the ability. They now read its last known characteristics (CR 608.2h).
  Scenarios for those cards and Evolved Sleeper cover triggered, granted and
  printed abilities, including a subtype gained before death.

- A blocker could choose an attacker with one Lure even when blocking a
  different attacker would obey two Lures. The combat rule set kept one ID for
  equal requirements and the declaration counted IDs. The engine now counts each
  effect and ability once, and the reference counts them independently. The
  Declare Dominance and Lure scenarios cover resolved spells and attached Auras.

- In a game with many tokens, when one of several alike tokens that share a slot
  fought, the damage was marked on every token in the slot, so all of them died.
  `interpret::fight::instruction` now splits one token off the slot for each
  creature that fights. Guard: `each_token_that_fights_fights_alone` in
  `engine/crates/vellum_rules_tests/tests/all/batched_triggers/each_token.rs`.
  No lint finds the class, because damage to "each creature" is rightly marked
  on the whole slot.

- "Choose N permanents" took whole stacks of identical tokens unasked: with ten
  Monk tokens in one stack, a player told to choose four got all ten. The
  shortcut for "no more candidates than asked for" counted the places on the
  battlefield, and a stack holds many tokens in one. It now counts the objects.
  Guard: the test `choosing_four_permanents_takes_four_tokens_of_a_stack`. No
  type stops the class, since a `Bitboard` counts places.

- A damage shield whose card is in no public zone was used up before Temple
  Altisaur's "prevent all but 1 of that damage", without asking, so 5 damage met
  by a shield of 3 dealt 1 damage where the player could have had none. A shield
  that can't be shown to the player was always applied first, which was never
  worse beside the changes that existed then. Such a shield now waits for an
  ability that prevents all but some of the damage. Guard:
  `a_shield_that_cannot_be_shown_prevents_what_is_left` in `vellum_rules_tests`.

- A payment of {1}{G} exerted Oasis Ritualist although an untapped Forest could
  have paid with it. The payer drops a plan as wasteful when the cost can be
  paid with one source fewer, and it counted the two mana that the Ritualist
  makes only by exerting itself. A plan that exerts nothing is now judged beside
  what the sources make without exerting (`Judged` in
  `engine/crates/vellum_rules/src/mana/rich/waste.rs`). Guard: the scenario "a
  payment that another land completes exerts nothing" in Oasis Ritualist's card
  file.

- A player who was told "unless they sacrifice another nonland permanent" could
  sacrifice the very creature that the spell targeted. `Effect::Unless` read its
  sacrifice cost's filter without the resolution, where a filter that names the
  target accepts nothing, so "not the target" accepted everything. Both readers
  of such a cost now share `accepted` in
  `engine/crates/vellum_rules/src/casting/payment/either.rs`, which reads a
  filter that names an object in the resolution. Guard: the scenario "the target
  can't be the permanent that its controller sacrifices" in Torment of Venom's
  card file.

- A merged permanent that had lost all its abilities still triggered for the
  cards under its top card, and a copy still triggered for an ability that the
  copy effect gave it. What a permanent lost is kept by the place of each
  ability on its face, and these abilities have no place there, so the matching
  of triggers never asked. It now asks `State::lost_beyond_mana`. Guard: "a
  merged creature that is a land has no triggers under Blood Sun" in
  `engine/crates/vellum_cards/src/library/nonmana_abilities.rs`.

- One token's ability that exchanged control of "this creature" moved every
  alike token with it. Alike tokens are kept as one object with a count, and
  `exchange_instruction` changed the controller of the whole object. It now
  separates one token first, for a permanent and for a spell. Guard:
  `one_token_of_a_stack_is_exchanged_for_a_spell` in
  `engine/crates/vellum_rules_tests/tests/all/batched_triggers/exchanges.rs`. No
  lint finds the class, because other effects do act on every token of a stack.

- A stack of identical tokens could not block an attacker with menace, or one
  that "can't be blocked except by three or more creatures", although it held
  enough tokens: the count of creatures that could still block took the stack
  for one creature. It now counts tokens where a single attacker limits its
  blockers. Guard: `every_token_of_a_stack_blocks_together`. The search for
  several such attackers still counts stacks.

- While Soulfire Grand Master was being written, a spell its ability would have
  put into a hand was exiled under Rest in Peace, and the spell's controller was
  never asked which replacement to apply (CR 616.1). A resolution pauses for a
  question only if `resolution_may_ask` says beforehand that it may, and
  `exile_may_ask` in `engine/crates/vellum_rules/src/replacement/run_asks.rs`
  did not list the new mark on the spell. Without a pause the first option is
  taken. Guard: the scenario "a spell returns to hand under Rest in Peace if its
  controller chooses that" and the rules test
  `the_controller_chooses_between_the_hand_and_another_replacement`. No type
  stops the class, because the question is asked far from where the pause is
  allowed.

- Mana that pays only for abilities of some permanents, such as Cultivator
  Drone's, did not pay for one with a colored cost while its controller could
  spend mana as though it were mana of any color. `ActivationPayment::paying`
  named the ability's source only for a cost that takes objects. It now always
  does. Guard:
  `drone_pays_a_colorless_permanents_colored_cost_with_mana_of_any_color` in
  `engine/crates/vellum_rules_tests/tests/all/colorless_restricted_mana.rs`.

- A permanent with a life-paying restricted mana ability such as Corrupted
  Crossroads
  (`{T}, Pay 1 life: Add one mana of any color. Spend this mana only to cast a spell with devoid.`)
  was not offered as a standalone mana activation at priority, because
  `is_toll_mana_now` in `engine/crates/vellum_rules/src/mana/raised.rs` required
  `a.spend().is_none()` even though `mana::production` already preserves the
  restriction. Guard: `crossroads_pool_with_restricted_and_unrestricted_mana` in
  `engine/crates/vellum_rules_tests/tests/all/colorless_restricted_mana.rs`.

- An emblem that changes a game rule applied it even when its "as long as" did
  not hold: Gideon of the Trials's emblem would have kept its owner from losing
  with no Gideon left. The card table accepts a condition on such a rule, but
  `emblems::player_rules` never read it. Guard: the scenario in Gideon of the
  Trials's card file that loses with no Gideon left.

- Circle of Protection: Red let Mogg Fanatic's damage through when its player
  had chosen the Fanatic as the source and it was then sacrificed to deal the
  damage. A shield with a chosen source applied only while that source was still
  where it had been chosen, although a sacrificed permanent remains the source
  of its ability's damage and is read as it last existed (CR 608.2h). The shield
  now compares the object alone and reads its last known information. Guard: the
  scenario "Consulate Surveillance stops a source that was sacrificed to deal
  its damage". No lint finds the class, because other rules do ask whether an
  object is still in its zone.

- A creature card in a graveyard that Pithing Needle named could still be
  embalmed after Cursecloth Wrappings gave it embalm. The abilities that effects
  give to cards are listed apart from the printed ones, and that list never
  asked whether the source's name was banned. It now asks for each ability.
  Guard: the scenario "Revoker stops an ability that an effect gave a card in a
  graveyard".

- "It deals damage equal to its power" read 0 for a creature that a reflexive
  ability carried and that had left the battlefield, so bolting the creature in
  response prevented all of its damage. Amounts had a last-known-information
  case for the object triggered on but not for the carried one. Guard: a
  scenario on Vivien's Invocation removes the creature before the damage.

- Hydroid Krasis, when cast with X of 6, gained 0 life and drew no cards, and
  Old Stickfingers revealed for an X of 0: the X of a "when you cast this spell"
  ability was never read from its spell. Guard: a scenario on Hydroid Krasis
  casts it with a nonzero X.

- Gruesome Menagerie offered an end to the picks even when a mana value still
  had a creature card to choose. It now requires a pick from each available mana
  value in order before returning the cards together. The card's scenario checks
  that an empty mana value is skipped and each later choice is mandatory.

- A resolving spell that said “copy this spell” made no copy. The engine had
  already taken the spell's entry off the stack to run its instructions. The
  copy effect now also checks the entry held by the resolution. Two card
  scenarios guard this path. Sevinne's Reclamation returns a second land after
  flashback, and the opponent copies String of Disappearances to return a
  different creature.

- An increase in what an activation costs, read from its targets, also reached
  triggered abilities: the code that offers targets asked only whether the thing
  on the stack was not a spell. An opponent's enters trigger could then not
  target a Merfolk under Kopala, Warden of Waves. It now asks only of
  activations (CR 602.2b). Guard: the scenario "Kopala does not tax an
  opponent's triggered ability".

- Ashes of the Abhorrent left abilities that effects had given to graveyard
  cards, such as an embalm from Cursecloth Wrappings, open to activation: those
  are offered by their own code, which never asked about prohibitions. It asks
  now (CR 101.2). Guard: the scenario "Ashes stops an ability that an effect
  gave a card in a graveyard". No type stops a new way of offering an activation
  from skipping the question.

- A modal activated ability could offer a mode whose every target cost more than
  its player could pay, since only spells had their modes checked against what
  targets add to a cost. Guard: the scenario "Kopala leaves out a mode whose
  every target costs more than is left".

- With two Mechtitan tokens made by one activation (Doubling Season), neither
  token leaving the battlefield returned the exiled cards. A delayed ability
  that carries several objects keeps them as a group, and the leaves matcher
  compared only the single-object slot, so it never fired. It now fires when the
  first object of the group leaves (CR 603.7b). Guard: the two-Spirit scenario
  of Ugin, the Ineffable, whose delayed ability always carries a group.

- A Bronze Tablet that a creature had mutated onto gave the other player one of
  its cards and let its controller own the other. The effect finds "this card"
  in exile with `Objects::ThisIn`, which named one slot, although an effect that
  finds what a merged permanent became finds all of its cards (CR 731.3c). It
  now names every card that went to exile together. Guard: the scenario "Every
  card of a Tablet that something mutated onto is given away". No type tells one
  card from the cards of one permanent.

- While adding "if a Pirate was exiled this way", "exile until this leaves"
  moved permanents without recording what they were, so the new condition would
  have read false after it. The engine has several instructions that exile, and
  each records for itself. Guard: none; a shared door for exiling a permanent
  would be needed, and review found this one before it landed.

- Tempest Efreet and Timmerian Fiends could give away the wrong card once their
  own card had moved again before the ability resolved. The engine looked for
  the sacrificed card in its slot, but a shuffle deals cards anew among slots. A
  merged creature also gave away only one of its cards. The ante store now
  follows the cards themselves (`State::follow_cards_of`). Guard: the scenarios
  "Fiends that a shuffle and a search put back onto the battlefield are found",
  "A Clone of the Fiends trades itself, wherever it is by then" and "Every card
  of an Efreet that something mutated onto is given away".

- When a regeneration shield saved Dryad Arbor from Pooling Venom, the engine
  kept a snapshot of the land as if it had left the battlefield. The destroy
  instruction can record the Aura's host before it knows if the host will leave.
  It now drops snapshots for permanents that stay. Guard: the engine invariant
  that a phased-in permanent has no last-known information, exercised by the
  generated Pooling Venom scenario with regeneration shields in
  `exhaust::every_scenario::part_44`.

- The invariant check on granted abilities panicked on a static ability that
  leaves its own permanent out with a filter, `Not(OneOf(This))`: the layers
  granted nothing to the source and the reference calculation expected a grant.
  A filter read by itself knows no source and answers that "this" matches
  nothing, so its negation matched the source too. The reference now reads the
  source's identity. Guard: the test `granted_to_others`. No type stops another
  caller of `Filter::matches` from asking about "this".

- When a creature dealt combat damage to one token of a stack of blocking
  tokens, every token of the stack remembered that creature as a source that
  damaged it. An undamaged one that something else killed later in the turn then
  triggered "whenever a creature dealt damage by this creature this turn dies".
  `note_permanent` in `engine/crates/vellum_rules/src/combat/damage/records.rs`
  noted the source on the stack before the damaged tokens were split from it. It
  now leaves the note to `mark_stacked_blocker_damage`, as the kinds of source
  already did, and both are written by the one function `note_damager`. Guard:
  `a_token_dealt_none_of_the_damage_does_not_remember_its_source` in
  `engine/crates/vellum_rules_tests/tests/all/combat/stacks/dealt.rs`.

- "You may put that card on the bottom of your library" asked its question when
  the library was empty and no card had been revealed, so a yes did nothing. CR
  608.2d says that a player can't choose an impossible option. `may.rs` skipped
  the question for a reveal and an exile of nothing, but not for a card put into
  a library. It now skips that one too. Guard: the scenario "An empty library
  reveals nothing and asks nothing" in
  `engine/crates/vellum_cards/src/library/revealed_copies.rs`. No lint can find
  the class, because an instruction that names nothing is legal on its own.

- "Put it on the bottom of your library" left the top card where it was for
  Vivien's Grizzly, Cabaretti Ascendancy, Bucolic Ranch and Ajani, Sleeper
  Agent. The instruction acted only on objects outside the library, so a card
  just revealed or looked at there was skipped. `zones::put_instruction` now
  moves such a card within its library. Guard: the scenarios of Deceiver of Form
  in `engine/crates/vellum_cards/src/library/revealed_copies.rs`, which look at
  the library afterwards. The four cards passed their checks because no scenario
  of theirs does, which their `proof` debt says. No lint can find the class,
  because leaving an object in its zone is right for every other zone.

- A creature whose base toughness became that of one that had died as a 3/-1 got
  toughness 0. `settle_base` read its amount as a count, which is never below
  zero, but CR 107.1b keeps a negative number where an effect sets a power or
  toughness. It now reads the signed value. Guard: the scenario "A creature that
  died in response lends the negative toughness it had" in
  `engine/crates/vellum_cards/src/library/revealed_copies.rs`. No lint can tell
  a count from a power, because both are an `Amount`.

- "Defending player can't cast spells" would have named the wrong player for a
  creature that attacks a planeswalker whose controller was changing. The layers
  find whom a static ability's rule is for while the results they are computing
  are not stored yet, and the first version asked `State::defending_player`,
  which reads the planeswalker's controller from the old results. It now reads
  the controller that the layers have just settled (`attacked_by` in
  `engine/crates/vellum_rules/src/continuous/layers/player_rules.rs`). Guard:
  `State` refuses to read stale results in debug builds ("derived read while
  dirty"), which
  `a_rule_for_the_defending_player_is_for_the_player_its_creature_attacks` now
  reaches with a planeswalker.

- A spell could ask its caster to reveal a card that they had to exile for mana,
  or one that lost the required subtype when they sacrificed a permanent for
  mana. The mana planner now checks the cards left in hand for each cost
  alternative after mana abilities resolve. Two Daring Buccaneer scenarios cover
  exiling Simian Spirit Guide and sacrificing Maskwood Nexus.

- Eliminate the Competition, cast from the library with Falco Spara, offered an
  X that counted Falco itself, the only creature with the counter that the cast
  also removes. With that X announced, no creature could be sacrificed. The
  bound on X counted the creatures for the sacrifice alone. It now asks whether
  every part of the cost can be paid together with that X. Guard: the scenario
  "X leaves the creature whose counter the cast from the library takes", and
  `payable::check`, which refuses a card that prints such a part beside another.
  No check covers a part that a permission adds.

- "You may transform it" asked its question even when the permanent could not
  transform, such as one whose card has a single face. A player can't choose an
  impossible option (CR 608.2d), so `interpret/may.rs` now asks only about
  permanents that `transform::transformable` says would turn over. Guard: the
  scenario "Vildin-Pack Alpha asks nothing about a Werewolf with one face" and
  `a_permanent_that_cant_transform_is_not_asked_about`. No lint finds the class,
  because each effect has its own reasons for being impossible.

- With a spell whose escalate cost taps creatures already cast and still on top
  of the stack, a second spell with convoke could not be cast with the last
  untapped creature. The creatures kept from convoke for escalate were found
  from the modes that the top spell of the stack remembers, and a spell
  remembers them until it leaves the stack. Two alike tokens in one token stack
  were also kept whole where escalate needed one, and a spell that only convoke
  could pay for was not offered at all. Only the payment of the spell being cast
  now keeps creatures, and it counts tokens. Guard: the tests of
  `vellum_rules_tests`' `escalate` module. No type tells a spell being cast from
  one that has been cast, so nothing stops the class.

- Cycling Resounding Thunder offered Bloodfeather Phoenix's return from the
  graveyard, although the damage came from a card that was no spell. The
  trigger's source filter checked card type and controller only, and Oracle's
  "instant or sorcery spell" also means an object on the stack (CR 112.1). The
  filter now includes `Filter::InZone(Zone::Stack)`. Guard: the scenario
  "Bloodfeather Phoenix stays when a cycled card that is no spell does damage".
  No check catches the class, because the filter for a card type cannot tell
  whether the Oracle text says "spell" or "card".

- A full `vellum_scenario dump`, the listing the `oracle` check plays, died
  before writing any scenario on The World Tree: "player 0's deck has 102 cards,
  more than the 100 this layout holds". The generator builds a library with one
  more matching card than a search may find, and "any number of" is written as
  255, so it put every implemented God into the library. That stayed under the
  limit until enough Gods were implemented. Such a search now gets three
  matches. Guard: the card's own `card-scenarios` check generates these
  scenarios, but it runs only when the card or the generator changes, so a new
  God alone cannot fail it any more.

- A delayed triggered ability that names two events ("when you next cast an
  instant or sorcery spell or activate a loyalty ability") could only trigger on
  the first: `match_delayed` read the head of `Trigger::also` alone. It now
  takes whichever event is of the kind that happened. Guard: the scenario
  "Repeated Reverberation copies a loyalty ability twice". The step and
  leaves-the-battlefield matchers of delayed abilities still read the head event
  only, which no card needs.

- When several creatures in one token stack became renowned, each of two alike
  watching tokens ("whenever a creature you control becomes renowned, put a
  +1/+1 counter on this creature") got one counter instead of one for each
  creature. `resolve_per_member_self` in
  `engine/crates/vellum_rules/src/stack/batch/members.rs` drops the triggers
  beyond the number of watching tokens for the events in its list, which is
  right only for an ability about its own permanent. It now does so for this
  event only when the trigger's subject is "this". Guard:
  `each_watching_token_hears_each_creature_that_becomes_renowned` in
  `engine/crates/vellum_rules_tests/tests/all/batched_triggers/each_token.rs`.
  No lint can find the class, because whether one event can happen several times
  depends on the event and the subject together.

- A trigger on an activated ability of a permanent (Immolation Shaman) missed an
  ability whose cost sacrificed its own source, such as Evolving Wilds', and
  would have fired on a land channeled from a hand. Nothing kept the source's
  last-known information unless another card made the game record it, and where
  one did, a row for a card discarded from a hand looked like a permanent's. The
  cost now records the permanent it removes, and the matcher first asks that the
  ability works on the battlefield. Guard: Immolation Shaman's scenarios. No
  type says whether a departed source was a permanent, so no lint catches the
  class.

- A modal spell whose targets must share a creature type or have different
  controllers kept no record of one that had left, so the other was wrongly
  illegal: Raise the Draugr returned neither card after one was exiled in
  response. The capability scan read only an ability's own targets, and a modal
  spell's targets are its modes'. It now reads both. Guard: the scenario "one of
  the two leaves the graveyard and the other still returns". No type catches the
  class, because `Ability::targets` is empty for a modal spell by design.

- Chandra's Spitfire and Wildfire Elemental triggered twice when two sources
  dealt noncombat damage to one opponent at the same time. The definitions
  counted each source. They now watch for noncombat damage dealt to each
  opponent in one event. The scenario "Spitfire and Wildfire Elemental each
  trigger once for Lukka's damage" checks simultaneous damage and ordinary
  combat damage.

- Kroxa, Titan of Death's Hunger would have drained an opponent who discarded
  Obstinate Baloth, because a discard that a replacement effect put onto the
  battlefield was read through `Objects::Discarded`, which keeps only cards now
  in a graveyard or in exile. `Players::DidntDiscard` now reads every card the
  discard moved (CR 701.9c). Guard: the scenario "A discard that puts Obstinate
  Baloth onto the battlefield is a nonland discard". No type can find the class,
  because both readings are lists of the same cards.

- A Pathway land, such as Brightclimb Pathway, could be played only as its front
  face, so its other color of mana was out of reach. `Opt::PlayLand` named only
  the card, and `land_face` took the first face that is a land, on the
  assumption that no modal double-faced card has two (CR 712.9). A second face
  is now offered as `Opt::PlayLandFace`, and each question a land asks as it
  enters keeps the face. The generated scenario "play back face" had played the
  front face of these cards without saying so. Guard: it now names the back
  face, so every card with two land faces is played both ways against XMage and
  Forge, and the rules tests in `land_faces.rs` cover a permission for one face.

- With Falkenrath Gorger out, a Vampire that prints madness and was discarded to
  pay a cost or to hand size was exiled by its printed madness without asking
  its owner, who may choose either (CR 616.1). A replacement effect's choice is
  asked only in a run that can stop, and only resolutions opened one, so the
  first candidate was taken. Such a payment and the cleanup discard now run as
  an action that can stop (`discard_may_ask` in
  `engine/crates/vellum_rules/src/keywords/madness.rs`). Guard: the scenarios "A
  discarded Vampire with two madness costs is cast for its mana cost" and "A
  Vampire discarded to hand size with two madness costs asks which applies". No
  check finds the class, because a run that no state could foresee asking takes
  the first candidate on purpose.

- A land card in a graveyard was marked as castable, and the client showed it
  beside the hand, while a permission to cast spells from the graveyard accepted
  something its face has (an artifact land under Noctis, Prince of Lucis, or a
  land with cycling under Abandoned Sarcophagus). The player was never offered a
  way to play it. `castable_from_graveyard` in
  `engine/crates/vellum_rules/src/casting/legal/ways.rs` asked the permission's
  filter of every playable face, and a land's face is playable. It now leaves
  out lands, which are never cast (CR 305.9). Guard: the test
  `a_permission_to_cast_spells_marks_no_land_as_castable`. No type tells a face
  that is cast from one that is played as a land.

- A spell that costs an opponent's exiled card (Processor Assault) could be
  offered with no card to pay it, when it was itself the only such card: a
  player may cast a spell that an opponent owns from exile. The first draft of
  `candidates` in `engine/crates/vellum_rules/src/casting/parts/process.rs`
  listed the opponents' cards without leaving out the card the cost is on, which
  every other zone's list does. Guard: its `itself` argument, which each caller
  must give, and `a_spell_cast_from_exile_does_not_pay_for_itself` in
  `engine/crates/vellum_rules_tests/tests/all/processing.rs`.

- A throw could hit a whole batch of identical tokens in one cell because the
  large game layout stored the batch in a single slot. A game with a throw that
  can hit tokens now keeps them in separate slots. A rules test checks that two
  tokens created together occupy two cells. Another checks that the aim prompt
  still identifies the mat when its only card was picked automatically.

- Nahiri's Lithoforming could stop offering identical land tokens after the
  first was picked in a Large game. The sacrifice picker removed the entire
  stack of tokens from its choices. It now splits one token off each time.
  Guard: the Forest Dryad scenario in `library/land_entry_and_sacrifice.rs`.

- Myriad Construct could sacrifice itself after another player gained control of
  it in response to its trigger. The definition tried to make the current
  controller sacrifice it. The trigger now sacrifices it only if the trigger's
  controller still controls it (CR 701.21a). Guard: the Aladdin scenario in
  `library/land_entry_and_sacrifice.rs` also checks that the trigger still makes
  tokens.

- A multiplayer game could stall when a player lost and a permanent returned
  from exile as that player left. The engine treated the returning card's choice
  as a capacity failure. It now passes the question back to the replay that is
  applying the losses. A three-player scenario chooses a color for Coldsteel
  Heart when the owner of Banishing Light leaves.

- A player could not order life gain replacements after Exquisite Archangel
  saved them from lethal damage. The state-based check applied the first one
  because it had no way to pause after moving the Angel. The check now replays
  the player's recorded choices. A scenario adds one life before doubling the
  gain and checks for 42 life.

- A player with two Exquisite Archangels could lose one without choosing it when
  a spell or ability made them lose the game. The engine could pause for the
  choice only during state-based actions. The replacement index now also enables
  choices during resolution. A scenario with Final Fortune requires the player
  to choose which Angel goes to exile.

- An Angel dealt lethal damage as its controller lost could go to the graveyard
  even with a regeneration shield. Other dying creatures could trigger on the
  life gain. The loss replacement moved the Angel separately from the other
  state-based actions. It now uses the same destruction replacements and
  simultaneous moves. Scenarios with Death Ward and Epicure of Blood check the
  destination and the absence of a life gain trigger.

- An Aura that left the battlefield together with the enchanted artifact could
  fail to copy it. The copy instruction looked for a current permanent even when
  the Aura's last known attachment identified a departed one. It now reads that
  object's copiable values. A scenario with Nevinyrral's Disk checks the copy
  after both permanents leave.

- A player who controlled a Saga that an opponent owned saw its creature come
  back under the opponent's control after the last chapter exiled and returned
  it (Shiva, Phoenix, Bahamut, Ifrit, Esper Terra, The Great Synthesis and The
  Grand Evolution), and so did a Galian Beast that died under another player's
  control. The definitions used `return_to_battlefield`, which means "under its
  owner's control", for text that names no controller (CR 110.2a). They now put
  the card onto the battlefield under the ability's controller. Guard: the
  scenario "Shiva returns as Jill to the player who controlled chapter III". No
  check catches the class, because the card text renders the same whether or not
  Oracle text names the owner.

- "As long as another Knight entered the battlefield under your control this
  turn" (Swordsworn Cavalier, Saddled Rimestag) did not begin to apply as the
  Knight entered, but only when something else made the layers apply again. An
  entry is noted after the layers have applied to the arrivals, and the fact
  that a change in a tally marks their results stale (`Tallies::in_layers`) was
  not set for `Condition::EnteredThisTurnUnder`. `tally_reader` in
  `engine/crates/vellum_kernel/src/table/capability/facts/tallies.rs` now sets
  it. Guard: the scenario check compares the layer results with a fresh
  recompute after each action, and the scenarios of Saddled Rimestag and
  Bellowing Elk in `engine/crates/vellum_cards/src/library/standing_reads.rs`
  now have a creature enter while such an ability applies.

- A search for a card "with mana value less than Sisay's power" (Sisay,
  Weatherlight Captain) found nothing, whatever that power was. A filter that
  names its source's power reads the number its reader passes in, and
  `compared_with` in `engine/crates/vellum_rules/src/actions/search.rs` passed
  the ability's X, which is 0. It now passes the source's power, or its last
  known power once the source has left. Guard: the scenarios "Sisay finds only a
  card with mana value strictly below its power" and "The search uses the power
  Sisay had as it left the battlefield" in
  `engine/crates/vellum_cards/src/library/standing_reads.rs`. No lint can find
  the class, because a number passed in doesn't say what it counts.

- Under Ashiok, Dream Render, an opponent's Doomsday still looked through its
  controller's library and found cards there. `cards_instruction` in
  `engine/crates/vellum_rules/src/actions/choose_cards.rs` searches a library
  itself and never asked `rule_change::cant_search_own_library`, as the two
  other searches do. It now does. Guard: the scenario "Ashiok stops Doomsday
  from finding cards in its controller's library" in
  `engine/crates/vellum_cards/src/library/opponent_rules.rs`. No lint can find
  the class, because a choice among a library's cards is written as any other
  choice of objects.

- A permanent that enters with counters for an amount that
  `engine/crates/vellum_rules/src/replacement/entering.rs` does not list would
  have entered with none: the catch-all arm reads any other amount as what was
  exiled to pay, which is 0. The card check refuses an amount that its own list
  in `engine/crates/vellum_card/src/check/replacement.rs` lacks, so a new one
  must be added to both, and only the first omission is reported. Guard: the
  scenario "Embodiment of Agonies counts each mana cost in the graveyard once".
  No type holds the two lists together while the check is a `const fn` in a
  crate that cannot see the interpreter.

- Repel the Vile could leave its caster with no legal mode. The offer counted
  the spell in hand, so Psychosis Crawler appeared to have four power. Moving
  the spell to the stack reduced its power to three. When continuous effects
  read hands, the engine now checks modes and targets after moving the spell on
  a copy of the state. The Repel the Vile and Reave Soul scenarios in
  `engine/crates/vellum_cards/src/library/target_words.rs` guard both losing and
  gaining a legal target.
  [Fix](https://github.com/thurn/vellum/commit/6c052ba410a45a75d578dcd6a5917ba1af874b26).

- Tandem Takedown offered to have both creatures on the battlefield deal damage,
  leaving no other target to take it. Either creature could deal damage alone,
  so counting individual choices gave the wrong maximum. The engine now reserves
  enough distinct targets for every later group. The Tandem Takedown scenarios
  in `engine/crates/vellum_cards/src/library/target_words.rs` check the choices
  with two creatures and with three.
  [Fix](https://github.com/thurn/vellum/commit/6c052ba410a45a75d578dcd6a5917ba1af874b26).

- A player could be offered a spell of a particular kind from a face-down card
  in exile they were not allowed to examine. The offer checked the spell's face
  without checking permission to look. The engine now records that permission
  separately from knowledge of the card. A test in `gained_in_exile.rs` checks
  the offer with two known cards and permission to look at only one.

- A search could choose a guaranteed draw over a three-in-four chance to win
  because every visit to a fixed world repeated the same coin flips. The kernel
  now lets search replace the stream for flips, rolls and random picks without
  changing the shuffle stream. The tests in
  `engine/crates/vellum_search/tests/all/chance.rs` check the move and the
  outcomes within one tree, including when the game outgrows `Small`.

- Previewing a Room unlock panicked when its cost needed mana from tapping two
  creatures with Supportive Parents. The offer counted the mana, but the payment
  could not ask which creatures to tap. Both the offer and the choice of how
  much life to pay now count that mana only after the player activates the
  ability at priority. The Porcelain Gallery test in `taps_beside_mana.rs`
  checks the offer before activation and unlocks the door afterward.

- A player controlling another player's turn lost sight of a card the other
  player manifested. After the move to the battlefield, `manifest_together` hid
  the face from everyone except the player who manifested it and anyone who
  already knew it. It now also keeps the face visible to the player who controls
  that turn. The shared-library test in `entering_visibility.rs` checks both
  players' knowledge against a fresh layer calculation.

- Several identical triggered abilities that each dealt 1 damage could trigger
  "whenever this deals 2 or more damage" in a `Large` game. The engine resolves
  such a stack of abilities as one, unless something in the game tells the
  resolutions apart, and the list of those things in
  `engine/crates/vellum_rules/src/stack/batch/mod.rs` lacked a listener for what
  a source deals at one time (`EventKind::DealtTotal`). Guard: the test
  `every_trigger_of_a_batch_deals_its_damage_at_its_own_time`. No type links an
  event kind to that list, so a new kind raised by damage must be added by hand.

- In a game that keeps equal tokens as one stack (the `Large` layout), "for each
  of those tokens" took one token off the stack at a time, and the token taken
  off was no longer one of "those". An Equipment that the first token took was
  therefore offered again for the second one. `Run::for_each_object` now adds
  each token it takes off a stack to the objects of the instruction before.
  Guard: `attach_each_token.rs` in `engine/crates/vellum_rules_tests` attaches
  two Equipment to three such tokens. No type can find the class, because a slot
  doesn't say which stack it was taken from.

- "Whenever it deals combat damage to a player this turn, exile that many cards"
  (Fire Giant's Fury) exiled none. A delayed ability that carries an object kept
  the number it was made with, which is 0, in place of the damage. It now takes
  the damage of the event. Guard: the card check refuses a carried number on
  such an ability (`counts_damage` in `vellum_card`'s `check/trigger.rs`), so
  its number can only be the damage.

- Orvar, the All-Form's discard trigger was lost in a shared-deck game when the
  discarded card was exiled instead of put into the graveyard. The rules looked
  for the discarder only among the players who put cards into the shared
  graveyard, and an exiled card is not there. `discarded::by_opponent` now falls
  back to the card's owner. Guard: two tests in
  `engine/crates/vellum_cards/tests/shared_zones.rs`, one for each zone. Found
  and fixed in the session that added the trigger.

- Realmwalker didn't let its controller cast a creature card that an effect
  gives the chosen type off the battlefield, as Maskwood Nexus does. The reader
  of permissions to cast from the top of a library compared the chosen type with
  the types printed on the card. It now asks `Spelled::of`, as the rules about
  what spells cost do. Guard: the scenario in `realmwalker.rs`. Found and fixed
  in the session that added the permission.

- A card with madness that its owner discarded and then chose not to cast was
  not remembered as discarded, so nothing that asks "you discarded this turn"
  (mayhem, Shadow of the Grave) found it in the graveyard. The engine noted a
  discard only for a card that went straight from the hand to the graveyard, and
  madness exiles the card first. CR 702.35c says that such effects can find the
  card. Madness's triggered ability now notes the discard as it puts the card
  into the graveyard (`remember_uncast` in
  `engine/crates/vellum_rules/src/keywords/madness.rs`). Guard: the scenario
  "Shadow of the Grave returns a card whose madness was declined" in
  `engine/crates/vellum_cards/src/library/discards_and_named_casts.rs`.

- An opponent who had seen a player's hand still knew which of its cards was
  cloaked or manifested from it (Vannifar, Evolved Enigma), though the card went
  down without being shown. `manifest_together` in
  `engine/crates/vellum_rules/src/actions/manifest.rs` kept what each player
  knew of a card wherever it came from. For a card from a hand it now forgets
  that, and what the others knew of the rest of the hand, as a face-down cast
  already did. Guard:
  `cards_put_down_as_artifacts_are_hidden_and_not_manifested` in
  `engine/crates/vellum_rules_tests/tests/all/manifest.rs`. Every effect that
  puts cards from a hand onto the battlefield face down goes through that
  function.

- A save of a game with a cloak or disguise card brought a copy of a plain
  face-down 2/2 back with ward {2}. A checkpoint wrote each copy by its name,
  which is empty for every copy of a face-down permanent, and restored the first
  definition with no name.
  `engine/crates/vellum_save/src/checkpoint/nameless.rs` now gives each such
  definition a word of its own. Guard:
  `copies_of_differently_face_down_permanents_survive_checkpoint_recovery` in
  `engine/crates/vellum_session_tests/tests/checkpoints.rs`.

- A modal instant or sorcery whose extra modes depend on a cost ("If this spell
  was kicked, choose …") would have been offered only its printed count, because
  `mode_bounds` read `Condition::Paid` as an ability does, and what the spell
  being cast pays is only on its stack entry. No card had the clause on a spell
  until Inscription of Ruin. It now reads the casting options of the stack
  entry. Guard: the kicked scenarios of
  `engine/cards/cards_2020_h2/znr/inscription_of_ruin.rs`.

- Kozilek's Command offered "Exile target creature with mana value X or less"
  only while some creature had mana value 0. A spell's modes are chosen before X
  (CR 601.2b), and the modes that were offered had to have their targets with an
  X of 0. A mode is now offered where some X that its caster can pay for gives
  it targets, and only such an X can then be announced. Guard:
  `engine/crates/vellum_rules_tests/tests/all/modes_by_x.rs` covers modes whose
  targets X counts and modes whose targets are compared with X.

- "Shares a creature type with it" found nothing once the source had left the
  battlefield (CR 608.2h): a Tajuru Paragon destroyed with its trigger on the
  stack took no card. A game keeps a departed source's last known types only if
  a card asks for them, and `SharesCreatureTypeWithObjects(This)` did not ask.
  It now does (`table/capability/facts.rs` in `vellum_kernel`). Guard: the test
  `a_destroyed_tajuru_paragon_still_shares_its_creature_types` in
  `engine/crates/vellum_cards/src/tests/departed_types.rs`.

- A cost whose sacrifice settles X (Nahiri's Sacrifice, Sidisi, Regent of the
  Mire, Scrap Welder) offered permanents that can't be sacrificed. `choices` in
  `engine/crates/vellum_rules/src/casting/x_from_cost.rs` lists the permanents
  itself rather than through `casting::parts::candidates`, and it had no test
  for "can't be sacrificed". It now asks `cant_sacrifice_to_pay`, as every other
  cost of a spell or an activated ability does. Guard: the scenario "Yasharn
  leaves Nahiri's Sacrifice no creature to give it an X" in
  `engine/crates/vellum_cards/src/library/paying_life.rs`. No lint can find the
  class, because a list of permanents doesn't say that it is for a sacrifice.

- The card check accepted a definition that returned a creature to its owner's
  hand and then asked `Condition::Is(those(), Filter::Tapped)`, which is always
  false because a card in a hand is never tapped (CR 400.7). The check knew what
  `those()` was after a sacrifice or a choice but not after another move. Guard:
  `status_of_those` in `vellum_card`'s `check/those.rs` refuses a condition on a
  permanent's status once `those()` has left the battlefield.

- A Mockingbird cast with {R}{R} that copied Vibrance triggered nothing, and a
  Clone that copied a Mockingbird was never offered Mockingbird's own "enter as
  a copy" choice, though it applies to the Clone (CR 616.1f). A spell recorded
  the mana spent on it only if its own face read it, and only the first ability
  to have a permanent enter as a copy was applied. Guard: a game with a card
  that enters as a copy and one that reads the mana spent now has
  `Capability::CopiesReadManaSpent`, derived from the card definitions rather
  than from the spell's face, and card scenarios in `mockingbird.rs` cover both
  cases.

- A creature that entered with two riot counters under Hardened Scales got 4
  +1/+1 counters instead of 3, as did one with a counter of its own and riot's.
  Each counter chosen as it entered (riot, unleash, devour, tribute) was put
  through the replacement effects of counters on its own, so "plus one" applied
  once per choice (see CR 614.5). The counters of a kind are now summed first
  and `settle_entering_counters` runs once per move, after every entry choice,
  so a choice can only add to the sum. Rules tests in `entry_choices_counters`
  enter creatures with two sources of counters under an addition and a doubler.

- A cost that depends on what a spell targets was added to or taken from the
  total after a minimum such as Trinisphere's, instead of before it (CR 601.2f).
  Lightning Bolt aimed at Boreal Elemental under Trinisphere was priced at
  {4}{R} instead of {2}{R}, so with three lands the Elemental was not offered as
  a target. Guard: the checks of unchosen targets no longer adjust a finished
  total. They pass the amount to `total_cost_raised`, which counts it with the
  other increases and reductions, and rules-library scenarios play both
  directions under Trinisphere.

- "Move a counter from [one permanent] onto [another]" (Nesting Grounds, Simic
  Fluxmage) destroyed the counter when the second permanent couldn't have it, as
  a creature under Blightbeetle can't have a +1/+1 counter. `move_one` in
  `engine/crates/vellum_rules/src/zones/counters.rs` removed the counter and
  then tried to put it, though CR 122.5 says that nothing is removed when it
  can't be put. The instructions that move several counters already asked first,
  and `move_one` now asks too. The turn-based action that puts a lore counter on
  each Saga also ignored such a rule. An ability whose cost puts a counter on
  its own permanent (Devoted Druid) could be activated, because
  `activation_failure` asked about that part only of a cost that also takes
  chosen objects, and so could a loyalty ability whose cost puts counters.
  Guard: `engine/crates/vellum_rules_tests/tests/all/barred_counters.rs` and the
  library scenarios of the same name. No lint finds the class: code that calls
  `State::add_counters` directly may be right, as it is for a permanent that is
  only entering.

- Two creatures with infect that dealt combat damage to one creature at the same
  time put their -1/-1 counters on it one after the other, so an effect that
  replaces counters applied to each: Vizier of Remedies took away two counters
  where its ruling takes one. `apply` in the damage module put each source's
  counters as it dealt that source's damage. The counters now wait until all the
  damage of that time is dealt (`as_counters::keep`), and a scenario holds it.
  No type can say that several placements are one event.

- Two gaps in new replacement effects, found by review before they landed.

  - Doomsday's caster searched the whole library under an opponent's Aven
    Mindcensor. A choice of cards from "your library and graveyard" is a third
    place that searches a library, beside the two in the search module. No type
    ties the three together: each now asks `library_searched`, and a scenario
    for each holds it.
  - A shield counter was used up without a question where Soul-Scar Mage would
    put counters instead of the damage. The choice of the next damage modifier
    took any effect that prevents all the damage first, which is right only
    where nothing is lost by it. Scenarios now play both orders.

- An opponent could still pay tribute for a creature that can't have +1/+1
  counters put on it (Blightbeetle), so "if tribute wasn't paid" failed though
  no counter was put. `tribute` in
  `engine/crates/vellum_rules/src/replacement/entry_choice.rs` only added the
  counters to those the creature enters with, which the ban took away later. It
  now asks about the ban before the opponent does. Guard: the scenario "An
  opponent can't pay tribute" in
  `engine/crates/vellum_cards/src/library/bans_and_partial_prevention.rs`. No
  type stops the class, because the ban is on an event and a choice comes before
  it.

- Squee, the Immortal exiled by Elite Spellbinder cost its owner {2} more, and
  casting it after Unlucky Witness exiled it used up the one play that the
  Witness allows. An effect's permission always came before the permission that
  the card itself prints. `start::permission` now leaves out an effect's
  permission that offers nothing more than the card's own, which
  `exiled::prefers_printed` decides. Guard: a scenario for Squee in
  `graveyard_plays.rs` and a test in `casting_permissions.rs`. No type stops the
  class, because which of two permissions the player would choose depends on
  their terms.

- The engine panicked with "derived read while dirty" in four places where one
  step of a rule marked the layer results stale and the next step read them
  before they were computed again. A release build would have read the old
  results.

  - "Put a +1/+1 counter on each creature you control. They gain vigilance until
    end of turn" (Now for Wrath, Now for Ruin!), in a game with a static ability
    that reads a count of the turn: counting the counters left the results stale
    for the second sentence. `note_put` now refreshes them.
  - Two tokens created attacking, the second of which attacked a planeswalker,
    beside a static ability that asks which creatures are attacking. `aim` in
    `engine/crates/vellum_rules/src/zones/arrival.rs` now refreshes them after
    each token's choice.
  - Two creatures that stopped being creatures during combat beside such a
    static ability. `combat::prune` now refreshes them as each one leaves.
  - "Whenever you cycle another card for the first time each turn" (Valiant
    Rescuer), in a game with a static ability that reads a count of the turn:
    counting the cycling came just before its triggers were matched.
    `top_cycled` now refreshes them in between.

  Turning a card in exile face up (The Creation of Avacyn), counting an equip
  ability or an artifact's ability, and noting where a card was played from left
  the results stale in the same way, and now refresh them too. Guard: the
  kernel's debug assertion under the seeded fuzz searches finds the class, and a
  test for each of the four and for the exiled card is in `counters_put.rs`,
  `token_arrival.rs`, `devotion_condition.rs`, `cycling_triggers.rs` and
  `face_down_effects.rs` of `engine/crates/vellum_rules_tests/tests/all/`. No
  type stops the class.

- A creature became summoning sick when an effect gave control of it to the
  player who already controlled it, so it could not attack that turn. Geyadrone
  Dihada's last ability does this to each of its controller's own permanents
  with a corruption counter. `give_control` treated every control effect as a
  change of controller, and now compares the controllers first. Guard: the
  scenario "the last ability leaves your own creature able to attack" in
  `engine/cards/cards_2021_h1/mh2/geyadrone_dihada.rs`. No type stops the class,
  because an effect that repeats what is already so is legal.

- A later instruction that read "cards exiled this way" found nothing when the
  card had been exiled by an instruction that links it to its source ("exiled
  with this artifact"), so a roll of 1 to 19 with Wizard's Spellbook offered no
  copy to cast. `linked::exile_instruction` never told the resolution what it
  had exiled, as `actions::exile` does. The guard is the scenario "Wizard's
  Spellbook has a copy cast for {1} rather than its mana cost" in
  `engine/cards/cards_2021_h2/afr/wizards_spellbook.rs`. No lint can find the
  class, because an exile that later instructions don't read is correct too.

- A free cast offered by a reveal-until (Plargg, Dean of Chaos) put the other
  revealed cards on the bottom of the library even if the cast had moved one of
  them, as by drawing it with a mana ability that paid an additional cost. The
  cards were collected before the cast. They are now those still in the library
  after it. No type stops the class, and no scenario reaches it: it needs a cost
  paid during the free cast that draws.

- "Exchange your hand and graveyard" (Harness Infinity) moved the hand to the
  graveyard before the graveyard left it, so for a moment the graveyard held
  both sets and a card in it could see the other set arrive or leave. The
  graveyard's cards now leave first. No type orders two moves of one exchange,
  and no scenario can see the moment between them.

- A spell with {X} in its mana cost could not be cast with a legal X above the
  first illegal one. The values offered for X were counted up until one was
  refused, and one was refused where protection from the spell's mana value left
  it no target. Protection from odd mana values leaves every second X legal, and
  protection from every mana value but one leaves a single X. The payable values
  are now found first, and `without_protected` in
  `engine/crates/vellum_rules/src/casting/x_options/protected.rs` then takes out
  each illegal one. Guard:
  `protection_from_odd_mana_values_leaves_every_second_x` in
  `engine/crates/vellum_rules_tests/tests/all/quality_protection.rs`.

- Protection from a mana value read a source that had left the battlefield by
  its card, not as it last was (CR 608.2h). A Clone that had copied a creature
  with mana value 1 counted as mana value 4 for the ability that triggered as it
  died. `Qualities::of` in
  `engine/crates/vellum_rules/src/replacement/protection/quality.rs` now reads
  the last known mana value. The card table also accepted "odd" and "even" as
  the mana value of a protection, which the same file then ignored; it now reads
  them. Guard: the scenario "Lavabrink Venturer reads a dead Clone by the mana
  value of what it copied". The match in `Qualities::pass` keeps its wildcard
  arm, so no type stops a quality that the table accepts and the match lacks.

- A game in the `Small` layout offered the ability of Sustenance, an
  enchantment, to a player whose only mana was from Slobad, Iron Goblin, which
  pays only for artifacts. The check of an activation cost that takes a
  permanent ran out of room for the mana Slobad would make, and answered
  "payable" without noting that this was a guess. The note is what makes the
  engine move the game to `Large` before it offers the decision, so the offer
  stood, and `Large` refused the choice as out of range.
  `ActivationPayment::payable_with_funds` now answers through
  `mana::assumed_payable`, which leaves the note. Guard: `widened_decisions.rs`
  compares what both layouts offer in this position. No type stops the class,
  because a payment check may still turn `Full` into `true` by itself.

- An instruction to reveal the card just drawn could reveal cards from a
  replacement draw instead. The interpreter found the drawn cards by comparing
  the hand before and after the instruction. It now records the cards drawn by
  the original instruction as each draw happens. The rules scenario
  `A replacement draw supplies no card to reveal` checks that replacing the draw
  with two draws costs the planeswalker no loyalty.

- The engine panicked with "derived read while dirty" when a player committed a
  crime while a permanent with "whenever you commit a crime" (Rattleback
  Apothecary) was on the battlefield, in a game with a static ability that reads
  a count of the turn (Gallant Pie-Wielder). Counting the crime marked the layer
  results stale, and the crime's triggers were matched before they were computed
  again. A release build would have matched them against the old results.
  `top_crime` now refreshes them in between. Guard: the kernel's debug assertion
  finds the class, and every test in
  `engine/crates/vellum_rules_tests/tests/all/crimes.rs` now plays with such a
  static ability in the game. No type stops the class.

- An ability that costs "Unattach [this Equipment]" was offered when its mana
  could come only from sacrificing that Equipment or the creature it was on. The
  mana was paid first, nothing was left to unattach, and the ability resolved
  anyway. `spent.rs` in `engine/crates/vellum_rules/src/casting/legal/` kept
  mana abilities from taking a permanent that the cost exiles or sacrifices, and
  did not name the new cost. It now keeps both the Equipment and the creature.
  Guard: `an_equipment_that_a_cost_unattaches_is_not_sacrificed_for_its_mana`.

- A token that takes the triggered abilities of the cards exiled to create it
  (Vecna) was first linked to them after it had entered, so an "enters" ability
  among them never triggered, and the second link to a card already exiled with
  the permanent that paid stopped debug builds on an assertion. The token now
  shares the links as it arrives, and a card may be exiled with two sources.
  Guard: `vecna_has_the_triggered_abilities_of_the_exiled_cards` in
  `engine/crates/vellum_cards/tests/vecna.rs`.

- Players could name Bonecrusher Giant but could not name Stomp. The card name
  catalog omitted the alternative names of adventurer, omen and flip cards. It
  now includes those names. A Runed Halo scenario chooses Stomp and checks the
  legal targets when the opponent casts the Adventure. Meddling Mage scenarios
  choose each name of an adventurer card and an omen card and check that the
  opponent can cast only the other spell.
  [Fix](https://github.com/thurn/vellum/commit/f7bdc26564fb4ab4bf96d931072bc45d26b0ccba).

- A token that Kinzu of the Bleak Coven made, "except it's 1/1 and has toxic 1",
  no longer counted as a creature with toxic once it had left the battlefield.
  `State::had_toxic` read the printed face and the cards merged under it, but
  not the abilities that a copy exception gives, though the last known
  information keeps them with the copiable values. It now reads those too.
  Guard: `a_copy_that_left_had_the_toxic_its_exception_gave` in
  `engine/crates/vellum_rules_tests/tests/all/poison.rs`. No type says which
  parts of the copiable values a reader must ask.

- Chef's Kiss, while being written, reselected the targets of the spell but not
  of its copy: the instruction cleared what the instruction before had made
  ("those", the copies) before it read which spell it changed. Nothing stops an
  instruction from reading its operands too late. Guard: the Lightning Bolt
  scenario in `engine/cards/cards_2021_h1/mh2/chefs_kiss.rs`.

- Patriarch's Bidding, while being written, returned no card for a chosen
  creature type: the resolution passed a filter the value's number where it
  takes `ChosenValue::x`, the number plus one, and it dropped a choice of
  "another creature type", so a changeling stayed in the graveyard. A bare `u32`
  let the two be confused. Guard: the changeling scenario in
  `engine/cards/cards_2002/ons/patriarchs_bidding.rs`. legal targets when the
  opponent casts the Adventure.

- A creature that has the activated abilities of another permanent did not have
  those that the other one had only from a third. A Scheming Fence that chose a
  Scheming Fence that chose Llanowar Elves could not make mana. Every lent
  ability was left out of what a permanent lends, which kept two that lend to
  each other from asking each other forever. Effects that lend abilities now
  wait for the ones they depend on in layer 6 (CR 613.8), and each lends what
  the effects before it lent. Two that lend to each other apply in timestamp
  order, so the walk always ends. An activation limit is kept for each way that
  an ability came. Guard: `engine/crates/vellum_rules/src/reference/lending.rs`
  orders the effects a second time without the engine's table of grants, and the
  fuzzers compare the two. The chain and loop tests are in
  `engine/crates/vellum_rules_tests/tests/all/lent_by_permanents.rs`.

- In a shared-deck game, activating Spurnmage Advocate, whose two graveyard
  targets must come from one graveyard, panicked. Target completion asked for
  the controller of each card, and a card in the shared graveyard has neither a
  controller nor an owner. It now reads `controller_or_owner`. Guard:
  `an_ability_targets_two_cards_of_the_shared_graveyard_together` in
  `engine/crates/vellum_cards/tests/shared_zones.rs`; the fuzzers' assertion in
  `State::controller` finds the class, and no type stops it.

- The search could panic while choosing a dungeon after Acererak the Archlich
  returned to hand. The player answering during resolution could see stale
  controllers for the remaining permanents. The engine now refreshes the
  battlefield before asking for an inline answer. The replay tests in
  `vellum_rules_tests` check that every such answer sees current layer results.
  [Fix](https://github.com/thurn/vellum/commit/a4d2ea567b320fcb33a3f2a88f2a81202e2c05d5).
  [Fix](https://github.com/thurn/vellum/commit/243505e7a8b4d8cd3126e8f8aa288e0cbdd1838e).

- A creature that sacrificed itself to its own exploit ability was seen by no
  "whenever a creature you control exploits a creature" ability, not even one on
  another permanent: the code stopped once the exploiting creature had left the
  battlefield. It now matches the creature as it last existed there. Guard: the
  self-exploit scenario in `engine/cards/cards_2021_h2/vow/skull_skaab.rs`. No
  type stops the class.

- A permanent's own ability that said “put into a graveyard from the
  battlefield” could miss its death. The engine looked for the ability after the
  permanent had left. It now matches that wording with deaths, while “from
  anywhere” still checks after the move. The `graveyard_triggers` scenarios
  compare the two wordings with and without a creature that stops death
  triggers. They also check that an earthbent land returns from exile but stays
  in the graveyard when its death cannot cause a trigger.

- A static ability that counts the cards you own in exile by a quality, such as
  "as long as you own a card in exile that has an Adventure", still counted a
  card that had just been exiled face down, though such a card has no
  characteristics. The card moves to exile face up and is then turned face down,
  and only the move marked the results of static abilities out of date, so a
  result computed between the two stayed. Turning the card face down now marks
  them too. Guard:
  `a_power_counts_only_the_cards_with_flashback_you_own_in_exile` in
  `vellum_rules_tests` reads the power between the two steps. No type stops the
  class.

- A double-faced permanent with its back face up that became a copy of a
  daybound creature (Olag, Ludevic's Hubris) turned over at night, and again at
  every later state-based action check. Day and night read the face the copy
  showed instead of the face the card has up. Guard: a debug assertion that a
  permanent day or night turns over no longer mismatches, and a scenario in
  `ludevic_necrogenius.rs`.

- An activated ability that exiles X cards and says "X can't be 0" was offered
  with no card to exile, and the game then asked for an X with no legal value.
  The cost check took exactly X objects to be payable with none, because X may
  usually be 0. It now asks for as many as the least X. Guard: the generated
  scenarios of `ludevic_necrogenius.rs`, which activate the ability with an
  empty graveyard.

- Mana that says "Spend this mana only to activate abilities" (Boommobile) also
  paid for plotting and suspending cards from a hand, which are special actions
  and no activated abilities (CR 116.2). The engine runs a special action as an
  activated ability of its card, and `abilities_of` in
  `engine/crates/vellum_rules/src/mana/remembered.rs` read only which object the
  ability came from. `Keyworded::SpecialAction` now says what is being paid for,
  and only mana that names the action pays. Guard:
  `mana_for_activated_abilities_does_not_pay_for_a_special_action` in
  `engine/crates/vellum_rules_tests/tests/all/foretelling.rs`.

- A card with {X} in its mana cost that Dream Devourer gave foretell cost the
  whole of X. "Its mana cost reduced by {2}" was worked out from the printed
  cost alone, but X equals its announced value while the spell is on the stack
  (CR 107.3a), so what the printed generic mana leaves of the {2} comes off X.
  `with_options` in `engine/crates/vellum_rules/src/casting/costs.rs` now takes
  it off there. Guard:
  `the_reduction_of_a_given_foretell_cost_reaches_the_mana_for_x` in the same
  file of tests. No type stops the class.

- Twenty-one cards with disturb, such as Baithook Angler and Drogskol Infantry,
  could not be cast from the graveyard. The engine casts the back face for the
  disturb cost that this face lists, and these card files listed the cost only
  on the front face, which prints it. The back faces now list it, and the
  translator that drafts cards from Phase's data writes it on both. Guard: the
  definition check refuses a card whose faces disagree about disturb
  (`Malformed::Disturb`), so such a card file no longer compiles.

- In a four-player Commander game, the kernel invariant reported "a stacked
  token is named by another object or target" after a player conceded. A
  creature still remembered blocking a token that had left
  (`Memo::WasBlocking`), and a stack of two new tokens had since been made in
  that token's pool slot. The invariant compared memos with stacks by slot
  alone, though every reader of those memos checks the incarnation. The
  invariant now ignores a link whose object has left (`State::named_by_memos`).
  Targets, delayed triggers and carried objects had the same fault before.
  Guard: `Memo::link` lists every memo that links to an object, in one
  exhaustive match that the invariant and `State::forget_links_to` share, so a
  new kind of link can't skip the check. The test
  `a_memo_of_a_departed_token_does_not_name_a_stack_made_in_its_slot` in
  `vellum_kernel/src/stacks/tests.rs` covers it.

- A creature cast with mana from Treasures entered without its extra +1/+1
  counters when Kalain, Reclusive Painter arrived after the creature was cast.
  The spell remembers what made its mana, but the automatic payment reads what
  made each mana only when a permanent already on the battlefield asks about it.
  It now reads it for every spell that has to remember
  (`engine/crates/vellum_rules/src/mana/pay.rs`). Guard: the rules library's
  scenario "Treasures spent before Kalain arrives count as the creature enters",
  which pays automatically. No type stops the class: a new kind of spending must
  go through `spend_counted`.

- A creature token enchanted by Metamorphic Alteration, which makes it a copy of
  another creature, stopped a debug build as it died, and in a release build
  stayed that other creature in the graveyard. A token takes its latest copy
  effect with it as it changes zones, since a token copy is a copy wherever it
  is, and the Aura's effect was taken too, though it ends with the enchanting.
  `State::carried_copy` now takes only the effects that made the token, and the
  token is otherwise what it was created as. Guard: the scenario of
  `engine/crates/vellum_cards/src/library/entry_choices.rs` in which an
  enchanted token dies and the test
  `a_token_copy_leaves_an_auras_copy_effect_behind`. Debug runs check the
  invariants of copy effects at each step of both.

- Alpine Moon ("Lands your opponents control with the chosen name lose all land
  types and abilities") would have changed no land. The layers compared the
  chosen value with a permanent's types and colors only, so a chosen name
  matched nothing. They now compare it with the permanent's name, which is
  settled before layer 4. Guard: the kernel lists the chosen kinds that the
  layers can read in `read_by_the_layers`, and refuses a card that reads any
  other.

- The payment reference gave no answer for four creatures that could tap for one
  mana of any color or sacrifice themselves for mana. It listed five separate
  choices for each tap and exceeded its limit on starting pools. It now keeps
  the possible colors together for a single unit of mana.
  `one_mana_of_any_color_remains_one_choice_beside_a_sacrifice` checks a payable
  cost and an unpayable one on the same six creatures.

- With Hinata, Dawn-Crowned ("Spells you cast cost {1} less to cast for each
  target"), Wrap in Flames was not offered with two lands, though two targets
  make it cost {1}{R}. The price was checked with only the targets a spell must
  have, and with the fewest modes it may choose, so a lower price for optional
  targets or another mode was never found. The search for payable targets now
  tries those too wherever a target may lower the cost, and the numbers of
  targets and the modes offered are only those that leave the spell payable. A
  reduction for a target was also taken off before other cards' increases, so
  one that exceeded the spell's own generic mana was lost; it now comes after
  them. Guard: `target_costs` in `vellum_rules_tests` and the two scenarios in
  `engine/cards/cards_2022_h1/neo/hinata_dawn_crowned.rs`. No type stops the
  class.

- A stack of tokens with lifelink that blocked gained life as fewer events than
  it had tokens when some of them died to the same combat damage. With "you gain
  that much life plus 1 instead", its controller missed 1 life for each token
  that died. The events were counted from the stack after the damage, and the
  tokens dealt lethal damage had been split from it by then. They are now
  counted from the damage as it was assigned. Guard: the rules test
  `blocking_tokens_that_die_gain_life_too`. No type stops the class.

- Three faults in trample over planeswalkers, found in review before it landed.
  A stack of ten 1/1 tokens attacking beside the trampler counted as 1 damage
  towards the planeswalker's loyalty, because a share of combat damage is what
  each token of a stack assigns. Damage could go to the attacking player, when a
  stolen planeswalker left while the layer results were stale. And the excess
  went to the defending player even where they assign the damage themselves,
  because a creature with banding blocks. Guard: `trample_over_planeswalkers` in
  the rules tests covers banding. Nothing in the types says that a share is per
  token, so the comment on `spill` does.

- In a draft of Cavalcade of Calamity, two like creatures that attacked the same
  planeswalker made their controller choose an order for two identical triggers.
  The planeswalker was also dealt the damage after another player had gained
  control of it and the attacker had died. Each trigger carried the planeswalker
  in a group of its own, and nothing recorded who had controlled it. Triggers
  now share the group, and the group keeps the defending player
  (`State::carry_attacked`). Guard:
  `like_attackers_of_one_planeswalker_ask_for_no_order` in
  `engine/crates/vellum_rules_tests/tests/all/combat/attacked_damage.rs`.

- With "Lethal damage dealt to creatures you control is determined by their
  power rather than their toughness", ten copies of an ability that each deal 1
  damage resolved five at a time against a 2/5, though it dies after two. The
  step that resolves many copies at once compared the damage with toughness
  itself. Every such comparison in the rules now asks `lethal_total`. Guard: the
  test `a_batch_of_damage_stops_when_the_damage_reaches_the_power`. No type
  stops the class: new code can still read a toughness and compare damage with
  it.

- A player who cast a spell from the top of their library saw the next card
  before the spell became cast (CR 401.5), if a mana ability activated to pay
  for it asked them something. The code that reveals a library's top card waited
  only while the casting itself was the open question. It now asks
  `State::being_cast`, which also finds a casting that waits for such an answer.
  Guard: the same function tells `LentFrom::LibraryTop` that a spell is being
  cast, so both agree. No test reaches the case, because it needs a mana ability
  that asks a question during a cast from a library.

- Nobody drew a card when Hold for Ransom's granted ability sacrificed the Aura,
  or when the Aura left while that ability waited. "Its controller draws" reads
  the last known information of what granted the ability, and nothing recorded
  it. The rules now record it in both cases. Guard: the rules library's two Hold
  for Ransom scenarios.

- A spell whose filter compares a permanent with the one its cost sacrificed
  ("shares a card type with the sacrificed permanent") made no opponent
  sacrifice anything. The spell records what its cost took only when its effect
  names it, and the test for that did not look inside a filter. It now does, for
  this filter. Guard: the three-player scenario in
  `engine/cards/cards_2022_h1/snc/fatal_grudge.rs`. No type stops the class: a
  new filter that holds an object must be added to
  `Filter::shares_a_paid_type`'s callers.

- Under a new permission to cast only spells with exactly three colors, a
  three-color morph card in exile could be cast face down, as a colorless spell
  (CR 708.4). The offer of a face-down cast read only the permission for the
  front face. It now asks for one that accepts the face-down spell. Guard: the
  scenario "a three-color morph card is not cast face down" in
  `engine/cards/cards_2022_h1/snc/meeting_of_the_five.rs`. No type stops the
  class.

- With Tezzeret, Betrayer of Flesh on the battlefield ("The first activated
  ability of an artifact you activate each turn costs {2} less to activate"),
  Dimir Signet's "{1}, {T}: Add {U}{B}" cost its full {1} as the first
  activation of the turn. The mana solver read one price for each mana ability
  before it activated any, so the reduction was left out for all of them. It now
  plans such an ability as two activations, one with the price of the first and
  one with the price of a later one, and `Firsts` in
  `engine/crates/vellum_rules/src/mana/firsts.rs` says which may come next. A
  mana ability of an artifact land's basic land type, activated in a sequence of
  priced abilities, was not counted as an artifact's either, and now is. Guard:
  `plans_with_a_first_ability_agree_with_the_brute_force` in
  `engine/crates/vellum_rules_tests/tests/all/first_and_next_costs.rs`, which
  compares the solver with a search through every order of the abilities.

- Sideboard cards that an effect let a player play from outside the game counted
  as cards already in the game, so a search that dealt the hidden cards again
  would have failed on them and a restarted game would have shuffled them into a
  library. `is_pool_card` in `engine/crates/vellum_kernel/src/sideboard.rs` now
  leaves them out until one is played, and every player knows them. Guard:
  `check_objects` and `check_sideboard` in the kernel's invariants, which every
  scenario of Wish runs under.

- Casting the top card of an opponent's library used up the player's own "once
  each turn" permission to cast from the top of their library, and in the
  shared-deck format only lands could be played from there. The permission for
  an opponent's library is now read first (`their_library::permission` in
  `engine/crates/vellum_rules/src/casting/legal/library_top.rs`). Guard: two
  scenarios of Xanathar, Guild Kingpin, one beside Assemble the Players and one
  with a shared library.

- Corpse Cobble made a 0/0 Zombie however many creatures were sacrificed to cast
  it. The size of an X/X token is a second amount of its instruction
  (`Operands::size`), and `Operands::names_paid` did not ask it whether it reads
  what a cost took. The spell therefore kept nothing, and the card table
  accepted the definition instead of refusing it. Guard:
  `a_token_sized_by_what_a_cost_took_needs_a_cost_that_keeps_it` in
  `engine/crates/vellum_kernel/src/payable/paid_power.rs`.
  `engine/crates/vellum_kernel/src/payable/paid_power.rs`, and `names_paid`
  names every field of `Operands`, so a new field that it doesn't read stops the
  build.

- A creature that "gets +1/+0 for each time it has attacked this turn" kept its
  old power as it attacked for the first time, and kept the bonus into the next
  turn. The memo of its attacks was not listed as something the layers read
  (`Memo::layer_input` in `engine/crates/vellum_kernel/src/memos/memo.rs`), so
  neither writing it nor ending it made the layer results stale. It now is. No
  type links an amount the layers read to the memo behind it. Guard: the
  scenario "the first attack counts at once, and the next turn begins with none"
  in `engine/crates/vellum_cards/src/library/attack_history.rs`.

- "Whenever an Aura you control enters, if you cast it" did nothing when the
  Aura had left the battlefield before the trigger resolved, and The Sibsig
  Ceremony's "if you cast it" made no token for a creature that had left. The
  condition asked the object the ability triggered on, which was gone. It now
  reads that object's last known information, and the game keeps it
  (`Condition::Cast(Objects::TriggeredOn)` in `conditions.rs`, `kept.rs` and the
  capability facts). Guard: the scenario "Light-Paws still searches when the
  Aura that triggered it has been destroyed".

- A look that takes cards up to a total mana value left a picked Aura with
  nothing to enchant on top of the library, apart from "the rest" that went to
  the bottom. The pick counted it as taken although it never moved. The pick now
  returns only the cards that left the library. Guard: the scenario "An Aura Ao
  picks with nothing to enchant goes to the bottom with the rest".

- "Ability from an enchantment source" could read the wrong card types for a
  source that had left: a creature destroyed with an ability an Aura gave it
  passed as an enchantment, because nothing kept its last known information and
  the fallback read the Aura's card. A game with such a target now keeps the row
  of every ability source that leaves. Guard: the scenario "Weaver of Harmony
  can't copy a granted ability of a creature that has left".

- A permanent that tried to destroy itself and survived (Nevinyrral's Disk under
  Darksteel Forge) kept the last-known information saved before the attempt. A
  later instruction could read stale power from it, and a debug check failed. An
  instruction now drops the row of a source that stayed. Guard:
  `a_disk_that_survives_itself_keeps_no_last_known_information` in
  `engine/crates/vellum_cards/tests/source_that_stays.rs`.

- With a card in the game that asks what mana was spent on a spell (Inga and
  Esika), offering a creature spell crashed while a permanent with "Whenever you
  cast a spell that targets this creature" was in play (Akroan Crusader). Every
  "whenever you cast" filter was tested against a card not yet on the stack,
  which has no targets. Only abilities that ask about the mana are tested now.
  Guard: `a_spell_is_offered_beside_a_trigger_that_filters_by_targets` in
  `engine/crates/vellum_cards/tests/restricted_mana.rs`.

- Redealing hidden information while a player chose a pile of Sauron's Ransom
  crashed. `Effect::hidden_pick` listed only two of the four kinds of Dig that
  separate cards into piles with hidden picks. Guard:
  `a_face_down_pile_separated_by_an_opponent_can_be_redealt` in
  `engine/crates/vellum_search/tests/all/hidden_picks.rs`.

- Activating Valiant Veteran's graveyard ability with Gwenna's creature-only
  mana crashed. The ability was offered, exiled its card as a cost, and then
  found no creature source for the restriction. In a game with restricted mana,
  an ability now pays its mana before it exiles, discards or returns its source.
  Guard: `creature_mana_pays_for_an_ability_that_exiles_its_own_card` in
  `engine/crates/vellum_cards/tests/restricted_mana.rs`.

- Sacrificing a creature to Ashnod's Altar, in a game with a card that asks what
  made mana, kept last-known information of the Altar, which stayed on the
  battlefield. A debug check failed. Guard:
  `an_outlet_that_stays_keeps_no_last_known_information` in
  `engine/crates/vellum_cards/tests/restricted_mana.rs`.

- The card check of Evermind reported that no scenario exercised "Draw a card",
  although its splice scenario drew that card. Splicing a card marked only its
  splice ability as exercised, not the spell ability whose text the spell gains.
  Both are now marked. Guard: Evermind's own card check, since a card with no
  mana cost can only be exercised by splicing it.

- A stack of tokens with two party types counted as one creature in its
  controller's party, so two Cleric Wizard tokens gave a party of one instead of
  two. The count looked at each permanent once and ignored how many tokens it
  stands for in a `Large` game. `party_among` in
  `engine/crates/vellum_kernel/src/query/party.rs` now takes that number with
  each creature's types, so no caller can leave it out. Guard:
  `a_stack_of_two_type_tokens_fills_two_places` in
  `engine/crates/vellum_rules_tests/tests/all/party.rs`.

- While a cost for each target was being added, a target-count prompt could
  offer a number whose total cost could not be paid: under "Spells your
  opponents cast cost {1} more to cast for each target.", six mana offered three
  targets for a spell that then cost seven, and no target could be picked. The
  search for a payable choice tried at most two targets of those that cost
  alike, which was enough while no price depended on how many there were.
  `Completions::choose` in
  `engine/crates/vellum_rules/src/casting/targets/completion.rs` now tries each
  number where a price counts targets. Guard:
  `a_tax_for_each_target_limits_the_targets_offered` in
  `engine/crates/vellum_rules_tests/tests/all/target_costs.rs`.

- A copy of a triggered ability with a target "that player controls" offered no
  new targets, for example when Strionic Resonator copied it, because the copy
  was asked for its targets without the player that the ability carries. The
  choice now reads that player from the ability being copied
  (`Itself::naming_triggered_on` in
  `engine/crates/vellum_rules/src/casting/targets.rs`), as it already read the
  object the ability triggered on. Guard: the scenario "a copy of Curse of
  Surveillance's ability can't target the enchanted player" in
  `engine/crates/vellum_cards/src/library/enchanted_players_and_origins.rs`,
  whose copy must be offered another player.

- A Signet that makes {R}{G}, a snow land and an Island did not pay {1}{S},
  though the Signet's mana pays {1} and the snow land {S}. A payment that
  activates mana abilities in sequence chose which mana to spend by color alone,
  spent the Signet's two mana, and refused the plan because neither was snow
  mana. It now tries each way to spend the mana of a cost that asks what made it
  (`rich::plans::by_source`). Guard: `a_priced_source_pays_beside_snow_mana` in
  `engine/crates/vellum_rules_tests/tests/all/mana_snow_spells.rs`. The
  reference that counts snow mana does not cover games with priced mana
  abilities, so no random game looks for this class.

- **Losing or gaining life after drawing a card in the same resolution could
  panic with `rules read while dirty`.** Drawing a card dirties continuous
  effects when a permanent depends on hand size, and a following life-loss,
  life-gain, life-payment, or player-damage step in the same resolution (such as
  Audacious Thief's attack trigger) read player rules before recomputing layers.
  `deal_alternately` in shared-deck draw-count rewrites had the same gap. Those
  paths now refresh layers when player rules (or life-payment rules) are in the
  game, at zero cost when none are. Guard:
  `draw_then_lose_life_refreshes_dirty_layers` in
  `engine/crates/vellum_rules_tests/tests/all/revealed_top.rs`, backed by the
  debug assertion in `State::rules_for`.

- With mana floating that can't pay generic mana costs (Jegantha, the
  Wellspring's), a convoke spell for {5} was offered and could not be paid for.
  The check of convoke payments counted every floating mana that the payment
  accepts as one that pays for anything. It now asks the planner that knows
  which mana pays only colored symbols. Guard:
  `convoke_pays_the_generic_mana_that_floating_mana_cannot` in
  `engine/crates/vellum_rules_tests/tests/all/colored_mana.rs`, whose other
  tests compare every payment check with a small matcher.

- When a creature died beside a stack of identical tokens whose trigger does two
  things to its own token, such as "put a +1/+1 counter on this creature. It
  gains haste until end of turn if it exploited that creature", every trigger
  acted on all the tokens. `mutates_self` in
  `engine/crates/vellum_rules/src/stack/batch/sequence.rs` splits off the token
  that a trigger belongs to, but it recognized a single instruction and not a
  sequence of them. It now accepts a sequence whose every step acts on the
  token. Guard: `one_token_of_a_stack_that_exploits_gains_haste_alone` in
  `engine/crates/vellum_rules_tests/tests/all/stacks.rs`. No type says which
  effects act on their source alone, so none stops the class.

- Hit the Mother Lode made no Treasures when the library held only lands.
  `discover` in `engine/crates/vellum_rules/src/actions/discover.rs` called a
  card discovered only where the process stopped at a nonland card, but CR
  701.57c gives that name to the final card exiled if its mana value is N or
  less, and a land's is 0. XMage makes the ten Treasures, and was listed as
  wrong because Forge has the same bug. Guard: the scenario "Hit the Mother Lode
  makes ten Treasures when the library holds only lands", which XMage plays, and
  `just card diverge`, which now refuses to call a disagreement an oracle's
  rules bug unless the entry names the oracle's code at fault.

- When a player took control of The True Scriptures, chapter III returned
  Sheoldred under the card owner's control. The definition left the controller
  implicit, which Vellum's battlefield instruction reads as the owner. Chapter
  III now puts Sheoldred under the control of the player resolving the ability,
  as CR 110.2a requires. The scenario "The True Scriptures returns Sheoldred to
  the player who controlled chapter III" checks the result after Steal
  Enchantment changes who controls the Saga.

- **An Aura's "when enchanted creature dies, return that card" returned
  nothing.** Demonic Vigor's trigger resolved and left the creature card in the
  graveyard, which XMage and Forge both moved. "That card" named only the
  permanent the ability triggered on, which was gone. It now also finds the card
  that permanent became in the graveyard (see CR 400.7e). Guard: the scenario
  "Demonic Vigor returns the card its dead creature became" in
  `engine/cards/cards_2018/dom/demonic_vigor.rs`, which XMage and Forge play.

- Demonic Torment, Muzzle, Temporal Isolation, Defang and Candletrap prevented
  none of the damage that the enchanted creature dealt. Their source is
  `Filter::OneOf(&Objects::AttachedTo)`, and a filter read without a resolution
  accepts no object for `OneOf`. The rules read only "this creature" apart from
  the filter. `accepts` in
  `engine/crates/vellum_rules/src/replacement/damage/modifiers.rs` now also
  reads the permanent the ability's own is attached to. Guard: `damage_match` in
  `engine/crates/vellum_kernel/src/replacement.rs` refuses a card whose damage
  replacement names any other single object as its source, and the Sandskin
  scenarios in `engine/crates/vellum_cards/src/tests/playable_forms.rs`.

- Activating Aryel, Knight of Windgrace's "{B}, {T}, Tap X untapped Knights you
  control: Destroy target creature with power X or less" stopped the game with
  "a decision with no candidates". The player was offered X = 0 where no
  creature had power 0, and then had no target to choose. The values of X for a
  cost paid with X objects were limited by the objects alone, and the check that
  some X has a target did not count the objects. `exactly_x_options` in
  `engine/crates/vellum_rules/src/casting/x_options.rs` now leaves out an X with
  no legal target, and `some_x_has_targets` in
  `engine/crates/vellum_rules/src/casting/legal/activation/some_x.rs` leaves out
  an X above the number of objects. Guard: the Aryel scenarios in
  `engine/crates/vellum_cards/src/tests/playable_forms.rs`, and the assertion in
  `vellum_rules`' `engine.rs` that every decision has a candidate, which each
  generated scenario of a card with such a cost runs under.

- In a game that keeps identical tokens as one stack (the `Large` layout), a
  stack of tokens with toxic that hit a player gave the poison counters of one
  token. The damage was multiplied by the size of the stack and the toxic value
  was not. Now `toxic_total` in
  `engine/crates/vellum_rules/src/combat/damage.rs` multiplies it. Guard:
  `each_token_of_a_stack_with_toxic_gives_poison_counters` in
  `engine/crates/vellum_rules_tests/tests/all/combat/stacks/sources.rs`. No type
  says which results of damage are for each token.

- In a game of three or more, a player who left the game with no permanent on
  the battlefield went on counting as an opponent for static abilities that ask
  about "an opponent", such as "as long as an opponent has 10 or less life",
  until something else applied the continuous effects again. Leaving the game
  marked the layer results stale only through the permanents that left. Now
  `State::end_effects_of_departed` always marks them. Guard: the scenario
  "Apostle of Invasion loses double strike as the only corrupted opponent
  leaves" in `engine/crates/vellum_cards/src/library/toxic.rs`, and the check
  that every scenario makes of the layer results against a fresh recompute.

- With Sorcerer Class at level 3, casting Shock dealt no extra damage. "That
  spell deals damage to each opponent" found nothing to deal it while the spell
  was still on the stack, though it did once the spell had been countered.
  `deal_from_to_any` in `engine/crates/vellum_rules/src/interpret/fight.rs`
  looked only for permanents and for objects that had left. It now also takes
  the spell that the ability triggered on. Guard: the scenarios of
  `engine/cards/cards_2021_h2/afr/sorcerer_class.rs`, which show the damage with
  the spell on the stack and with it countered.

- While Cemetery Illuminator's permission was being written, a spell cast from
  the top of a library under The Belligerent's effect used up Assemble the
  Players' permission for that turn. The code that picks which permission a cast
  uses had begun to ask each permanent that makes one, and an effect's
  permission is made by no permanent, so it was passed over.
  `use_library_permission` in
  `engine/crates/vellum_rules/src/casting/legal/library_top.rs` now asks the
  permanents only where the filter reads the cards exiled with them. Guard:
  `an_effects_permission_is_used_before_one_for_each_turn` in
  `engine/crates/vellum_rules_tests/tests/all/shared_card_types.rs`. No type can
  say it, because an effect and a static ability start the same `RuleChange`.

- With Agatha's Soul Cauldron in the game, discarding the last card in hand for
  Yawgmoth, Thran Physician's "{B}{B}, Discard a card: Proliferate" stopped the
  game with "a spell offered is payable". Where a rule lets mana be spent as
  though it were mana of any color, each plan for an ability's mana was checked
  against the rest of its cost. That check asked for a card to discard even
  where the discard had been paid before the mana. A cost that exiles a card
  from a graveyard failed the same way. `ActivationPayment` in
  `engine/crates/vellum_rules/src/casting/activation_payment.rs` now asks for
  those cards only where the mana is paid first. Guard:
  `any_color_activation_pays_after_its_cost_takes_the_last_card` in
  `engine/crates/vellum_rules_tests/tests/all/payment/any_color.rs`. No type
  says which parts of a cost are paid already, but the random games that shrink
  found this and still look for its class.

- Fuzzed games with Fountain of Cho and Damping Sphere stopped with "the
  payability prefilter disagrees with the sequence reference". The engine was
  right. The reference removed every storage counter, since more mana is
  otherwise never worse, but the Sphere turns two or more mana from a land into
  one {C}, so {W} is paid only by removing one counter. `activation_on` in
  `engine/crates/vellum_rules/src/reference/sequences/changes.rs` now tries
  every number of counters where an effect replaces the mana. Guard:
  `one_storage_counter_pays_under_a_damping_sphere` in
  `engine/crates/vellum_search/tests/all/payment_references.rs`.

- A player whose only mana was a tapped or newly arrived Morgue Toad ("Sacrifice
  this creature: Add {U}{R}.") was not offered a spell that costs {2}.
  `Funds::gather` in `engine/crates/vellum_rules/src/mana/pool.rs` looked for
  mana abilities that make several kinds of mana only on permanents that can
  tap, though this one has no {T}. It now looks at every permanent in a game
  where a card has a mana ability that sacrifices its source without tapping it.
  Guard: `a_tapped_toad_is_sacrificed_for_two_kinds_of_mana` in
  `engine/crates/vellum_search/tests/all/payment_references.rs`, and the check
  of the cached funds against the reference that every fuzzed game makes.

- When two creatures fought and an ability of the second prevented the damage to
  it and changed its counters, the counters changed before the second creature
  dealt its own damage, so it could lose or gain a keyword too early. The fight
  finished the prevention effects of each half on its own. It now keeps them for
  both halves, as every other damage dealt at once does. Guard: the scenario
  "Magma Pummeler loses its counters after both halves of a fight"; no type says
  which damage is dealt at the same time.

- An effect that phased permanents out and then read the battlefield, as
  Temporal Firestorm's 5 damage does, read characteristics that were stale: the
  layers were refreshed after phasing only in a game with Ascend. A debug build
  panicked with "derived read while dirty". Guard: the kicked scenario in
  `engine/cards/cards_2022_h2/dmu/temporal_firestorm.rs`; no type says which
  mutators leave the layers stale.

- "The exiled cards" left out a card that a search had exiled earlier in the
  same effect, so an instruction about them, such as Kotose, the Silent Spider's
  permission to play one, would have missed it. Only the exile instructions
  noted what they exiled for `Objects::ExiledThisWay`. Both kinds of search now
  note it too. Guard: `a_card_that_a_search_exiled_may_be_played` in
  `vellum_rules_tests/tests/all/play_limits.rs`.

- With one Island, a 3-power creature and Killian, Ink Duelist ("Spells you cast
  that target a creature cost {2} less to cast"), Ureni's Rebuff could not be
  cast from the graveyard for its harmonize cost of {5}{U}, although {U} pays
  for it. A spell cast for emerge or harmonize was offered only if its cost
  could be paid before any target lowered it. `reduced_cost::refused` now leaves
  that to the check of its targets, as the check of other spells already did.
  Guard: the scenario "A target that lowers the cost is offered beside the
  creature that pays" in `engine/cards/cards_2025_h1/tdm/urenis_rebuff.rs`. No
  type says that two checks of a cost read the same reductions.

- A fuzzed game stopped with "a decision with no candidates" when Ureni's Rebuff
  was cast for its harmonize cost. A card in the game priced spells by what they
  target, so each target was checked against what the caster could pay. That
  check read the full {5}{U}, because the creature that reduces the cost is
  chosen after the targets, and so it refused every target. Fixed in e6832a4cd1:
  `RaiseCheck::covers` also asks `reduced::pays`. Guard: the scenario "A target
  is offered before the creature that pays for it is chosen" in the same file,
  and the engine's assertion that no decision is empty. No type can say that a
  later question will have an answer.

- A permanent that chooses something as it enters was not asked when it returned
  from an exile that lasted until another permanent left the battlefield: a
  Siege got its first anchor word and a Saga with read ahead started on chapter
  I. The return happens in the same run of the engine as the leaving, and when a
  spell destroys the exiler, a state-based action kills it or a cost sacrifices
  it, that run could not stop for a question. A resolution now runs where it can
  stop while such a card is exiled, and in any other run the card waits
  (`ObjectMarks::RETURNING`) for the engine's loop to return it
  (`Pending::Returning`). A played land given read ahead was not asked for its
  chapter either, and now is before it moves. Guard: `returning_choices.rs`,
  `multiplayer/leave_questions/returning.rs` and the land tests in
  `read_ahead.rs`, all in `vellum_rules_tests/tests/all/`. No type says which
  runs can stop, because `replacement::answer` takes the first option where the
  run can't.

- Vesuvan Duplimancy made no token when the targeted creature died before its
  trigger resolved. Which last-known information the game keeps is decided by a
  scan of the card definitions in `vellum_kernel`'s capability tables, and that
  scan named `Objects::TriggeredOn` alone, not the new
  `Objects::TriggeringSpellTarget`. It now names both. Guard: the scenario
  "Vesuvan Duplimancy copies a target that has left as it last existed"; no type
  ties a new `Objects` variant to the information it needs kept, because the
  scan matches the variants it cares about.

- An ability that costs {1}{S} could not be activated with Sol Ring and one
  Snow-Covered Island. Sol Ring alone makes two mana, so the payment search left
  out every plan that also tapped the Island, as one that taps a source in vain.
  It now asks whether enough snow mana is left without the source. Guards:
  `a_source_of_two_mana_pays_beside_a_snow_land`, and the check of every {S}
  ability's payment against a count of the mana in `vellum_rules`'
  `reference::snow`; no type says which plans a search may leave out.

- An ability that costs {1}{S}, paid with floating mana, spent two snow mana
  where one and another mana of the same color would do, which left none for the
  next {S}. A payment spent all the snow mana of a color first. It now does so
  only for as many {S} symbols as are still unpaid. Guard:
  `floating_snow_mana_is_kept_for_the_next_snow_symbol`.

- A player with two Islands and three Volshe Tideturners ("Spend this mana only
  to cast an instant or sorcery spell or a kicked spell") was not offered
  Enclave Elite, a creature with multikicker, even where kicking it made the
  whole cost payable. The offer checked the cost with no kick, and the number of
  kicks is asked only as the spell is cast. `legal/kicked.rs` in
  `vellum_rules/src/casting/` now checks a refused cast again with one kick, and
  `replicate::decision` offers 0 kicks only where that can be paid. Guard:
  `vellum_rules_tests/tests/all/kicked_mana.rs`, which compares the offer and
  the numbers of kicks with the mana of several boards.

- Fortified Beachhead asked its controller to reveal a Soldier card in hand but
  identified the entering land as the object of that choice. The offered cards
  now identify the hand. The scenario check
  `every_decision_says_a_prompt_its_shape_and_part_allow` rejects a pick whose
  object set excludes its candidates.
  [Fix](https://github.com/thurn/vellum/commit/908fcaae4cda09aa65cce14f77a1e2deb0c1877d).

- In a game with multiple opponents, an encore copy could attack an opponent
  other than the one it was created for. Its attack requirement named every
  opponent. The effect now records the opponent for each copy as it is made.
  Guard: the scenario "Each encore copy attacks the opponent it was made for".

- A Commander game could panic when a defender conceded while choosing what a
  stolen creature would block. The open choice followed the creature back to a
  defender whose declaration had already ended. The engine remembers who chose
  the blocker and removes it from combat if its controller changes. The Control
  Magic scenario in the multiplayer rules library checks that the creature
  returns and the unblocked attacker deals combat damage.

- A finished dungeon left the game before the other state-based actions of the
  same check, so "whenever you complete a dungeon" would trigger for a permanent
  that died in that check, and not for a card that the check put into the
  graveyard. State-based actions are performed at once, and abilities look at
  the game after all of them. `sba::check` now completes a dungeon only in a
  check that moves nothing. Guard:
  `a_completion_is_heard_from_where_cards_are_after_the_same_state_based_actions`
  in `engine/crates/vellum_rules_tests/tests/all/dungeon_completion.rs`.

- Two unblocked attackers could deal lethal damage together and leave the
  defending player below 3 life after a replacement set their life to 3. Each
  source applied the replacement separately. The damage step now combines the
  life loss before applying it. The two-attacker scenario in `enduring_angel.rs`
  guards this case.

- A double-faced permanent that transformed while copying another card showed
  the back of the copied card and lost the ability that made it transform. A
  copy effect now keeps the physical face separately from the copied values. The
  test `a_double_faced_copy_turns_over_but_keeps_the_replacement` checks that
  the ability works a second time.

- When a cost with Phyrexian symbols gained a symbol of another color, such as a
  {W} additional cost beside {B/P}, 2 life could pay for the wrong symbol. A
  cost kept only how many of its symbols were Phyrexian, and took the first
  color it had as theirs. It now keeps their color where it has another color
  too. Guard: `adding_symbols_of_another_color_keeps_the_color` in
  `vellum_card/src/mana/phyrexian.rs`, and both ways to add two costs take their
  hybrid symbols from `ManaCost::hybrid_plus`.

- A two-player Doomsday game allocated on the heap once, where the search's
  games must allocate nothing. A batch of more than 20 cards is put in order
  with the rules crates' shared sort, `vellum_kernel::sorting`, which built a
  `Vec` for any list that long; the standard sort it replaced used the stack. It
  now keeps up to 128 places on the stack, the room a move batch has. Guard: the
  `allocations:vellum_search` check; no type says which code is on the hot path.
  Introduced by 4ad2ea7b04.

- The token that Kinzu of the Bleak Coven makes, "except it's 1/1 and has toxic
  1", gave no poison counters. `State::copy_grants` listed only the activated
  abilities that a copy exception gives, so readers of a permanent's abilities
  never saw a static one. It now lists toxic and the abilities whose continuous
  effects the layers apply. Guard: a game table refuses a card whose copy
  exception gives an ability that is neither triggered nor kept by
  `listener::kept_with_grants`, and
  `every_ability_a_copy_exception_gives_is_read_on_the_copy` in
  `engine/crates/vellum_cards/src/tests/copies.rs` asks the same of every card.

- A state trigger, such as Dandân's "When you control no Islands, sacrifice this
  creature", triggered a second time while the first was still on the stack if
  another player gained control of the creature in response. The check for an
  ability that is already waiting compared its controller too, which only a card
  in a zone the players share needs. It now ignores the controller of a
  permanent's ability. Guard: the scenario "Olivia, Crimson Bride's exile
  triggers once though the creature changes control"; no type separates whose
  instance of an ability it is from who controls it.

- After a player was told they may activate Kaito, Dancing Shadow's loyalty
  abilities twice this turn, an opponent who gained control of Kaito and could
  activate at instant speed was offered the second activation. The effect was
  kept on the permanent alone. It now keeps the player it was started for.
  Guard: `only_the_player_told_so_may_activate_a_second_loyalty_ability`; no
  type says which permissions on a permanent belong to one player.

- Avatar's Wrath did not stop an opponent from casting the copy that Garth
  One-Eye makes, and Mm'menon's mana for spells cast "from anywhere other than
  your hand" could not pay for it. The copy is cast from outside the game (CR
  707.13), which is no zone, so no `ZoneSet` holds it. Both now ask
  `ZoneSet::takes_cast_from`, which reads a set of every zone but a hand as
  "anywhere else". Guard: the scenarios "Avatar's Wrath stops an opponent's
  Garth from casting the copy" and "mana for spells cast from anywhere but a
  hand pays for the copy"; no type separates the zones an ability works in from
  those a spell is cast from.

- A melded planeswalker entered with no loyalty counters and was put into the
  graveyard at once, and Containment Priest would have exiled it as a creature.
  The meld instruction keeps the combined back face aside until the permanent
  arrives, and neither the step that finds how it enters nor the replacements
  that may send it elsewhere read it: both read the front card. Both now read
  the combined face. Guards: the scenarios "Urza activates two loyalty abilities
  each turn and no third" and "Urza melds past Containment Priest"; no type
  separates a moving card's face from the face it enters with.

- Firebender Ascension's "causes a triggered ability of that creature to
  trigger" kept the stack place of that ability. When the ability was removed at
  once because it had no legal target, the next ability put on the stack took
  its place, and Firebender Ascension then copied that one. `remove_unannounced`
  now makes every trigger that named the removed ability name nothing. Guard:
  the scenario "An ability removed for want of a target leaves the next one
  taxed once"; a place on the stack is a number, so no type tells an old one
  from a new one.

- A game stopped with "a spell offered is payable" when an ability that targets
  "any target" cost less only for some creature, and its controller could not
  pay the full cost: the players were still offered as targets. Only the
  permanents offered were tested for payability (`affordable_activation`).
  Guard: the scenario "Bladegraft Aspirant makes an Equipment ability that
  targets it cheaper", whose moments the interface plays; no type separates the
  targets a reduction reads from the others.

- Nahiri's Sacrifice, before it landed, could offer no permanent to sacrifice
  when a sacrifice outlet could also take the only creature, and offered an
  escape that could not pay its other cards. The chosen permanent was withheld
  from every mana ability, not only from those that move it, and the early test
  for its cost skipped the parts an escape adds. Guard: the scenarios "The
  creature sacrificed for Nahiri's Sacrifice may make its mana first" and
  "Nahiri's Sacrifice can't escape without three other cards to exile".

- A land with an added basic land type tapped for that type's mana at its normal
  cost, though a static ability made the land's mana abilities cost more. Found
  while adding Thran Portal, whose mana takes 1 life: a player with 1 life and
  two of them could have been offered a spell that needs both. The reader of
  mana sources takes a shortcut for such lands (`with_added_land_mana`) that
  never asked about added costs, and an effect such as "Activated abilities of
  sources with the chosen name cost {2} more to activate" went unread there too.
  In a game with such a card the shortcut now gives way to the full reader.
  Guard: the scenario "a player with 1 life can't pay for two Thran Portals'
  mana", and the shortcut's debug assertion that the full reader agrees with it.

- Joyful Stormsculptor's "whenever you cast a spell that has convoke" did not
  trigger on a spell that another card gave convoke, such as an artifact cast
  with Chief Engineer on the battlefield. A cast trigger's filter read the
  keywords of the spell's own face, and only cost payment read the keywords that
  rule changes give. Cast triggers now read both. Guard: the scenario "a spell
  another card gives convoke deals damage"; no type separates a spell's printed
  keywords from all the keywords it has.

- A reflexive ability whose target is compared with a number it carries compared
  it with 0. Halo Forager with 3 paid for X found only a card with mana value 0,
  and Teferi Akosa of Zhalfir's -3 found only tokens and other permanents with
  mana value 0. The choice of targets reads that number as the X of the ability
  on the stack (`Amount::Carried` in `casting/targets/amounts.rs`), but
  `carried_x` in `stack/trigger/mod.rs` gave an X only to triggers that print
  one. It now also gives one to an ability with such a target. Guard: a scenario
  on each of the two cards. No type holds this, since the X is a plain number.

- With Falco Spara, Pactweaver and Glarb, Calamity's Augur in play, a spell with
  {X} on top of the library could be cast for Falco Spara's counter only with
  the X that Glarb's permission asks for ("mana value 4 or greater"). The least
  X of a cast from the library was read from every permission in force, not from
  the one the cast uses. A cast that pays an added cost (`Castings::added_way`)
  now asks for no X, and the kernel refuses such a permission whose filter reads
  the mana value (`paid_beside`). Guard: the scenario "Falco Spara asks no more
  of X than the spell does beside another permission".

- Knight-Errant of Eos found creature cards of too low a mana value when a
  creature that convoked it had left the battlefield, for example when an
  opponent returned that creature to its owner's hand in response to the spell.
  The engine kept only a memo on each tapped creature, which ends as the
  creature leaves, and counted those memos. The spell now keeps the number
  itself, and so does the permanent it becomes (`Memo::ConvokedBy`). Guard: the
  scenarios `COUNTED` in
  `engine/crates/vellum_cards/src/library/costs/convoke.rs`. No type separates a
  count of past events from a count of objects that are still there.

- A land that says "you may reveal a Soldier card from your hand" would have
  entered tapped without asking when played from a hand. A land being played is
  asked its entering questions before it moves, and the new replacement was on
  neither that path nor `Rewrite::asks_as_enters`, which is a `matches!` that no
  new variant fails to compile. It asks where a land asks what it copies. Guard:
  the Fortified Beachhead scenarios, which answer the question; nothing makes a
  new `Rewrite` declare whether it asks.

- A permanent that entered as a copy of one counting the mana of a color spent
  to cast it ("for each {U}{U}") would have counted none, because the colors
  were recorded only for a spell whose own face read them. In a game with such a
  card every spell now records and carries them, as it does the total mana
  spent. Guard: none; the reader is found by the face being cast at two sites,
  and no type ties them to a reader that arrives by copying.

- A game with Eater of Virtue would have crashed as soon as any effect removed
  abilities, such as Humility's. "The same is true for ... protection" is read
  of the exiled cards as its layer applies, by a function of its own
  (`borrowed::protect`), but the test of whether two effects of one layer depend
  on each other settles each effect's change first, and settling met an
  `unreachable!` for this one. `settle` now leaves it as it is, as it does an
  amount read of each permanent. A review found it before the card landed.
  Guard: `an_effect_that_removes_abilities_applies_in_timestamp_order` in
  `engine/crates/vellum_rules_tests/tests/all/borrowed_protection.rs`; no type
  says which changes `settle` must finish.

- A trigger that melds a permanent attacking would have panicked in a debug
  build when its controller had two things to attack: `Effect::asks` said the
  instruction never asks a question. It now says it does. Guard: the
  planeswalker scenario of Mishra, Claimed by Gix, and the `debug_assert!` on
  `asks` that any scenario reaching the question trips.

- A token copy of Urza's Sylex would not have triggered when exiled: the card's
  trigger counted only cards put into exile. It uses the event that counts
  permanents too. No guard stops the next card from choosing the cards-only
  event, since both are correct for some Oracle text.

- A game crashed with "derived characteristics of a permanent" when a player
  activated an ability of a card in a hand, such as a discard ability on a land
  that also had a conditional mana ability, in a game whose cards could
  sacrifice a source for mana. `is_standalone_activate` asked what the card
  makes as a permanent, which a card off the battlefield is not. It now asks the
  sacrifice questions only of a permanent. Guard:
  `a_hand_activates_beside_a_sacrificed_mana_source`; no type separates a
  permanent's slot from any other object's on this path.

- A new instruction that searched, shuffled and cast a spell would have recorded
  everything it did as one simultaneous event, so a "one or more" ability could
  trigger once where it should trigger twice. `Effect::Bring` holds several
  instructions, and `at_once` listed the variant as a whole. It now names only
  the one that creates tokens. Guard: none yet, since `at_once` is a `matches!`
  list that a new instruction can join too broadly. A review found it before it
  landed.

- Ingesting Quantum Entanglement crashed the renderer with a stack overflow,
  which left every card of the run without a result. "Whenever this enchantment
  enters and at the beginning of your end step" becomes two triggers that share
  one effect, and the `reflexive(..)` in that effect still named the second
  trigger, not the "when you do" ability, so rendering it wrote itself without
  end. A draft is rendered before the definition check reads it. Guards: the
  renderer stops at effects nested 32 deep (`DEEPEST`), so such a card is
  rejected by itself, and the drafter refuses a `reflexive(..)` of an ability
  that is not reflexive.

- **Alabaster Dragon's and Lembas's owner did not shuffle once the card had left
  the graveyard.** Exiled in response to its dies trigger, or a token copy that
  had ceased to exist, it left "its owner" naming nobody, though the library is
  shuffled anyway (see CR 701.24c). The fallback to the card's lasting owner
  covered what an ability triggered on but not that card "in your graveyard",
  and a token's owner was lost with its slot. The last-known row now keeps a
  token's owner. Guard: the scenarios `SHUFFLES_A_DEPARTED_CARD` and
  `SHUFFLES_A_DEPARTED_ARTIFACT` in
  `engine/crates/vellum_cards/src/library/departed_values.rs`, where Cosi's
  Trickster watches for the shuffle.

- **Casting a spell that divides a counted number of counters stopped the
  game.** "Distribute X +1/+1 counters among any number of target creatures you
  control, where X is the number of creature cards in your graveyard" (Undercity
  Upheaval) panicked as its targets were counted. `total_of` in
  `engine/crates/vellum_rules/src/casting/divide.rs` read the amount for
  `StackEntry::source`, which is an ability's source and never a spell's card.
  It now reads `StackEntry::object`, which is either. Guard:
  `a_spell_divides_an_amount_counted_as_it_is_cast` in
  `engine/crates/vellum_rules_tests/tests/all/divide.rs`.

- What Must Be Done returned Grist, the Hunger Tide with two +1/+1 counters, and
  also a God whose controller's devotion was too low for it to be a creature.
  "It enters with two additional +1/+1 counters on it if it's a creature" asks
  about the permanent as it enters (see CR 614.12), but the definition asked
  whether the card in the graveyard was a creature card. `PutOnto::counters_if`
  now says what the permanent must be, and the rules read it from the permanent
  as it would exist on the battlefield. Guard: the scenarios `IF_A_CREATURE` in
  `engine/crates/vellum_cards/src/library/returned_as_creatures.rs`. XMage and
  Forge both give Grist the counters too, against that rule, so only Vellum
  guards that one.

- **A Cavern of Souls that chose no creature type paid for a changeling.** A
  land that becomes a copy of Cavern of Souls chooses nothing, yet its colored
  mana could be spent on Shapesharer. "No type chosen" shared its number with
  "another creature type", which a changeling is. `NONE_CHOSEN` in
  `engine/crates/vellum_kernel/src/chosen.rs` is now its own number, from which
  no creature type is read. Guard:
  `a_cavern_that_chose_no_type_pays_for_no_creature_spell` in
  `engine/crates/vellum_cards/tests/land_types.rs`. No type yet separates an
  unmade choice from a made one in the byte that remembered mana stores.

- **One instruction that put two kinds of counters triggered "one or more
  counters" twice.** "Put a +1/+1 counter and a trample counter on target
  creature", aimed at Aragorn, Company Leader, triggered Aragorn once for each
  kind, and the two triggers could choose different creatures. The cards wrote
  the clause as one instruction for each kind. It is now one instruction that
  names every kind (`Effect::AddCounterKinds`), used by every such card. No
  check can stop a new card from splitting the clause again: the two forms
  render the same Oracle text, so the card text check passes both. The scenario
  "Aragorn triggers once for the kinds of counters one instruction puts" in
  `engine/crates/vellum_cards/src/library/ring_triggers.rs` guards the engine
  path, and `add_counter_kinds`'s documentation says when to use it.

- **A mode that changed damage or moves for a while stopped the game.** Rankle
  and Torbran's third mode, "if a source would deal damage to a player or battle
  this turn, it deals that much damage plus 2 instead", panicked as it resolved.
  A lasting change is stored by its place among the instructions of its ability,
  and only the ability's own effect was searched, never its modes.
  `Ability::damage_change_part` and `Ability::lasting_replacement_part` in
  `engine/crates/vellum_card/src/effect/changes.rs` now search the modes too,
  and the `Effect` methods that did not are gone. Guard: the scenarios in
  `engine/cards/cards_2023_h1/mom/rankle_and_torbran.rs`.

- **Tribute to Hunger gained the toughness of the card in the graveyard.** An
  opponent who sacrificed a 2/2 that Giant Growth had made a 5/5 gave its caster
  2 life, not 5. The definition read `Amount::Toughness(those())`, and `those()`
  is by then a card in a graveyard, with its printed toughness and no counters.
  The definition check's message even recommended `Objects::Those` for a number
  of something sacrificed. The card now reads `Objects::Sacrificed`, which keeps
  the numbers from before the sacrifice (see CR 608.2h) and now keeps the
  counters too. Guard: the definition check refuses the power, toughness and
  counters of `Objects::Those` right after a sacrifice
  (`Malformed::ReadsSacrificed`), so such a card does not compile.

- **A Treasure with a second, conditional mana ability could not be sacrificed
  at priority.** A creature with "{T}, Sacrifice this creature: Add one mana of
  any color." that an effect also gave a mana ability with "Activate only if
  ..." offered only the second ability, though a payment could use both. Such a
  permanent is planned in sequence, so the scan for plain sources finds nothing
  for it, and `add_activations` in
  `engine/crates/vellum_rules/src/mana/priority.rs` then looked only for a
  sacrifice without {T}. It now asks `tapped_sacrifice` too. No type stops a new
  form of mana ability from being left out of the options. Guard:
  `a_treasure_creature_can_still_be_sacrificed_at_priority` in
  `engine/crates/vellum_rules_tests/tests/all/own_color_mana.rs`.

- **A protected player was not asked whether to draw instead.** A player with
  protection from a creature that Sokrates, Athenian Teacher had given its
  ability was never asked which prevention applied to its damage (see CR 616.1):
  the protection was applied first and nobody drew. The choice offers effects by
  an object to show, protection had none, and an effect without one is applied
  first. It is now shown by what gives it. No type requires a new prevention
  effect to have an object to show. Guard:
  `a_protected_player_chooses_between_protection_and_drawing` in
  `engine/crates/vellum_rules_tests/tests/all/granted_prevention.rs`.

- **A creature that returned itself had no toughness afterwards.** Riders of the
  Mark returned itself to hand and created no Soldier tokens. A departed
  source's last-known information was kept only while its ability was waiting or
  on the stack, and a resolving ability is off the stack. `Run::remember` now
  records it. No type stops another kind of move from skipping that call. Guard:
  the Riders of the Mark scenario in
  `engine/crates/vellum_cards/src/library/effects_and_piles.rs`.

- **A count read right after the Ring tempted read stale layers.** The Ring Goes
  South stopped a debug build with "derived read while dirty", because it
  counted legendary creatures after a new Ring-bearer had changed the layers.
  `until_instruction` now refreshes them first. Guard: the debug assertion that
  found it, run by the card's scenario in the same file; no type says whether
  the layers are fresh.

- **A target bound by "that spell" or "the amassed Army" lost its number once
  the object had left.** A countered second spell left Saruman of Many Colors
  with no card to exile, a destroyed Army left Grishnákh with no creature to
  take, a copy of either ability was offered no new target, and Breaking of the
  Fellowship's "that player" stopped applying once its first target had left.
  Each target filter read an object that had left, and nothing kept its
  last-known row or looked at the departed spell's. The bound now reads
  `mana_value_of` in
  `engine/crates/vellum_rules/src/casting/targets/amounts.rs`, and the kept rows
  include carried objects. No type stops a new amount from reading a row that
  nothing keeps. Guard: the carried-bound scenarios in
  `engine/crates/vellum_cards/src/library/checks_and_targeting.rs`.

- **A player was asked who would choose when there was nothing to choose.** With
  several opponents, "an opponent chooses a nonland card exiled this way" asked
  for the opponent before it looked for such a card. No guard: no type orders
  the two questions, and only a game with three seats and no candidate shows it.

- **A new Ring-bearer was not legendary until the spell that chose it had
  finished.** Unless a card in the game triggered on the Ring tempting, the
  layers were not recomputed after the choice, so a later instruction of the
  same spell read the creature's old supertypes, and a debug build stopped on
  the stale read. `tempt` in `engine/crates/vellum_rules/src/actions/ring.rs`
  now always recomputes. Guard: the debug assertion on a stale layer read, which
  Ringsight's scenario in
  `engine/crates/vellum_cards/src/library/shared_qualities.rs` reaches. No type
  stops a new mutator from leaving the layers stale.

- **An instruction that followed "attach it to target creature" stopped the
  engine.** With Assassin Gauntlet, Hidden Blade or Hunter's Bow, the next
  instruction of the ability reads the creature, and the engine panicked with
  "derived read while dirty": attaching and unattaching changed what the layers
  give and did not compute them again. Both now do, in
  `engine/crates/vellum_rules/src/actions/attach.rs`. No type stops a new
  instruction from leaving the layers stale. Guard:
  `an_instruction_after_an_attach_or_an_unattach_reads_the_new_power` in
  `engine/crates/vellum_rules_tests/tests/all/attach_then_read.rs`.

- **A spell was not given a keyword cost for a type that an effect gives it.**
  With Maskwood Nexus, a creature spell is an Assassin, but "Assassin spells you
  cast have freerunning" passed it by, since `accepts` in
  `engine/crates/vellum_rules/src/casting/legal/granted.rs` read the subtypes
  printed on the card's face. It now reads `Spelled`, as costs and restricted
  mana do. Guard:
  `a_spell_that_an_effect_makes_an_assassin_is_given_what_assassin_spells_have`
  in `engine/crates/vellum_rules_tests/tests/all/freerunning_readers.rs`.

- **A search that splits its cards between the battlefield and the hand was not
  known to put a permanent onto the battlefield.**
  `Found::may_enter_battlefield` in
  `engine/crates/vellum_card/src/effect/found.rs` lists the destinations that
  do, and left out `Found::Split`, so nothing that asks whether an effect may
  change your permanents counted Cultivate. Guard:
  `a_split_that_sends_cards_to_the_battlefield_says_so` in that file. The list
  is a `matches!`, so a new destination can still be left out.

- **Two sources with wither at once triggered "one or more counters" twice.**
  Two creatures with wither or infect that dealt damage to one creature at the
  same time made "whenever one or more counters are put on" it trigger for each
  of them. Each source's damage put its counters as an event of its own. Damage
  dealt at one time now keeps its counters until all of it is dealt (`begin` and
  `finish` in `engine/crates/vellum_rules/src/zones/counters/at_once.rs`), and
  poison counters go the same way. Guard:
  `the_wither_of_two_sources_at_once_triggers_once` and
  `the_poison_of_two_sources_at_once_triggers_once` in
  `engine/crates/vellum_rules_tests/tests/all/counters_anywhere.rs`.

- **A land played while an effect resolved did not count as played from
  elsewhere.** A land hidden away by Shelldock Isle and played from exile left
  Visions of Phyrexia making its Powerstone, and Spider-Man 2099 not dealing its
  damage. `play_during_resolution` in
  `engine/crates/vellum_rules/src/casting/land.rs` puts the land onto the
  battlefield itself and never noted the zone it came from, as `play_land` does.
  No type makes a new way to play a land note it. Guard: the Shelldock Isle
  scenario in `engine/cards/cards_2022_h2/bro/visions_of_phyrexia.rs`.

- **"You may discard your hand. If you do" did nothing for an empty hand.** A
  player with no cards in hand may still discard their hand, and then draws. The
  outcome of an instruction says it was done only when it acted on an object, so
  the draw was skipped. Discarding a whole hand now always counts as done.
  Guard: the empty-hand scenario in
  `engine/cards/cards_2022_h2/bro/phyrexian_dragon_engine.rs`.

- **A spell's costs and restricted mana ignored the types it had on the stack.**
  A creature spell cast by The Tomb of Aclazotz is a Vampire, but Voldaren
  Estate's mana for Vampire spells could not pay for it, and cost changes for
  Vampire spells passed it by. Both read the card's printed face. They now read
  `Spelled` in
  `engine/crates/vellum_rules/src/continuous/rule_change/spelled.rs`, which also
  covers a card not yet cast. No type stops a new filter from reading the face.
  Guard: the Tomb scenarios in
  `engine/crates/vellum_cards/src/library/locked_and_returned.rs`.

- **A creature that changed control and died explored for the wrong player.**
  With its "it explores" ability on the stack, the ability's controller explored
  instead of the player who last controlled the creature (see CR 701.44c).
  Last-known information is kept only for abilities that ask for it, and nothing
  asked for explore, so `explore` fell back to the ability's controller. Guard:
  `a_creature_taken_before_it_died_explores_for_who_took_it` in
  `engine/crates/vellum_rules_tests/tests/all/exploring.rs`; no type stops a new
  instruction from reading a row that nothing keeps.

- **"The same name as that permanent" read a name that an effect had taken away
  from a permanent that had left.** The End, cast on a Grizzly Bears that
  Witness Protection had named Legitimate Businessperson, exiled every Grizzly
  Bears from its controller's zones. The End exiles the creature before it
  searches, and what a resolving effect remembers of a target it moved (`Known`
  in `engine/crates/vellum_rules/src/interpret/scene.rs`) held only the target's
  copiable names. A name that an effect sets is not a copiable value. `Known`
  now also keeps the name set, and `Known::names` is the one reader of a moved
  target's names. For the same reason, The Clone Saga's "a creature with the
  chosen name" accepted a renamed creature by the name it had lost: that trigger
  now asks `State::has_name`. Guard: the scenarios "The End takes no card with
  the name a renamed creature had lost" in
  `engine/crates/vellum_cards/src/library/once_names_and_searches.rs` and "A
  creature that an effect renamed has lost the chosen name" in
  `engine/crates/vellum_cards/src/library/delayed_triggers.rs`.

- **A choice of cards in a graveyard offered tokens sacrificed just before.**
  After sacrificing creature tokens, "return that many creature cards from your
  graveyard" listed those tokens, and a pick spent on one returned nothing. A
  token stays in its new zone until state-based actions are next checked, after
  the spell has resolved, and only cost payment left it out. The choices and
  counts an instruction makes in a zone, the hand picks of discard, behold,
  learn and put-back among them, now go through `State::only_cards` in
  `engine/crates/vellum_kernel/src/reference.rs`, so no card has to exclude
  tokens in its own filter. Guard: the scenarios "Lich-Knights' Conquest can't
  return a sacrificed creature token" and "Calamitous Tide offers no returned
  token to discard".

- **"Create a token that's a copy of that creature" made nothing once that
  creature had left the battlefield.** Genestealer Patriarch copies a creature
  that died, so its second ability never made a token, and Necroduality made
  none for a Zombie destroyed before its ability resolved. The instruction read
  only permanents still on the battlefield. It now copies the creature as it
  last existed there (CR 608.2h), and an ability that copies what it triggered
  on keeps that object's last known information while it waits. Guard: the
  scenarios `COPIES_WHAT_LEFT` in
  `engine/crates/vellum_cards/src/library/copies.rs` and
  `DAMAGED_BY_YOUR_SPIDER` in
  `engine/crates/vellum_cards/src/library/met_this_turn.rs`.

- **An instruction that creates a Role on each of several creatures created them
  one at a time.** With Marneus Calgar, whose ability draws a card whenever one
  or more tokens enter, Asinine Antics against three creatures drew three cards
  instead of one, and Become Brutes had the same fault. Both cards ran
  `KeywordEffect::CreateAttached` once for each creature, and each run was its
  own event, but an action taken on several objects is one event (CR 608.2f).
  `CreateAttached` now takes all the creatures and creates every token in one
  event (`create_on_each` in
  `engine/crates/vellum_rules/src/zones/tokens/together.rs`). Guard: the
  scenario "Asinine Antics curses three creatures in one event" in
  `engine/crates/vellum_cards/src/library/roles.rs`. No type stops a card from
  putting `CreateAttached` inside `for_each_object` again.

- **Fuzzed games stopped at a question or a payment with no legal answer.** The
  random Commander and two-player games found ten causes:

  - Mammoth Bellow and other cards with harmonize were offered for a reduction
    that shrank once they were cast. Tarmogoyf's power counts the card while it
    is still in the graveyard. `reduced::refusal` now reads the power with the
    card on the stack (CR 601.2f).

  - Phyrexian Altar and other mana abilities that sacrifice a permanent stopped
    the game when they paid for something that was resolving with the stack
    empty. The payment read what the mana was for from the top of the stack.
    `outlets::ways` is now told.

  - A spell was offered because a nonbasic land makes {R} under Magus of the
    Moon, but the payment never offered to tap the land before Phyrexian Altar
    sacrificed the Magus. `floats_first` now counts mana that an effect gives.

  - With a card with banding in the game, no division of combat damage was legal
    once Rhox had assigned its damage as though it weren't blocked. Rhox was
    held to the rule for trample, that its blockers are assigned lethal damage
    first. Its share now names Rhox itself, which sets it apart.

  - Mogg Flunkies was still declared as an attacker after the player its company
    could attack for free had left, and Propaganda made two attackers too
    expensive. `settle_attack` now asks whether it could still be chosen.

  - Attackers of a player who had left were charged Propaganda's cost for the
    one defending player who remained.

  - A creature chosen to reduce a spell's cost stayed marked for that spell
    after the casting was taken back.

  - The position shown while a question is open could have out-of-date
    continuous effects. When a card with miracle was drawn in the draw step, the
    app's view read them and stopped the game ("rules read while dirty"). The
    three replays behind that position, such as `resolve::replay_to_question`,
    now recompute them.

    The same stale position stopped a game between two decks of drafted cards,
    so all 46 cards were refused: there `GreedyAgent` asked whether a card just
    drawn could be cast for its miracle cost (`miracle_payable`), which reads
    the rule changes in force. Guard: the assertion in `State::rules_for`, and
    `the_position_shown_at_the_question_answers_whether_the_miracle_cost_is_payable`
    in `engine/crates/vellum_rules_tests/tests/all/miracle.rs`.

  - Troubling Tribbles copies itself each upkeep, and each token took a slot of
    its own until the 2,048 of the `Large` layout ran out. A token with any rule
    change was refused a shared slot. `can_stack` now allows "This creature
    can't block", which holds of every token in a stack.

  - Declaring an attacker noted what kind of creature attacked before the
    effects on attacking creatures were computed. Fearless Swashbuckler
    attacking beside Orcish Oriflamme stopped the game. `declare_attacker` now
    computes them first.

  Guards: scenarios in
  `engine/crates/vellum_cards/src/library/casting/harmonize.rs`,
  `engine/crates/vellum_cards/src/library/keywords/banding.rs`,
  `engine/cards/cards_2000/inv/phyrexian_altar.rs` and
  `engine/cards/cards_2025_h1/dft/fearless_swashbuckler.rs`, the tests in
  `engine/crates/vellum_rules_tests/tests/all/multiplayer/leave_questions/attack_costs.rs`,
  `the_position_shown_at_the_question_counts_the_card_drawn` in
  `engine/crates/vellum_rules_tests/tests/all/miracle.rs`, and
  `troubling_tribbles_double_past_the_slots_of_a_large_game` in
  `engine/crates/vellum_cards/tests/million_tokens.rs`. The mark left by a
  casting taken back has no small case. The Commander fuzzer checks for it.

- **A face-down permanent offered to turn face up at X = 0 could not be paid for
  with mana kept for costs that contain {X}.** The engine panicked with "a cost
  offered is payable". The offer saw the {X} in the cost, but `with_x` in
  `engine/crates/vellum_rules/src/objects/face_down.rs` added X to the generic
  mana and dropped the {X} before the payment began. The announced cost now
  keeps its {X} count. Guard:
  `a_manifested_creature_with_x_turns_face_up_with_the_mana` in
  `engine/crates/vellum_rules_tests/tests/all/reveal_mana.rs`.

- **One creature that two sources together dealt excess damage triggered an
  ability twice.** With Fall of Cair Andros, two Craw Wurms that dealt damage to
  one creature at once through Allies at Last made it amass Orcs 4 and then Orcs
  6\. All of that damage is one event (CR 603.2c), and the excess is what the
  sources "together dealt" past lethal damage (CR 120.10), so it amasses Orcs 10
  once. Each source's part was offered to the triggers as it was dealt.
  `excess::Shared` in `engine/crates/vellum_rules/src/combat/damage/excess.rs`
  now adds up the parts and offers each creature once. Guard: the scenario "two
  creatures that deal excess damage at once make one Army of the total" in
  `engine/crates/vellum_cards/src/library/scry_and_triggers.rs`.

- A card with craft counted cards that it had exiled itself among "the exiled
  cards used to craft it". Locus of Enlightenment, crafted with Agatha's Soul
  Cauldron, used the Cauldron's "exile target card from a graveyard" and gained
  that card's abilities too, and Mastercraft Raptor and Sunbird Effigy counted
  such a card the same way. Craft's materials were linked with the same memo as
  every card "exiled with" a permanent. Each material now also remembers
  `Memo::CraftMaterial`, and a card with craft reads only those
  (`State::referred_to`). Guard: the scenarios of `vellum_cards`'
  `library/craft.rs` that exile a card after crafting.

- **A second delayed ability made by one effect lost the objects it should
  carry.** Apple of Eden, Isu Relic exiles a hand and makes two delayed
  abilities about those cards, one on playing them and one that returns the rest
  at the next end step. The rest stayed in exile for good. A delayed ability
  acts on nothing, so `delayed_triggers::instruction` came to an empty outcome,
  and "those cards" in the instruction after it named nothing. It now keeps the
  outcome of the instruction before it, as a reflexive ability does. Guard:
  `a_land_played_this_way_draws_its_owner_a_card` in
  `engine/crates/vellum_rules_tests/tests/all/delayed.rs`.

- **A Vehicle that asks what crewed it forgot the answer in two places.** Each
  capability that makes a Vehicle remember its crewers is listed in the tests
  that keep a leaving permanent's last known information (`look_back.rs`) and
  that let a player tap creatures past the crew cost (`may_tap_more`). A new one
  was missing from both, so Adrestia returned to its owner's hand drew no card,
  and an Assassin could not be tapped after another creature had paid. No type
  ties the lists together. Guards:
  `a_vehicle_that_has_left_remembers_its_assassin` and
  `an_assassin_tapped_past_the_crew_cost_counts` in
  `engine/crates/vellum_rules_tests/tests/all/crew_triggers.rs`.

- **A counted payment with a fixed part was treated as a cost with {X}.** For
  "counter target spell unless its controller pays {2} plus an additional {1}
  for each Faerie you control", mana to be spent only on costs that contain {X}
  could pay. `asks_for_x` in
  `engine/crates/vellum_rules/src/casting/payment/unless_amounts.rs` exempted a
  count and a multiple of a count, but not a number plus a count. Guard:
  `a_fixed_number_plus_a_count_has_no_x` beside it. A number plus a party size
  ("{1} plus an additional {1} for each creature in your party") had the same
  fault until that guard covered it too.

- **A delayed ability could not copy a permanent that had left the
  battlefield.** Esoteric Duplicator's "at the beginning of the next end step,
  create a token that's a copy of that artifact" made no token, because a
  delayed ability carried only objects that still existed. One that copies what
  its creator triggered on now carries the departed permanent with its last
  known information (`State::delay_trigger_on_departed`), and the X that an X/X
  token's size is. Guard: the scenarios of
  `engine/cards/cards_2024_h1/big/esoteric_duplicator.rs`, and
  `SACRIFICED_SIZED_TOKEN` in
  `engine/crates/vellum_cards/src/library/departed_values.rs`.

- **A "becomes tapped" ability triggered once for a whole stack of tokens.**
  When a spell tapped three identical tokens that the engine keeps as one stack,
  "Whenever a creature becomes tapped" triggered once instead of three times,
  and "becomes untapped" had the same fault. The count of triggers for these two
  events in `batch` (`engine/crates/vellum_rules/src/stack/trigger/times.rs`)
  ignored how many tokens the stack holds. It now counts each token (CR 603.2c).
  Guard:
  `a_tap_trigger_triggers_for_each_token_of_a_stack_unless_it_says_one_or_more`
  in `engine/crates/vellum_rules_tests/tests/all/batched_triggers/totals.rs`.

- **A permanent that a cost sacrifices could not be tapped for that cost's
  mana.** With Urza, Lord High Artificer and two Islands, a creature wearing
  Deconstruction Hammer was not offered "{3}, {T}, Sacrifice Deconstruction
  Hammer", although Urza can tap the Hammer for {U} before it is sacrificed (CR
  601.2g). `spent_by_cost` kept every permanent a cost takes out of the mana
  payment, whether the cost tapped it or only moved it. It now keeps one the
  cost taps, and one the cost sacrifices or exiles only from mana abilities that
  would move it (`Paying::moved`, `mana::outlets_for`). Guard:
  `a_permanent_that_a_cost_sacrifices_is_tapped_for_its_mana_first` and
  `a_permanent_that_a_cost_sacrifices_is_not_sacrificed_for_its_mana` in
  `engine/crates/vellum_rules_tests/tests/all/own_costs.rs`.

- **An ability that triggers when counters are put on another permanent counted
  a stack of alike tokens as one permanent.** In the large layout, five alike
  tokens share one slot. When one instruction put a +1/+1 counter on each of
  them, "whenever one or more +1/+1 counters are put on another creature you
  control" triggered once instead of five times. The number of triggers counted
  the copies of the permanent with the ability and not the tokens given the
  counters. `queue_for_each_permanent` in
  `engine/crates/vellum_rules/src/stack/trigger/zone_batch.rs` now counts both,
  as does `batch` in `times.rs` for an ability that triggers for each counter.
  Guard: `each_token_given_counters_triggers_a_one_or_more_ability` in
  `engine/crates/vellum_rules_tests/tests/all/batched_triggers/each_token.rs`.
  No type can say that an event is about each token of a slot.

- **A permanent's plain mana ability could not be tapped at priority beside one
  with a condition.** Fanatic of Rhonas has "{T}: Add {G}." and "{T}: Add
  {G}{G}{G}{G}. Activate only if you control a creature with power 4 or
  greater." A player who tapped it by hand was offered only the second ability,
  and nothing at all without such a creature. Automatic payment was right. The
  plain scan for mana sources skips a permanent with an ability that is planned
  in sequence (one with a price, a condition or a limit), and
  `needs_ability_options` in `engine/crates/vellum_rules/src/mana/priority.rs`
  listed such a permanent's abilities one by one only for a price. It now asks
  the same question as the scan, `is_planned`. Guard:
  `two_amounts_of_one_color_are_offered_apart` in
  `engine/crates/vellum_rules_tests/tests/all/conditional_mana.rs`. A mana
  ability that makes several mana can also no longer use `if_you_control`, whose
  options name only a color.

- **An effect "until your next turn" never ended once "you" had left a
  multiplayer game.** The effect ends as that player's next turn begins, and a
  player who has left begins no turn, so the effect stayed for the rest of the
  game. With Memory Vessel, nobody could have played a card from their hand
  again. CR 800.4m says that such an effect lasts until that turn would have
  begun. `State::pass_departed_turns` in
  `engine/crates/vellum_kernel/src/phasing.rs` now ends the durations that name
  a departed player's next turn, or a point in it, as the turn passes their
  seat. Guard:
  `an_effect_until_a_departed_players_next_turn_ends_as_that_turn_would_have_begun`
  in
  `engine/crates/vellum_rules_tests/tests/all/multiplayer/leave/durations.rs`,
  which tries each kind of duration that names a turn. No type can require it,
  because a duration is a value that ends only when a turn asks for it.

- **+1/+2, -0/-1 and other counters did not change power or toughness.** Armor
  Thrull's +1/+2 counter and Shield Sphere's -0/-1 counter appeared on the
  creature and did nothing. Layer 7c applied only the +1/+1 and -1/-1 counters,
  which an object keeps in fields; every other kind is a row of the counter
  table, and nothing read the rows for power and toughness. It now applies each
  kind by `CounterKind::pt_change`, which reads the sizes from the kind's name.
  Guard: `counters_of_other_sizes_change_power_and_toughness` in
  `engine/crates/vellum_rules_tests/tests/all/pt_counters.rs`.

- **A copy that "has changeling" was not every creature type.** An
  Omni-Changeling copy of Ornithopter had the changeling keyword and only
  Ornithopter's type. A printed changeling card has every creature type in its
  printed type line, so nothing derived the types from the keyword that a copy
  exception adds. `Copiable::with_excepted_subtypes` now does. Guard:
  `a_copy_that_gains_changeling_is_every_creature_type` in
  `engine/crates/vellum_rules_tests/tests/all/copy_changeling.rs`.

- **An effect on several creatures "for as long as it has a counter on it" could
  outlast the counters.** In a game with a card that forbids a keyword, such as
  Archetype of Courage, a resolving effect starts through `start_allowed` in
  `engine/crates/vellum_rules/src/continuous/layers/forbidden.rs`. That function
  started one effect on the whole set, but a duration that each permanent's own
  counters keep going needs an effect for each permanent, and the check that
  ends such effects skips one on a set. Both paths now use `start_on_each` for
  the durations that `ends_by_permanent` names, "for as long as it's suspected"
  among them. Guard: `creatures_suspected_together_stop_being_suspected_apart`
  in `engine/crates/vellum_rules_tests/tests/all/suspected.rs`.

- **A creature that left the battlefield before its explore ability resolved did
  not explore.** With Merfolk Branchwalker's enters ability on the stack and the
  Branchwalker killed in response, nobody revealed a card. The rules say that a
  permanent which has left still explores, so its controller still takes the
  land or may put the card into the graveyard. `explore` had code for that case,
  but `explore::instruction` in
  `engine/crates/vellum_rules/src/actions/explore.rs` called it only for
  permanents still on the battlefield. It now also calls it for the ability's
  source, or the permanent the ability triggered on, once that has left. Guard:
  the rules-library scenario "It still explores X times after it has left the
  battlefield" in `engine/crates/vellum_cards/src/library/actions/explore.rs`,
  which the oracles play too.

- **An exhaust mana ability paid for spells again and again.** A player who
  chose each mana source by hand could tap a permanent for "Exhaust — {T}: Add
  {W}{W}{W}", untap it and do so again, though it says "Activate only once". Two
  parts of the solver activate the ability a player names, and only the one for
  abilities with a price or a counted product records the use. `pays_extra` in
  `engine/crates/vellum_rules/src/mana/manual.rs` now sends every mana ability
  with an activation limit there. Guard:
  `an_exhaust_mana_ability_paid_with_by_hand_is_used_up` in
  `engine/crates/vellum_rules_tests/tests/all/activation_limits.rs`, and
  `each_kind_of_lent_mana_ability_pays_once_each_turn` in `lent_once.rs` beside
  it, which plays each shape of cost under both ways to pay.

- **A permanent could not tap for the mana of its own craft ability.** Sunbird
  Standard with four other lands could not be crafted, though its {T} ability
  makes the fifth mana. The check of what an ability's cost uses up
  (`spent_by_cost` in `engine/crates/vellum_rules/src/casting/legal/spent.rs`)
  left out every source that the cost exiles, but mana abilities are activated
  before costs are paid, and a tapped permanent can still be exiled. It now
  leaves craft's source in. Guard: the scenario "The Enigma Jewel pays for its
  own craft and Locus copies what it activates" in
  `engine/crates/vellum_cards/src/library/craft.rs`.

- **The game froze when a player could cast beside Cascading Cataracts.**
  Building the player's view plays out each way of paying for a cast, to show
  what it would tap (`walk` in `engine/crates/vellum_view/src/preview.rs`). A
  source that makes mana in any combination of colors gives a cast dozens of
  payment plans, and after a plan the engine can ask for a plan again within the
  same cast. `walk` branched at every such question, so the copies multiplied
  and the view was never built. It now branches at the first plan question of a
  cast only, and a cast with more than eight plans previews its default plan
  alone. Guard: `a_cast_with_dozens_of_plans_previews_its_default_alone` in
  `engine/crates/vellum_session_tests/tests/preview.rs`.

- **A game stopped as combat ended, with "rules read while dirty".** In a game
  whose turns can gain or lose steps, the engine asks before each step whether a
  rule skips it (`rule_change::skips` in
  `engine/crates/vellum_rules/src/continuous/rule_change.rs`). It asked right
  after the attackers left combat, before it had recomputed the continuous
  effects that depend on attacking, such as The Masamune's, so a build without
  debug assertions could have skipped a step by a rule that no longer applied.
  `rule_change::skips` now recomputes stale effects itself, so no caller can ask
  it too early. Guard: that signature, the assertion in `State::rules_for`,
  `a_skip_while_attacking_ends_with_combat` in
  `engine/crates/vellum_rules_tests/tests/all/turn_plan.rs`, and
  `a_game_whose_layers_change_as_combat_ends_reads_no_stale_rules` in
  `engine/crates/vellum_search/tests/all/batch.rs`.

- **A creature kept or lacked an ability after it was tapped or untapped beside
  The Seriema.** At seven charge counters, The Seriema has "Other tapped
  legendary creatures you control have indestructible", which its station
  ability grants it. Tapping or untapping a legendary creature then changed
  nothing until something else recomputed the continuous effects. The engine
  computes them again after a change only if an ability on the battlefield reads
  what changed (`Inputs` in
  `engine/crates/vellum_kernel/src/static_ability/inputs.rs`), and it looked for
  such abilities on the faces of the permanents, where a granted ability is not.
  The recompute now adds what each granted ability reads (`Inputs::of_granted`),
  and the card table refuses an emblem whose ability reads anything of the kind.
  Guard: the reference check that random games run compares the saved results
  with a fresh recompute, two such games of The Seriema are played in
  `engine/crates/vellum_search/tests/all/batch.rs`, and `Inputs::of_effect` is
  the one list of inputs for printed abilities, granted ones and emblems.

- **A cast copy of a card was treated as not cast.** A prototyped Arcane Proxy
  copies a Thunder Salvo in its graveyard and casts the copy (CR 707.12), and
  the Salvo dealt one damage too much because it counted itself among the other
  spells cast. The copy is a token, as a copy of a spell is, and every token on
  the stack was taken to be uncast. A token now remembers that it was cast as it
  becomes cast (`casting/steps.rs`). No type separates the two kinds of copy, so
  the guard is the pair of scenarios in Thunder Salvo's card file, one for a
  cast copy and one for an uncast copy.

- **A game that outgrew the small state forgot the use of a lent ability.**
  Agatha's Soul Cauldron lent a creature the exhaust ability of an exiled
  Stampeding Scurryfoot, and the creature used it. Once the game had more
  objects than the `Small` layout holds and went on in `Large`, the creature
  could use the ability again, though an exhaust ability can be activated only
  once. The memo of the use names the card that lent the ability by the low
  eight bits of its slot number, and the same card has another slot number in
  `Large`. In `Large`, two cards whose slots were 256 apart also shared one
  limit. The key now holds the whole slot in its layout's own type
  (`AbilityKey<L>` in
  `engine/crates/vellum_kernel/src/memos/graveyard_cast.rs`). Guard: the type,
  since a key of one layout no longer compiles as a key of the other and
  `AbilityKey::relayout` must convert it; the
  `a_lent_abilitys_use_is_remembered_from_small_to_large_and_back` test in
  `engine/crates/vellum_kernel/src/memos/tests.rs`; and the comparison of both
  layouts that random games run.

- **A card with two faces was offered as the wrong kind of spell.** Kellan, the
  Kid's "you may cast a permanent spell" offered Stomp, an instant, from
  Bonecrusher Giant, and Omnispell Adept's "cast an instant or sorcery spell"
  did not offer it. The offer filtered the cards in hand by type and then
  offered every face. The kind of spell is now part of the offer's terms
  (`CastTerms::spell`) and is read of each face. Guard: the scenarios of Kellan,
  the Kid and Omnispell Adept, and the card-mutant that drops the kind of spell.

- **A Clone of Freestrider Commando entered with counters although mana was
  spent to cast it.** A spell records the mana spent on it only when something
  in the game reads it, and a Clone does not read it itself. The game's
  capabilities asked for every spell to record it only for a replacement whose
  number of counters is that mana, not for one whose condition reads it
  (`replacement_capabilities` in
  `engine/crates/vellum_kernel/src/table/capability/face.rs`). Guard: the Clone
  scenario of Freestrider Commando.

- **Hollow Marauder's second opponent saw the first one's discard before
  choosing.** Several targeted players discarded one after another, although
  they choose in turn order and then discard at once (CR 101.4). The list of
  player groups that discard together lacked targeted players (`instruction` in
  `engine/crates/vellum_rules/src/actions/discard.rs`). Guard: the three-player
  scenario of Hollow Marauder.

- **Ral, Leyline Prodigy's −8 offered creatures and refused the instants on
  their cards.** "You may cast instant and sorcery spells from among them" let
  its player cast nothing from a creature card with an Adventure, though the
  Adventure is an instant or sorcery spell. The permission picked the cards that
  are instants or sorceries, and never asked which face was being cast. A
  permission now says which spells it is for (`CastTerms::spell`,
  `FacesPermitted` in `engine/crates/vellum_kernel/src/effects/permission.rs`),
  and each face is asked by itself. Guard: the
  `a_permission_for_instants_and_sorceries_reads_the_face_that_is_cast` test in
  `engine/crates/vellum_rules_tests/tests/all/casting_permissions.rs`, and the
  scenario of Ral, Monsoon Mage.

- **A turn-long ban on attacking ended when the player who made it left.** In a
  game of three, a kicked Orim's Chant stopped keeping creatures from attacking
  as soon as its caster conceded. The ban is stored on the player who made it,
  and every effect stored on a player ended as that player left
  (`end_effects_of_departed`). A ban on a set of creatures now stays. Guard: the
  scenario `A_BAN_OUTLASTS_ITS_MAKER` in
  `engine/crates/vellum_cards/src/library/multiplayer/leaving.rs`.

- **A cost change for a chosen card name stopped the engine.** While cost
  changes learned to read a chosen creature type, their test for "reads a chosen
  value" asked `Capability::ReadsChosen`, which a game that reads only a chosen
  card name doesn't have. Casting any spell in such a game reached an
  `unreachable!`. Guard: the test
  `two_permanents_naming_a_spell_each_increase_its_cost` in
  `engine/crates/vellum_rules_tests/tests/all/spell_costs.rs`.

- **Three crashes in fuzzed Commander games.** A Curse stayed attached to a
  player who conceded while a question was open, because state-based actions had
  not run yet. A subgame dealt no commanders, so one with anything in its
  command zone held none of the table's. A copy token that left the game with
  its owner carried its copy effect along, which then pointed at the next token
  in its slot. The Curse is now unattached as the player leaves, the subgame's
  command zone gets the commanders (CR 730.2c), and a copy leaving the game
  carries nothing. Guard: the invariant checks that `just fuzz` runs, with
  `a_curse_on_a_player_who_leaves_is_attached_to_nothing`,
  `a_copy_token_leaves_no_copy_effect_behind` and
  `a_subgame_starts_with_each_commander_in_its_command_zone` in
  `engine/crates/vellum_rules_tests/tests/all/multiplayer/`.

- **A permanent destroyed together with others forgot which modes it had
  chosen.** "Choose one that hasn't been chosen this turn" is remembered by the
  permanent that has the ability, so once Genku, Future Shaper had died with two
  other permanents, both of its triggers could choose the same token, and a mode
  chosen earlier in the turn could be chosen again. The last known information
  of such a permanent now keeps its modes (`LastKnown::modes_chosen`), and the
  triggers that still wait read and extend them. Guard: the scenarios of Genku
  in `engine/crates/vellum_cards/src/library/combat_and_exile.rs`.

- **A stack of Powerstone tokens paid as one token.** With three Powerstones
  kept as one stack, a player could not be offered a cost such as {3} that the
  three tokens pay. The cached funds a cost is checked against added a source of
  restricted mana once, not once per token in its stack (`restricted_units` in
  `engine/crates/vellum_rules/src/mana/pool.rs`). Guard: the
  `a_stack_of_powerstone_tokens_makes_one_mana_for_each_token` test in
  `engine/crates/vellum_cards/tests/million_tokens.rs`, and the reference check
  that random games run.

- **A mana ability could exile the card being cast from the graveyard.** With a
  source that says "{T}, Exile a card from your graveyard: Add one mana", or one
  that forages, a flashback spell was offered as though that source could exile
  the spell's own card for mana. The spell could then not be paid for, and the
  engine stopped. The check now leaves out the card being cast, as the payment
  does. Guard:
  `a_cost_and_each_digger_take_cards_of_their_own_on_150_seeded_boards` in
  `engine/crates/vellum_rules_tests/tests/all/outlet_payment/foragers.rs`.

- **Two identical restricted mana made a pointless question.** With two {R} from
  one Arena of Glory floating, a spell for {R} asked its player which of the two
  to spend. The mana solver kept plans apart by which units they spent, though
  the units were the same mana. A plan now spends such a unit only after every
  one before it that is the same. Guard: the scenario "The Arena's two mana give
  haste to two creature spells" in
  `engine/crates/vellum_cards/src/library/mana_priced_riders.rs`.

- **More than eight restricted mana in a pool overflowed a payment plan.** A
  plan marked the units it spends in the bits of a byte, which a wide game's
  pool can exceed. It now has 32 bits, and a payment considers at most 32 such
  units. Guard: `ten_floating_mana_pay_one_cost_in_a_wide_game` in
  `engine/crates/vellum_rules_tests/tests/all/reveal_mana.rs`.

- **Decree of Justice never triggered when it was cycled.** Its "When you cycle
  this card" ability worked only on the battlefield, as an ability does by
  default, but the cycled card is in the graveyard. Guard: the definition check
  `Malformed::CycledThis` refuses such a trigger that does not work in the
  graveyard and in exile.

- **A second reflexive ability did not see the coin flip the first one saw.** In
  "flip a coin. When you win the flip, ... When you lose the flip, ...", a won
  flip triggered both abilities, because the first reflexive instruction cleared
  the result that the second one reads. A reflexive instruction now leaves the
  result of the instruction before it. Guard: the two hand-written scenarios in
  `engine/cards/cards_2024_h1/otj/breeches_the_blastmaker.rs`.

- **A countered spell was not copied by a reflexive ability.** Breeches, the
  Blastmaker's "copy that spell" copied nothing once the second spell had been
  countered, and the damage read its mana value as 0. The spell was kept as it
  last was only for a trigger that copies it itself, not for one that carries it
  to a reflexive ability. Guard: the same scenarios.

- A player with five or more Powerstone tokens, in a game with a priced mana
  ability such as Standing Stones, was counted as able to pay any cost. Random
  games reported "the cached funds disagree with the sequence reference", and a
  convoke spell could be offered for mana that may not be spent on it. A small
  layout lists four sources of restricted mana. With a fifth, `Funds` assumed
  yes and relied on the payment's own scan to find the layout full, but beside a
  priced ability that scan merges the sources of one card, so it was not full
  and answered no. `Funds::pays_restricted` and `Funds::pays_with_objects` now
  leave the answer to that scan. Guard:
  `the_funds_count_a_fifth_source_beside_a_priced_ability` and
  `a_convoke_spell_is_not_offered_for_five_sources_it_cannot_spend` in
  `engine/crates/vellum_rules_tests/tests/all/spent_on_anything_else.rs`.

- Countering the ability of one token of a stack, with an effect that says its
  source loses all abilities, stripped every token of the stack, because the
  stack is one object to a continuous effect. One token is now split off before
  the source is recorded (`into_instruction` in
  `engine/crates/vellum_rules/src/actions/counter.rs`). Guard:
  `a_countered_ability_of_a_stack_strips_one_token` in
  `engine/crates/vellum_rules_tests/tests/all/stacks.rs`.

- A discard cost could take the only card that made its mana: a Blood token
  offered to discard Simian Spirit Guide, which then had to be exiled from hand
  to pay the {1}, and the engine stopped. A spell with a discard cost was
  offered the same way. Discard costs are now checked against mana from cards in
  hand. Guard:
  `a_card_that_must_make_the_mana_is_not_discarded_for_the_same_cost` in
  `engine/crates/vellum_rules_tests/tests/all/hand_mana.rs`.

- The test-only sequence reference for mana payments gave every token of a stack
  the same source number beside a priced mana ability that counts, so
  sacrificing one Treasure used up them all, and it reported the engine as
  wrong. Each token is now its own source. Guard:
  `the_sequence_reference_sacrifices_each_token_of_a_stack` in
  `engine/crates/vellum_rules_tests/tests/all/sacrifice_mana.rs`.

- **A shuffle whose player was read from a shuffled card never happened.** Stay
  Hidden, Stay Silent's "Shuffle enchanted creature into its owner's library"
  moved the creature and shuffled nothing, so manifest dread then offered the
  very creature from the top of the library. The players were read after the
  cards had moved and become new objects, with the Aura attached to nothing.
  `into_instruction` now reads them once, before the move. Guard:
  `a_shuffle_whose_player_is_read_from_the_shuffled_card_still_shuffles`. An
  object that had already left, such as a source destroyed in response, lost its
  owner's shuffle the same way (CR 701.24c). Guard:
  `a_source_that_left_still_has_its_owners_library_shuffled`.

- **"If this creature is untapped" was false once the creature had left.** Nim
  Abomination destroyed in response to its end step trigger cost its controller
  no life. A condition on whether the source is tapped now reads the last-known
  information of a source that has left. Guard: the two Nim Abomination
  scenarios in `engine/crates/vellum_cards/src/library/duskmourn_clauses.rs`.

- **A copy exception listed on one half of a Room panicked.** With both doors
  unlocked, an ability of the half that lists an exception named the combined
  face, which lists it under no half ("an addition of a face neither front nor
  back"). `Addition::listed` resolves it to the half. Guard: the Mirror Room
  scenario in the same file, and every copy effect makes its addition with it.

- **The game froze when a spell with X targets could be cast beside a card whose
  price reads targets.** With Malicious Advice ("Tap X target artifacts,
  creatures, and/or lands") in hand and Luminous Rebuke ("This spell costs {3}
  less to cast if it targets a tapped creature") anywhere in the game, the rules
  asked for each X whether some choice of targets leaves the cost payable, by
  trying every ordered choice. For an X one too large to pay, that was 40 * 39
  \* ... * 33 choices, though Luminous Rebuke's rule never applies to Malicious
  Advice. `TargetPrices` now finds the rules that can apply to the spell, and
  with none the cost is checked once. Otherwise `Completions` in
  `vellum_rules/src/casting/targets/completion.rs` tries one choice of those
  that must cost alike. Guard: `an_unpayable_x_is_refused_in_a_few_checks`
  counts the cost checks, and
  `a_game_with_x_targets_and_a_price_read_from_targets_ends` plays the game that
  froze.

- **A morph card on top of a library was cast face down by the wrong rule.**
  With Glarb, Calamity's Augur, whose permission is for spells with mana value 4
  or greater, Battering Craghorn could be cast face down from the top of the
  library, though a face-down spell has mana value 0. The permission was asked
  only of the card's printed faces, and any face it accepted let the face-down
  cast through; a card none of whose faces it accepted was never offered face
  down either. `source` in `casting/legal/library_top.rs` and `casts` in
  `casting/legal/special.rs` now ask the permission about the face-down spell.
  Guard: the scenarios "Glarb casts no creature face down from the top" and
  "Assemble the Players casts a creature with power 3 face down".

- **The turn's counts of creatures that died and permanents sacrificed took a
  stack of tokens for one.** In a game large enough to keep identical tokens as
  one stack, three Soldier tokens that died together added 1 to "the number of
  creatures that died this turn". `put_into_graveyards` and `sacrificed` in
  `engine/crates/vellum_rules/src/replacement/event/left.rs` added 1 for each
  move, and a stack moves in one. They now add the number of tokens in the
  stack, as the count of exiled creatures did. Guard:
  `the_tallies_count_each_token_of_a_stack_that_leaves` in
  `engine/crates/vellum_rules_tests/tests/all/batched_triggers/totals.rs`.

- **An activated ability with {X} and a target "with mana value X" was offered
  only when 0 was a legal X.** Rydia, Summoner of Mist could not return a Saga
  of mana value 5 with five lands, because the check that offers an ability
  looked for a target at the least X alone, and the X chooser stopped at the
  first X with no target. Spells already searched every X that has a target
  (`XTargets` in `engine/crates/vellum_rules/src/casting/targets/x.rs`), and
  activated abilities now use the same search. Guard: the scenario "Rydia
  returns a Saga when only a larger X has a target".

- **A card whose power is the number of cards in a hand stopped the game** as
  soon as anything read that power outside the battlefield, such as Psychosis
  Crawler in a hand or on the stack. The layers read the amount on a permanent
  and the card table accepted it, but the query for a card that is no permanent
  took every count for one of graveyards or exile. The query now counts hands
  too, and both name them with one type, `HandScope`. The table also refuses two
  amounts that only the layers read, a player's speed and the counters on the
  permanent itself, when they define a power. Guard: the kernel test
  `every_amount_the_table_admits_is_read_off_the_battlefield`, which gives each
  kind of amount to the table and reads each one it accepts.

- An ability that counts unspent mana ("as long as you have six or more unspent
  mana") made the layer results stale as each mana was added, and marking that
  mana as made by a Cave then read the source's subtypes from them, which
  panicked in a debug build. `mark` in
  `engine/crates/vellum_rules/src/mana/remembered/marked.rs` now refreshes the
  layers first. Guard:
  `an_ability_that_counts_unspent_mana_does_not_hide_the_source` in
  `engine/crates/vellum_rules_tests/tests/all/mana_sources.rs`.

- A Cave sacrificed for mana with a spending restriction counted for nothing on
  Bat Colony where the payment planned a sequence of mana abilities. The mana's
  source was read by its slot, which held the card in the graveyard by then.
  `add_amount` in `engine/crates/vellum_rules/src/mana/remembered/pool.rs` now
  asks what the permanent last was. Guard:
  `restricted_mana_from_a_sacrificed_cave_counts` in
  `engine/crates/vellum_rules_tests/tests/all/mana_sources.rs`.

- **A won coin flip took a creature spell and then countered it too.** The first
  definition of Invert Polarity asked "if you win the flip" and then "if you
  lose the flip" as two conditions. Both read the outcome of the last
  instruction, and after the first branch that was the choice of new targets,
  which does nothing for a spell with none. The definition is now one `if_else`,
  and the comment on `if_you_lose_the_flip` says when to write it so. Guard: the
  scenarios of `engine/crates/vellum_cards/src/library/spell_control.rs`. A
  definition check could refuse the second condition after an instruction for
  the first. No other card asks both.

- **"You may exile your hand" was never asked of a player with no card in
  hand.** The question was skipped because the exile would move nothing, so "if
  you do" was false, although the player may choose it and has then done it. The
  question and the exile now ask whether the instruction names a whole hand
  (`Objects::is_whole_hand`), which answers for every such card. Guard: the
  scenario "Herigast's cast trigger draws three with an empty hand".

- **An exiled card was not offered for its emerge cost, or at 1 life for its
  Phyrexian symbols, when only the permission's mana could pay for it.** The
  check for a reduced cost (`legal/reduced_cost.rs`) never read which mana the
  permission lets a player spend, and the check of the permission left a cost
  with Phyrexian symbols as it was. The payment itself was right in both cases.
  Guard: two scenarios in
  `engine/crates/vellum_cards/src/library/casting/colorless_as_color.rs`. No
  type can guard the class, since the checks of a cast before it is on the stack
  read the permission by hand.

- **A spell cast through Festival of Embers could be paid for with life its
  caster did not have.** With 1 life, a Lightning Bolt in the graveyard and Mana
  Confluence as the only land, the Bolt was offered, though the Festival's 1
  life and the land's 1 life can't both be paid (CR 119.4). The life that a
  permission to cast from a graveyard asks for was compared with the caster's
  life alone, and never counted among what the spell still owes while its mana
  is paid. `graveyard::life_to_begin` now counts it as a cast is offered, and
  `owed::all` as it is paid for. Guard: `X_LIFE_BESIDE_A_PERMISSION` in
  `engine/crates/vellum_cards/src/library/announced_costs.rs`.

- **A static ability that an effect granted did nothing when its own effect
  belongs to layer 6.** Tenth District Hero became Mileva and gained "Other
  creatures you control have indestructible", and Doom Blade still destroyed the
  others. The layers gave the granted ability the timestamp of the creature that
  has it, which is earlier than the effect that grants it, so its effect came up
  in layer 6 before the ability was there. Its timestamp is now the later of the
  two (CR 613.7a). Guard: the scenario "Tenth District Hero becomes Mileva,
  whose ability keeps others from destruction".

- A spell that collects evidence and then exiles a number of cards from the
  graveyard as its cost let its caster add cards to the evidence until too few
  were left for the exile, and the payment stopped the game. The filter that
  keeps enough cards for later parts of a cost looked only for later evidence.
  It now looks for every later part that takes cards of the graveyard. Guard:
  the seeded boards of
  `each_card_of_a_graveyard_pays_for_one_part_on_seeded_boards`, which play such
  a cost to its end every way it can be paid.

- **A modal spell could be offered a mode whose only target cost too much.**
  While Icefall Regent taxed spells that targeted it, a "destroy target
  creature" mode was offered to a player who could not pay the {2}, and then no
  target was. The check of what targets cost read only spells that are not
  modal, and tried each target of "up to two target creatures" alone, so two
  taxed targets could be announced with the mana for one. Modes, numbers of
  targets, X, Phyrexian payments, spliced cards and choices of costs are now
  offered only where some legal targets leave the whole cost payable
  (`casting::targets::costs`). Guard: `target_life.rs` in
  `engine/crates/vellum_rules_tests/tests/all/`. No type can say that a later
  question will have an answer.

- A stack of identical tokens that blocked triggered "whenever this creature is
  dealt damage" for the tokens that survived undamaged, with the damage dealt to
  all of them as the amount. Combat damage splits the damaged tokens from their
  stack (`mark_stacked_blocker_damage`), but the step's totals still named the
  stack they came from. The totals now name the damaged tokens, and each is
  offered its own share (`each_token` in `stack/trigger/damage.rs`). Guard: the
  test `each_token_of_a_stack_counts_only_the_damage_dealt_to_it`.

- An enters trigger that says "if you cast it from your hand" did nothing once
  its creature had left: Amped Raptor killed in response gave its energy and
  exiled no card. "If you cast it" already read the row kept as the permanent
  left, but "from your hand" asked only the permanent. `LastKnown` now keeps the
  zone the spell was cast from, and `Condition::CastFrom` reads it. Guard: the
  scenario "Amped Raptor killed in response still exiles a card and offers its
  cast" in `engine/crates/vellum_cards/src/library/casting/for_counters.rs`.

- "Each player may [several instructions]" had the first player do everything
  before the next was asked, so a later player saw the cards an earlier one had
  exiled (see CR 101.4). `for_each_player` over such a `may` now asks every
  player first (`for_each_player_may`). Guard:
  `every_player_answers_before_any_of_them_acts` in
  `engine/crates/vellum_rules_tests/tests/all/kept_objects.rs`.

- "Choose up to that many creatures" counted a stack of identical tokens as one
  creature, so a player who could choose three was offered one. Only a game in
  `Large` stacks tokens. `any_number` in
  `engine/crates/vellum_rules/src/actions/choose_cards.rs` now counts the
  tokens. Guard: `up_to_three_are_chosen_from_one_stack_of_tokens` in
  `engine/crates/vellum_rules_tests/tests/all/stacks.rs`.

- **A spell that restricted mana of one color could pay for was not offered.** A
  land with "Add two mana of any one color. Spend this mana only to cast ..."
  could pay {2} for its spell, but the spell was not among the options. The
  quick count of what mana is available left such a source out, so that it would
  not pay {G}{U}, and relied on a search that runs only in games with other
  kinds of mana ability. The count now asks the payment's own scan
  (`pays_in_one_color`). Guard: the test
  `restricted_mana_of_any_one_color_offers_the_spells_it_pays_for`, which reads
  the options offered and not the payment check alone.

- A target "attached to that creature" stayed legal when the creature target had
  become illegal: Fiery Annihilation at a creature that gained protection from
  red in response dealt no damage and still exiled its Equipment. The check on
  resolution asked only that the Equipment was attached to the same object, not
  that the object was still a legal target. `still_legal_for_spec` now asks both
  (`host_legal`). Guard: the scenario "Fiery Annihilation leaves the Equipment
  of a creature that gained protection".

- **A creature that was to come back after dying stayed in the graveyard.** The
  first definitions of Unstoppable Slasher and Meathook Massacre II returned
  `Objects::TriggeredOn`, the permanent that died, which is nothing once it has
  left the battlefield (CR 400.7). The return takes
  `Objects::TriggeredOnIn(Zone::Graveyard)`, the card it became. Guard: each
  card's own die-and-return scenarios. A definition check that refuses
  `TriggeredOn` in a `PutOnto` under a dies trigger would guard the class, and
  was not added with these cards, whose change was limited to the renderer and
  card files.

- An instruction after "create a token that's a copy of" an Aura acted as though
  the token existed when it could not enter, because nothing was legal for it to
  enchant (CR 303.4g). `create_batch` in `vellum_rules/src/zones/tokens.rs` left
  such a token out of the created ones only when the effect itself named what
  the token is attached to, as a Role's does. It now leaves out every token that
  is still in no zone. Guard: `AURA_NOT_CREATED` in
  `engine/crates/vellum_cards/src/library/names_and_origins.rs`.

- **Painter's Servant did not color the cards that a permanent's power counts in
  exile.** With blue chosen, a Sunbird Effigy crafted with a colorless artifact
  could tap for {U} but was still 0/0. The layers stored the list of effects
  that reach other zones only after they had applied every effect, so an amount
  read in layer 7a could not see a color given in layer 5, and read the printed
  colors instead. The list is now stored before the first effect applies, and
  the count reads `State::colors`, as the mana ability does. Guard: "Painter's
  Servant gives Sunbird Effigy's colorless material a color" in
  `engine/crates/vellum_cards/src/library/craft.rs`.

- **A card in exile whose own power counts the cards exiled with it stopped the
  game** when another permanent added up the power of that card. The layers took
  the counting object from the battlefield position of the ability's source,
  which a card in exile does not have. `exiling` in
  `engine/crates/vellum_rules/src/continuous/layers/apply/amounts.rs` now takes
  the card in exile itself then. Guard:
  `a_material_that_counts_its_own_exiled_cards_has_none` in
  `engine/crates/vellum_rules_tests/tests/all/craft_materials.rs`.

- "Whenever one or more creatures your opponents control are dealt excess
  noncombat damage" missed the damage that a source with deathtouch and another
  source deal to one creature together: 1 from Typhoid Rats and 2 from Balduvian
  Bears to a creature with toughness 4 made no Treasure. Each source's part was
  compared with lethal damage by itself. `excess::Shared` now adds up what the
  sources of one instruction deal. No type can say that two parts are one event.
  Guard: the rules-library scenario "deathtouch makes the damage another source
  deals with it excess".

- A creature with "{T}: Add {G}" that was granted "{T}, Sacrifice this artifact:
  Add one mana of any color" could make only green mana. The payment solver
  looks for a second mana ability that sacrifices its source only in a game with
  `Capability::SacrificeAlternative`, and the card table set that for a face
  whose own abilities have one, not for a face that grants one. The table now
  sets it for such a grant too. Guard: "a mana creature that is a Treasure makes
  mana with either ability" in
  `engine/crates/vellum_cards/src/library/exiled_and_returned.rs`.

- "Put the rest on the bottom of your library in a random order" left revealed
  cards on top. Marina Vendrell reveals seven cards, and those that were no
  enchantments stayed where they were, because the instruction moved only cards
  outside the library, as Endurance and Possibility Storm need.
  `zones::library::put_instruction` now moves every card named. Guard: Marina
  Vendrell's scenario in `library/doors.rs`, which checks the top card after.

- A search for a card that "doesn't have the same name as" others accepted every
  card. Central Elevator could find a second copy of a Room whose doors were
  unlocked, because the search's filter was tested without a place to look those
  names up, where the name test is always false and its negation true. The names
  are now looked up once, before the cards are tested
  (`actions/search/described.rs`). Guard: the scenario "Central Elevator finds
  no card that shares a name with an unlocked door".

- A source that makes two restricted mana of any one color, such as Overgrown
  Zealot, was counted as able to pay {G}{U}, because each of the two was counted
  as mana of any color. `mana::pool::usable` now leaves such a source to the
  search that plans whole payments, which picks one color for both. Guard:
  `two_restricted_mana_of_any_one_color_are_never_two_colors`.

- A permanent card that was a copy of another card, and each card under a merged
  or melded permanent, was counted wrongly by descend: "you descended this turn"
  read the card that a copy had copied, and never saw the cards under a merged
  permanent, which the kernel moves after it. `cards_of` in
  `vellum_rules/src/replacement/event/left.rs` now lists every card that goes to
  a graveyard as the card it really is, for descend and for "creature cards were
  put into graveyards" alike. Guard: the scenarios "The cards of a merged
  creature are two creature cards" and "A creature card that was a copy of an
  artifact is a creature card" in `vellum_cards/src/library/turn_records.rs`.

- Damage from a creature that had left the battlefield, such as one sacrificed
  to pay for its own ability, was credited to the active player by "red sources
  you controlled dealt 4 or more noncombat damage this turn", whoever had
  controlled the creature. Only sources with deathtouch, lifelink, infect or
  wither kept who controlled them as they left. `record_waiting_source` in
  `vellum_kernel/src/last_known/departing.rs` now keeps it of every source of a
  waiting ability in a game that asks. Guard: the scenario "A creature
  sacrificed for its own ability is a source its controller had" in
  `vellum_cards/src/library/turn_records.rs`.

- **Seven crashes and hangs that fuzzed games reached.** A player who left
  before the game started could still be asked to choose play or draw, and a
  mulligan that only they still had to answer stayed open. An Aura or Equipment
  put onto the battlefield attached from a shared graveyard named no controller.
  A copy of a transformed card, in a game with echo, read the copied face on a
  card with one face. Speed's ability, triggering in the middle of combat
  damage, and the count of a cast spell's filters each read stale layer results.
  Guards: `a_starting_player_who_leaves_during_the_mulligans_takes_no_turn` and
  `the_last_player_to_declare_a_mulligan_can_leave` in
  `vellum_search/tests/all/commander.rs`, and scenarios of One Last Job and
  Clever Impersonator. The two stale reads have none yet: they show only in fuzz
  seeds, and two hand-written positions passed without the fix. The layer
  results' debug assertion stops their class in fuzzed games.

- A card with "whenever this attacks an opponent" could not be put in a game:
  building the card table refused its trigger. The listener classifier in
  `vellum_kernel/src/listener.rs` admits a player relation on an attack trigger
  only by name, and the new use of "each opponent" was not named. The card's
  generated runs in `just set check` stopped it before it landed. Guard: those
  runs and `ATTACKS_AN_OPPONENT_SCENARIOS` in
  `vellum_cards/src/library/instructions.rs`.

- A look at the top cards of a library for a card "of the chosen type" never
  found one: Icon of Ancestry with Bear chosen offered nothing with Grizzly
  Bears among the three cards. The dig applied its filter to the cards directly,
  which compares a chosen value with zero, where every other resolving effect
  reads it through the resolution. `dig` now takes the resolution (`Run`) and
  matches the cards with `Scene::passing`, so a chosen value, a shared name and
  a comparison with an amount work in a dig too. Guard: the type system (`dig`
  and the looks it calls take a `Run`) and
  `a_dig_takes_a_card_of_the_chosen_type`.

- **A granted damage trigger counted a stack of tokens once.** In a game large
  enough to keep identical tokens as one stack, "whenever a creature deals
  combat damage to a player this turn" (The Clone Saga) triggered once for a
  whole stack of attackers. `match_delayed` in
  `vellum_rules/src/stack/trigger/delayed.rs` queued one ability for each damage
  event, and a stack deals its damage in one. It now queues one for each token.
  Guard: `an_ability_about_one_player_triggers_for_each_token_that_hits_them` in
  `vellum_rules_tests/tests/all/combat/stacked_damage.rs`.

- **Checking that a board makes no colorless mana took five seconds.** Where a
  player controls a mana ability that sacrifices or taps another permanent, the
  payment check of debug builds and fuzz games (`reference_outlets`) tries every
  order of their mana abilities. With ten lands that each make mana of any
  color, it visited 165,504 positions to say that {C} can't be paid, and it
  asked at every decision. Three nightly Commander searches reached their time
  limit without a result. `ample::could_pay` in
  `vellum_rules/src/reference/outlets/ample.rs` now refuses a cost first if
  unlimited mana of the kinds the board makes could not pay it. Guard:
  `the_reference_refuses_a_kind_of_mana_the_board_never_makes` in
  `vellum_rules_tests/tests/all/outlet_payment/manual.rs`, whose board is past
  the search's limit. A fuzz game that is still being played after 220 seconds
  now fails its search with its seed (`vellum_test_files::overlong`), whatever
  the cause.

- **Tokens that one effect creates did not enter together when they were of
  several kinds, or for several players.** "Each player creates a Food token"
  and "for each token, create a copy of it" put one player's or one original's
  tokens onto the battlefield at a time, so "whenever one or more tokens enter"
  triggered once for each of them, and an effect that adds a token added one
  each time (CR 608.2f, CR 614.5). `create_for` in
  `vellum_rules/src/zones/tokens/together.rs` now makes them all first and moves
  them as one batch. Guard: `FOOD_FOR_EACH_PLAYER` in
  `vellum_cards/src/library/multiplayer/entering.rs` and
  `copies_of_two_kinds_are_one_event` in the rules tests' `entrants.rs`.

- A "one or more tokens enter" ability that carried its tokens split each stack
  of identical tokens while the effect that created them was still under way.
  That effect then found one token in the slot it had filled, so "those tokens
  gain haste" would have missed the rest, and a stack of thousands needed more
  slots than a game has. The ability now carries the stack whole, and notes its
  size as it leaves. Guard:
  `each_ability_copies_every_token_of_a_stack_that_has_died` and
  `a_huge_stack_is_copied_whole` in the rules tests' `entrants.rs`.

- **A discard of two cards put the first onto the battlefield before the second
  was chosen.** When an opponent's Mind Rot had a player discard two copies of
  Wilt-Leaf Liege, the first was already on the battlefield while its owner
  picked the second, so the two did not enter together. `discard_cards` in
  `vellum_rules/src/actions/discard.rs` moves each card as it is picked, which
  nothing could tell from one move while a discard only led to a graveyard or
  exile. In a game with a card that a discard may put onto the battlefield, it
  now takes every pick first and moves the cards as one batch. Guard:
  `DISCARDED_BY_OPPONENT` in `vellum_cards/src/library/replaced_moves.rs`, whose
  scenario looks at the battlefield between the two picks.

- A creature with "when this creature enters, if you cast it, ..." did nothing
  if it was destroyed while that trigger was on the stack (`Iridescent Tiger`
  added no mana). The condition is asked again as the trigger resolves, and
  `Condition::Cast` read it from the permanent, which was gone. The permanent's
  last known information (CR 608.2h) now records whether it was cast. "If you
  cast it from your hand" (`Condition::CastFrom`) still asks the permanent
  alone; no implemented card asks it in a trigger whose effect works without its
  source. Guard: `CAST_AND_GONE` in
  `engine/crates/vellum_cards/src/library/references.rs`, which XMage and Forge
  play too.

- "You may mill cards equal to the number of lands you control" was offered to a
  player whose library held fewer cards, and a yes milled what there was. CR
  701.17b says they can't choose that. `interpret/may.rs` in `vellum_rules`
  listed `Effect::Mill` among the effects it asks about without a test. Guard:
  `MAY_MILL` in `engine/crates/vellum_cards/src/library/library_acts.rs`.

- **Two creatures that can block any number of creatures counted as blocking an
  attacker that only one may block.** The search for the most blocking
  requirements a declaration can obey asked whether each kind of such a blocker
  had an attacker left, not whether each creature had one. It could therefore
  count a declaration that nobody can make, and a creature that can't block
  alone could be offered with no legal way to finish. `each_blocks` in
  `vellum_rules/src/combat/requirements/blocks/search.rs` now gives each blocker
  an attacker of its own to count. Guard:
  `creatures_that_block_if_able_match_the_enumerating_reference` in
  `vellum_rules_tests/tests/all/combat/requirements.rs`, whose boards mix these
  creatures and compare every declaration with a full enumeration.

- **In a game with several opponents, a gift always went to the next player.**
  Casting Into the Flood Maw or Scrapshooter with the gift promised never asked
  which opponent gets it, though the cost is "you may choose an opponent" (CR
  702.174a). `recipient` in `vellum_rules/src/casting/gift.rs` took the next
  opponent in turn order. The caster now chooses in a casting step of its own,
  `CastStep::Gift`, before modes and targets. Guard: `GIFT_CHOICE` and
  `GIFT_PERMANENT_CHOICE` in
  `vellum_cards/src/library/multiplayer/choosing_together.rs`. The `two-player`
  check can't find this: the code did not name the other player of two, it
  picked one of several without asking.

- **Valiant counted the wrong targets after its creature changed controller.**
  Seedglaive Mentor triggered for a player whose Traitorous Instinct had already
  targeted it that turn, and did not trigger for a player who got it back after
  another player had targeted it. The first time was recorded on the object and
  the ability, as "Activate only once each turn" is, so it said nothing of whose
  spell it was. Its ruling asks whether the creature has "been the target of a
  spell or ability you control this turn". A permanent now remembers each player
  whose spell or ability targeted it (`Memo::TargetedBy`), whoever controlled it
  then. Guard: the last two scenarios of `VALIANT` in
  `vellum_cards/src/library/first_time.rs`.

- **"Return a creature to its owner's hand. If you do" was false for a commander
  put into the command zone.** Temur Sabertooth did not gain indestructible, and
  Mistbreath Elder did not grow. `put_instruction` in
  `vellum_rules/src/zones/mod.rs` said an instruction was done only if a card
  reached the zone it names, but CR 118.12 asks whether the player started to do
  it, "regardless of what events actually occurred". It now says so of any
  object it had to move. Guard: `SABERTOOTH_COMMANDER` in
  `vellum_cards/src/library/multiplayer/choosing_together.rs`.

- **Bandit's Talent had one opponent discard before the next one chose.** "Each
  opponent discards two cards unless they discard a nonland card" asked and
  discarded for one player at a time, but all of them choose in turn order and
  then "the actions happen simultaneously" (CR 101.4). Only a sacrifice
  collected every choice first. `Run::for_each_player_unless` in
  `vellum_rules/src/interpret/run.rs` now does it for both costs, and for the
  cards that a player who declines discards. Guard: `BANDITS_TALENT_CHOICES` in
  `vellum_cards/src/library/multiplayer/choosing_together.rs`. An "unless" cost
  of another kind is still paid by one player at a time, and nothing checks
  that.

- **Valley Flamecaller asked for the owner of a Lizard that had left, not its
  last controller.** Damage from a creature that its opponent owned, destroyed
  while its enters ability was on the stack, was not increased. The filter reads
  a source that has left from its last-known information (CR 608.2h), but no row
  of it was kept, because no fact of the game said that a card asks. A
  replacement of damage from only some sources now sets
  `Capability::ReadsSourceStats` in
  `vellum_kernel/src/table/capability/face.rs`. Guard: `DEPARTED_SOURCE` in
  `vellum_cards/src/library/damage_and_life.rs`.

- **"Unless they sacrifice a nonland permanent or discard a card" offered a
  permanent that can't be sacrificed.** The pick listed every nonland permanent
  the player controls, so one that an effect says can't be sacrificed (CR 101.2)
  looked like a way to avoid the loss of life. `choose_either` in
  `vellum_rules/src/casting/payment/either.rs` now asks
  `rule_change::sacrificable`, as every other sacrifice of a player's choice
  does. Guard: the three instructions with this choice share that one function.
  No test covers it, because the one implemented card that says so protects
  tokens only in its controller's own end step.

- **"No maximum hand size" won over a later effect that sets one.** A player
  with Reliquary Tower whose opponent then got an effect that sets their maximum
  hand size kept every card, because `maximum_hand` returned as soon as it found
  "no maximum hand size". Both now apply in timestamp order (CR 613.11,
  `adjusted_hand` in `vellum_rules/src/continuous/rule_change/player.rs`).
  Guard: `the_latest_of_no_maximum_and_a_set_size_applies` in
  `vellum_rules_tests/tests/all/hand_size.rs`, both ways round.

- **Damage that two creatures dealt at once made one ability trigger twice.**
  Allies at Last has two creatures deal damage to one creature, and that
  creature's "Whenever this creature is dealt damage" triggered once for each of
  them. It triggers once for each time damage is dealt to it, however many
  sources deal it at once (CR 603.2c). Combat damage already kept a total for
  each recipient, but an instruction with several sources offered each source's
  part to the triggers as an event of its own. Those parts are now added up and
  offered once (`AtOnce` in `vellum_rules/src/stack/trigger/damage.rs`). Guard:
  `DEALT_AT_ONCE` in `vellum_cards/src/library/exempted.rs`, which XMage and
  Forge play too. No type stops a new instruction with several sources from
  dealing its damage without `AtOnce`.

- **An ability borrowed from another card could be used twice in a turn.** Two
  creature cards in a graveyard each lent Necrotic Ooze an ability with
  "Activate only once each turn". The use was remembered by the ability's place
  in the list of borrowed abilities, so when a card left the graveyard the use
  moved to another card's ability. It is now remembered by the card that lends
  the ability and by which of its abilities it is (`State::used_this_turn` in
  `vellum_kernel/src/abilities/uses.rs`). Guard:
  `a_use_stays_with_its_donor_as_others_come_and_go` in
  `vellum_rules_tests/tests/all/lent_by_permanents.rs`. Rules code asks
  `State::mark_limited_use`, but no type yet stops it from calling
  `AbilityKey::of` for a borrowed ability.

- **A creature that deals damage to each other creature damaged only one.**
  Nibelheim Aflame's "It deals damage equal to its power to each other creature"
  killed one creature and left the rest unharmed. `Effect::DealDamageFrom` was
  written for one creature biting another, so `deal_from` took the first
  permanent among its recipients and ignored the others, although its definition
  may name a group. It now deals the amount to each of them
  (`vellum_rules/src/interpret/fight.rs`). Guard: `EACH_OTHER_CREATURE` in
  `vellum_cards/src/library/second_halves.rs`, and the card's generated
  scenarios, which XMage and Forge play too. No type yet tells a set of
  permanents that holds one from a set that may hold several.

- **"You may forage" offered a Food that can't be sacrificed.** The effect
  listed every Food its player controls, while a cost that sacrifices one leaves
  out a permanent whose own text says "can't be sacrificed" (CR 101.2). Such a
  Food made the way look payable. `forage_objects` in
  `vellum_rules/src/casting/payment/optional/forage.rs` now lists the objects
  for both the effect and the prompt that shows them, and leaves those Foods
  out. Guard: the one list, so that the prompt can't show a Food the effect
  won't take. No scenario covers it, because no implemented card makes a Food
  that can't be sacrificed.

- **Crawling Barrens lost the creature types it already had.** Its definition
  set the creature type Elemental, which removes every other one. The card says
  "It's still a land", and such an effect keeps "all the object's prior card
  types, supertypes, and subtypes" (CR 205.1b), so the type is now added. Guard:
  the renderer no longer writes "It's still a land" for a land that sets a
  creature type without being an artifact (`animate` in
  `vellum_card_text/src/render/modify/animated.rs`), so such a definition fails
  the comparison with its Oracle text, and a generated scenario makes each land
  a Coward before it is animated again (`retyped` in
  `vellum_cards/src/derive/witness/effects/temporary.rs`). XMage has the same
  bug.

- **A noncreature card that died as a copy of a creature was no creature.**
  "When this dies, if it was a creature, return it to the battlefield" was asked
  again as the ability resolved, of the card in the graveyard. A Mirage Mirror
  that died as a copy of Enduring Courage is an artifact card there, so it
  stayed. "If it was a [card type]" of what an ability triggered on now reads
  the permanent as it last existed (CR 608.2h). Guard: "an artifact that died as
  a copy of the creature returns as an enchantment" in
  `vellum_cards/src/library/exiled_and_returned.rs`. Found by review of new
  code: no type yet tells a condition about the card from one about the
  permanent.

- **A stack of tokens counted "plus N damage" once.** The damage that an ability
  counts as it prevents it was scaled to the whole stack before the other
  replacements applied, so with The Mindskinner "that much damage plus 2" added
  2 to the damage of five tokens and not to each. What was prevented is now
  scaled as it is noted (`Prevented::of_tokens`). Guard:
  `damage_milled_for_and_added_to_counts_each_token_of_a_stack` in
  `vellum_rules_tests/tests/all/combat/stacks.rs`.

- **A stack of tokens got counters once for each of them.** When three alike
  tokens attacked as one token stack in the `Large` layout, "whenever a creature
  you control deals combat damage, put that many +1/+1 counters on it" triggered
  three times and each copy put its counters on the whole stack, so every token
  got three times its share. The copies now resolve once for the whole stack
  (`resolve_for_each_dealer` in `vellum_rules/src/stack/batch/members.rs`).
  Guard: `each_token_of_a_stack_grows_by_the_damage_it_dealt` in
  `vellum_rules_tests/tests/all/own_costs.rs`. Only counters put on the source
  of the damage are resolved this way: no type yet stops another effect on "that
  creature" from acting on the whole stack once for each token.

- **A mana ability could take the counters that the rest of a cost needed.** An
  activation such as Iron Spider, Stark Upgrade's "{2}, Remove two +1/+1
  counters from among artifacts you control" paid its counters first and its
  mana after, and was offered where one artifact's counters could pay either but
  not both. No implemented card reached this until Ramos, Dragon Engine, an
  artifact that removes five +1/+1 counters for ten mana. Such a cost now pays
  its mana first, as one that sacrifices a chosen permanent does, and a payment
  plan is refused when it leaves too few counters (`ChosenRemoval::Counters` in
  `vellum_rules/src/casting/activation_payment.rs`, `takes_counters` in
  `mana_payment.rs` for a spell). Guard: the two
  `mana_that_spends_the_counters_leaves_none` tests in
  `vellum_rules_tests/tests/all/own_costs.rs`. No type makes a new kind of cost
  say which mana abilities could take what it needs.

- **A player could not tap more creatures than a crew or saddle cost needed.**
  With crew 1, the payment ended with the first creature tapped, although the
  cost is "Tap any number of other untapped creatures you control with total
  power N or greater" (CR 702.122a). It made no difference until a card counted
  the creatures: Luxurious Locomotive could never make more than one Treasure.
  Once the power is met, the player may now tap more creatures or stop
  (`may_tap_more` in `vellum_rules/src/casting/parts/crew.rs`). The engine asks
  only in a game with a card that reads which creatures crewed or saddled a
  permanent. Guard: scenarios in `vellum_cards/src/library/mounted.rs`, which
  XMage and Forge play too. No type shows that a cost paid with the least a
  player may give lost a choice.

- **A permanent that "enters with counters on it if you cast it" entered with
  none.** Nine-Lives Familiar should enter with eight revival counters.
  `Condition::Cast` read only what a permanent remembers of its spell, and the
  permanent is told that after it has arrived, but the counters are decided
  while it is still a spell on the stack (CR 614.12). The condition now also
  holds of a spell on the stack that is no copy (`was_cast` in
  `vellum_rules/src/interpret/scene/conditions.rs`). No implemented card said
  this yet. Guard: "Nine-Lives Familiar returns with one fewer revival counter"
  in `vellum_cards/src/library/memory.rs`. No type yet tells a condition asked
  of an object as it enters from one asked once it is there.

- **Two abilities that said "This ability triggers only once each turn" shared
  one turn's limit when two permanents granted them to a creature.** The record
  that such an ability had triggered named it by its place among the abilities
  its card grants, not by the card, so the first ability of one card used up the
  limit of the first ability of another, and two permanents that grant the same
  ability gave one trigger instead of two. `Memo::AbilityTriggered` now names
  the card as well, and `claim` in
  `engine/crates/vellum_rules/src/stack/trigger/limits.rs` allows the limit once
  for each effect that grants the ability. Guard:
  `an_ability_another_card_grants_has_its_own_limit` and
  `each_permanent_that_grants_it_grants_two_more` in
  `engine/crates/vellum_rules_tests/tests/all/twice_each_turn.rs`.

- **Pain for All dealt no damage when its creature was destroyed in response.**
  "When this Aura enters, enchanted creature deals damage equal to its power to
  any other target" found no creature as it resolved, because a permanent that
  leaves the battlefield is detached from everything attached to it, and no
  last-known information was kept for it. "If it's no longer in that zone ...
  the effect uses the object's last known information" (CR 608.2h). The
  departing permanent now keeps a row while such an ability waits or is on the
  stack, and the Aura or Equipment remembers which permanent it was
  (`State::departed_host` in `vellum_kernel/src/last_known.rs`). Guard: two
  scenarios in `ANY_OTHER_TARGET` in
  `vellum_cards/src/library/second_halves.rs`, one of which destroys the Aura
  first. Forge has the same bug while the Aura is still on the battlefield
  (`data/oracle-divergences.json`). No type yet makes a reader of
  `Objects::AttachedTo` say what it does once that object has left.

- **A card embalmed with an embalm that another permanent gave it became a copy
  of that permanent.** Cursecloth Wrappings gives a creature card embalm, and
  the token copied the Wrappings. The instruction copies "this card" from the
  card that lists the ability once its source is no permanent, and a granted
  ability is listed on another card. It now copies the card with the ability
  (`this_card` in `vellum_rules/src/zones/tokens.rs`). Guard: "A card that gains
  embalm is embalmed for its own mana cost" in
  `vellum_cards/src/library/given_embalm.rs`, which XMage and Forge play too.

- **"You may sacrifice a permanent" offered one that can't be sacrificed.** The
  player could then choose it, sacrifice nothing and still do what follows "if
  you do". `may_sacrifice` in `vellum_rules/src/casting/payment/optional.rs` and
  `choose_either` in `either.rs` beside it now offer only what
  `rule_change::sacrificable` allows. Guard:
  `an_offered_sacrifice_does_not_offer_it` in
  `vellum_rules_tests/tests/all/cant_be_sacrificed.rs`. No type yet tells a set
  of permanents that was narrowed this way from one that was not.

- **Two Treasures could pay with one of them twice.** Under Mm'menon, the Right
  Hand, a Treasure can be sacrificed for one mana or tapped for restricted {U}.
  The mana planner merged the Treasures into one class for their own ability but
  kept a class for each one's granted ability, and it links two ways of using
  one permanent only when both classes hold the same permanents. A plan could
  tap a Treasure and then sacrifice the same one. A source that makes restricted
  mana is now never merged (`vellum_rules/src/mana/sources.rs`). Guard:
  `a_petal_is_tapped_for_granted_mana_or_sacrificed_and_never_both` in
  `vellum_rules_tests/tests/all/restricted_mana.rs`. No type yet stops two
  classes from sharing some of their permanents without a link.

- **A search bounded by an amount compared with the ability's X instead.**
  "Search your library for a creature card with mana value less than or equal to
  the sacrificed creature's mana value" would have found only cards with mana
  value 0. `Effect::Search` passed the filter the X announced for the ability,
  which has none, though a definition may name an amount there. No implemented
  card said this yet. The search now evaluates the amount its filter reads
  (`compared_with` in `vellum_rules/src/actions/search.rs`), and what the cost
  took is kept for it, since `Operands::names_paid` now looks in filters too.
  Guard: `a_search_reads_an_amount_as_its_bound` in
  `vellum_rules_tests/tests/all/taken_costs.rs`. No type yet tells a filter
  whose reader must evaluate an amount from one that reads X.

- **A "one or more" ability that triggered twice asked for an order in one
  layout and not in the other.** With Traveling Chocobo, the two triggers of
  Valley Questcaller's ability waited apart in `Small` and as one batch in
  `Large`, even in a game whose table has no batches, so the two layouts asked
  different questions. `queue_batched_zone_trigger` now queues each trigger
  through `queue`, as every other trigger is. Guard: "a one or more ability that
  a Bird entering caused triggers twice" in `vellum_cards/src/library/again.rs`,
  which is played in both layouts.

- **A creature spell given haste until end of turn entered without it.** "When
  you next cast a creature spell this turn, it gains haste until end of turn"
  changed nothing, because an effect was started on a spell only when it lasted
  for as long as its player controlled the spell or had no end. An effect on
  what an ability triggered on now starts on the spell for the turn too, and
  goes on with the permanent it becomes (CR 400.7a). Guard: "the next creature
  spell of the turn becomes a creature with haste" in
  `vellum_cards/src/library/again.rs`. An effect until end of turn on a target
  spell still reaches no permanent, and no card file says one.

- **A join timed out when either app was also searching for open games.**
  Hosting, joining and each search bound their own iroh endpoint with the same
  key, and a relay delivers a key's traffic only to the newest one, so a search
  took the traffic of the room or the join. A direct path, as over one Wi-Fi
  network, hid it. One `Endpoints` now keeps one endpoint for each key
  (`vellum_link_iroh/src/endpoints.rs`). Guard: tests that play through a local
  relay with no direct path (`vellum_link_iroh/tests/relay.rs` and
  `vellum_client/tests/all/ffi/relay_play.rs`). Fixed in 66b75cc23e.

- **Prevention for a kind of permanent missed those that arrived later.**
  "Prevent all damage that would be dealt to creatures you control this turn"
  put one shield on each creature its controller had as the effect resolved, so
  one that entered later in the turn was dealt damage. Such an effect changes no
  characteristics, so it applies to objects it did not find at first (CR
  611.2c). It is now one shield whose filter is read as damage would be dealt
  (`ShieldFilter::Permanents` in `vellum_kernel/src/effects/prevention.rs`).
  Guard: "Damage to a creature that arrived after the chapter resolved is
  prevented" in `vellum_cards/src/library/summons.rs`, played by XMage and Forge
  too. No type yet tells an effect that fixes what it affects from one that does
  not.

- **"Your first Human creature spell each turn" never triggered.** Torgal's
  trigger counts the spells its filter accepts, but the engine counts casts only
  in a game with `Capability::TracksSpellCasts`, which nothing set for that kind
  of count. It read 0 and never matched. The capability now comes from a match
  over every `CastNumber`, so a new one must say which count it needs. Guard:
  that match in `vellum_kernel/src/table/capability/facts.rs`, and Torgal's
  scenarios in `vellum_cards/src/library/summons.rs`.

- **Neriv did not double the damage of a creature that had left.** With Neriv,
  Heart of the Storm on the battlefield, a Perilous Myr that entered this turn
  and died dealt 2 damage rather than 4. The `EnteredThisTurn` tracker ends as a
  permanent leaves, and the damage modifiers read a departed source where it is
  now, though CR 608.2h asks for last known information. A row of last-known
  information now keeps whether the permanent entered this turn
  (`KnownFlags::ENTERED_THIS_TURN`), one is recorded for each such departing
  permanent in a game that asks, and `departed` in
  `vellum_rules/src/replacement/damage/modifiers.rs` reads the source from it.
  Guard: `DEPARTED_SOURCE_ENTERED_THIS_TURN` in
  `vellum_cards/src/library/replacement.rs`. No type yet stops another reader
  from asking a departed object for a tracker.

- **A permanent given a stun counter as it entered untapped as if it had none.**
  The untap step only looks for stun counters in a game whose cards can place
  one, and the list of counters an instruction places (`Effect::placed_counter`)
  read the arrival of `Effect::PutOntoBattlefield` alone, not that of a created
  token or a found card. It now reads all of them. Guard: the Magmatic Hellkite
  scenario in `vellum_cards/src/library/this_way.rs`. No type yet ties an
  arrival's counters to that list.

- **"A copy of the exiled card" made no token.** `Effect::CreateCopies` copied
  cards that are not on the battlefield only when they were named as "those", so
  a copy of a card exiled with the object found nothing to copy. It copies
  `Objects::ExiledWithThis` too (`zones/tokens.rs`). Guard: the Mardu
  Siegebreaker scenario in `vellum_cards/src/library/this_way.rs`.

- **A permanent that enters with counters of its own lost the counters the
  effect gave it.** A planeswalker that Season of the Burrow returns "with an
  indestructible counter on it" would have entered with its loyalty and no
  indestructible counter. The entry kept one kind of counter, and the
  replacement effects that give a permanent its own counters (CR 306.5b and CR
  614.1c) wrote over it. Every one of them now adds to the list with
  `Entry::enters_with` (`replacement/event.rs`). Guard: "A planeswalker returns
  with its loyalty and both of the counters it is given" in
  `vellum_cards/src/library/counters_and_shields.rs`.

- **"Copy that spell" copied nothing once the spell was countered.** A cast
  trigger that copies the spell it triggered on, as Alania, Divergent Storm has,
  did nothing if the spell had left the stack before the trigger resolved. The
  copy instruction read a departed spell only for "this spell". It now reads the
  row kept for it (`DepartedSpell`), which also holds the opponent promised a
  gift (CR 608.2h). Guard: "Alania copies a spell that was countered before its
  trigger resolved" in `vellum_cards/src/library/remembered_turn.rs`. The row
  still lacks how often the spell was kicked with multikicker and the cards
  spliced onto it.

- **An emerge cost's reduction paid no cost increase.** The mana value of the
  sacrificed creature came off the emerge cost before "spells cost {2} more to
  cast" was added, so whatever exceeded the printed generic mana was lost. All
  reductions come after all increases, and a minimum comes last (CR 601.2f).
  `reduced_spell_cost` in `vellum_rules/src/continuous/spell_cost.rs` now takes
  the reduction and applies it with the others. Guard:
  `the_reduction_of_an_emerge_cost_also_pays_a_cost_increase` in
  `vellum_rules_tests/tests/all/reducing_costs.rs`.

- **A creature chosen for an emerge cost could also be sacrificed for mana.**
  With "Sacrifice a creature: Add one mana", the chosen creature could pay for
  the spell twice, and a cast that needed both was offered. It must still be
  there to be sacrificed (CR 601.2h). `held` in
  `vellum_rules/src/casting/reduced.rs` now keeps it from every mana ability
  that would sacrifice it. Guard:
  `a_permanent_given_up_for_a_spell_is_not_also_sacrificed_for_mana` in the same
  test file.

- **Counting a sacrifice could make the next count read stale results.** Where a
  static ability reads a count of this turn, writing the first count of a batch
  of moves marked the layers stale, and the count of creatures that died then
  read types and controllers. `note_departures` in
  `vellum_rules/src/replacement/event/left.rs` now reads everything before it
  writes. Guard: the assertion in `State::derived` that no stale result is read,
  in every debug build.

- **The lore counter a Saga gets each turn triggered no "counters are put on"
  ability.** With "Whenever one or more counters are put on a creature you
  control" on the battlefield, a Saga creature got its lore counter as the main
  phase began and nothing triggered. `saga::advance` puts all the counters
  before it matches any chapter, so it sends its events to the sink itself and
  skipped the step that matches other abilities, though a turn-based action puts
  counters like any other (CR 122.6 and CR 715.3c). It now offers them together
  through `Together` (`zones/counters/together.rs`). Guard:
  `the_lore_counter_of_a_precombat_main_phase_is_put_on_the_saga` in
  `vellum_rules_tests/tests/all/counters_put.rs`. No type yet stops a caller of
  `State::add_counters` from pushing its event unmatched.

- **"Copy that spell" made no copy of a spell countered first.** A trigger that
  copies the spell that caused it to trigger read the spell only on the stack,
  so nothing was copied once it had left. An effect uses last known information
  (CR 608.2h). `objects/copy.rs` now reads the row kept for a departed spell,
  and a card with such an effect turns that row on. Guard: "A countered spell is
  still copied by granted storm" in `vellum_cards/src/library/granted_storm.rs`.

- **Choosing which Food to forage with stopped the game.** "You may forage" is a
  payment with a choice of costs, and `Effect::operands` did not report the
  filter inside such a choice, so the question of which Food to sacrifice had no
  filter to name. It also sacrificed a whole stack of identical Food tokens.
  `chosen_for` in `vellum_card/src/effect/operands.rs` now looks inside a choice
  of costs. Guard: the assertion in `Resolution::described_by` that found it,
  and "Foraging with one of two Foods keeps the other" in
  `vellum_cards/src/library/forage.rs`.

- **One object could be counted for two parts of a cost.** A choice of costs was
  checked apart from the cost's other parts. A spell cast with escape whose
  additional cost is to forage needs six cards of the graveyard, and was offered
  with three, so its second part had nothing to exile (CR 601.2h). An ability
  that may sacrifice a permanent as one of its ways to pay was offered counting
  that permanent's mana, then sacrificed it first. And a spell was not offered
  where only a dearer alternative could be paid with its mana.
  `parts_share_enough` in `casting/parts/moving.rs` now counts the alternative's
  parts with the others, `Cost::moves_chosen` looks inside a choice, and
  `whole_cost_payable` tries every alternative. Guard:
  `a_cost_and_a_vault_never_take_the_same_card_or_food_on_150_seeded_boards` in
  `vellum_rules_tests/tests/all/outlet_payment/foragers.rs` compares what is
  offered with a count of what can be paid, and plays every payment.

- **X was announced as if emerge or harmonize reduced nothing.** A player who
  cast Blaze with harmonize and could tap a creature with power 3 was offered
  only the values of X that their lands alone pay, because the choice of X is
  checked before the creature is chosen (CR 601.2b, CR 702.180b).
  `casting::reduced::pays` now lets the choice of X count each object that may
  be chosen. Guard: the rules-library scenario "The X of a card given harmonize
  is announced and reduced".

- **A spell countered in response to its own cast trigger was not copied.**
  "Whenever you cast a spell, copy it" made no copy once the spell had left the
  stack, although the ability uses the spell as it last existed there (CR
  608.2h). Only a spell's own triggers, such as storm, read the kept spell.
  `objects::copy` now reads it for the triggering spell too, and the game's
  table keeps it for every card that copies one. Guard: the rules test
  `a_spell_countered_in_response_to_its_cast_trigger_is_still_copied`.

- **A game with Karakyk Guardian stopped in debug builds as it dealt its first
  damage.** "Hexproof as long as it hasn't dealt damage yet" ends when the
  damage is dealt, so recording the damage marks the computed characteristics
  stale. The record was made after `settle` had refreshed them, and the next
  read found them stale. `combat/damage.rs` now records it first. Guard: the
  debug assertion that no characteristic is read while stale, reached by "a
  trigger on the first damage a permanent deals can target it" in
  `vellum_cards/src/library/standing_conditions.rs`.

- **A restricted target was checked against the wrong thing once things moved.**
  With three or more players, Omega still tapped a permanent that had passed to
  another opponent, because "that opponent" was not recorded when the target was
  chosen (CR 608.2b). A copy of Qutrub Forayer's trigger could not move both
  targets to another graveyard, because the first new target had to share a
  graveyard with the second old one (CR 707.10c). `Target::for_opponent` now
  records the opponent, and only targets already changed bind a later one
  (`casting/targets/restricted.rs`). Guard: a scenario for each case in
  `vellum_cards/src/library/targets_and_piles.rs`.

- **Harnessing The Soul Stone could panic the engine.** Its cost is mana, {T}
  and exiling a creature. The engine offered it counting a mana creature's mana,
  then exiled that creature first and found no way to pay ("a spell offered is
  payable"). Only sacrifice, return-to-hand and craft costs paid their mana
  before moving a chosen permanent (CR 601.2g). `Cost::moves_chosen` in
  `vellum_card/src/cost.rs` now answers that for every such part, exile
  included. Guard: it matches every `CostAction` by name, so a new action must
  say whether it moves a permanent, and "The Soul Stone is harnessed by exiling
  the creature that paid for it" in `vellum_cards/src/library/designations.rs`.

- **A trigger for gaining or losing life could stop a game.** A trigger written
  with the gain of life first and the loss second stopped the game with "a life
  loss trigger counts life lost" once combat damage was dealt. The engine tracks
  life lost only for a game that reads it, and `facts_read_by` in
  `vellum_kernel/src/table/capability/facts.rs` looked only at the first of a
  trigger's events. It now looks at all of them. No guard yet makes a fact about
  a trigger read every event: the Bat triggers of Moonstone Harbinger write the
  loss first.

- **The mana spent on a countered spell read as 0.** A cast trigger that asks
  how much mana was spent on the spell, resolving after that spell was
  countered, read nothing, because `Amount::ManaSpent(Objects::TriggeredOn)`
  totaled only objects still current. The mana spent is last known information
  (CR 608.2h). The row kept for a departed spell (`DepartedSpell` in
  `vellum_kernel/src/last_known.rs`) now holds it. Guard: "The mana spent on a
  countered spell still makes Prompto's Treasure" in
  `vellum_cards/src/library/references.rs`, played by XMage and Forge too. No
  type yet forces each amount read of the triggering spell to say what it reads
  once the spell has left.

- **Some pairs of cards could not be in the same game.** A game with June,
  Bounty Hunter and Secret Tunnel, or with Tiger-Dillo and The Lion-Turtle,
  failed to build. Each pair writes the same rule change on a different
  condition, and the compiler gives two identical constants one address, so both
  got one rule number, which kept one condition. Such a number is now marked and
  each permanent reads its own ability's condition. Guard: a scenario for each
  pair in `june_bounty_hunter.rs` and `tiger_dillo.rs`.

- **Earthbending or airbending could read stale characteristics.** A game with
  Avatar Aang stopped in a debug build as a land was earthbent: the abilities
  that trigger on a bend were looked for before the continuous effects had been
  applied to the changed permanents. `player_acted` now applies them first, for
  every act. Guard: the kernel's "derived read while dirty" assertion, and a
  scenario in `avatar_aang.rs`.

- **A ward trigger on the stack showed the text of another ability.** Targeting
  Sunset Saboteur put its ward trigger on the stack with the words of its attack
  trigger. The session and the client find an ability's printed words by
  counting the paragraphs that say a triggered ability, and
  `is_triggered_ability_paragraph` in `vellum_protocol/src/protocol/outcome.rs`
  knew a keyword only by the "whenever" in its reminder text. "Ward—Discard a
  card." prints none, so it was not counted. A keyword line that lists ward now
  counts, while a paragraph that gives ward to something does not. Guard:
  `counts_paragraphs_as_the_ui_does` in
  `vellum_view/src/protocol/rules_text.rs`.

- **A player could not refuse to discard to ward.** An opponent who targeted
  Sunset Saboteur ("Ward—Discard a card.") was asked "Discard a card." with no
  Decline. Every "unless they discard" was asked as one card discarded in place
  of several, as Thirst for Discovery asks, where refusing still discards. It is
  now asked that way only when the effect is itself a discard, and as a yes or
  no otherwise. Guard: `vellum_cards`' `prompts.rs` fails any scenario that
  offers one card in place of one.

- **"Up to two target cards from a single graveyard" could announce two where no
  graveyard held two.** The number of targets was counted over every graveyard,
  and the restriction applied only as each target was picked, so the second pick
  had no candidate. The count is now the most one graveyard holds, and the first
  pick comes from a graveyard that holds them all. Guard: Qutrub Forayer's
  scenario, with cards in both graveyards. A target restriction that depends on
  the earlier targets has to say how many it allows at the count step
  (`casting/targets/restricted.rs`).

- **"Target permanent that opponent controls" stayed legal after its controller
  became the caster.** The one-per-opponent restriction was applied as targets
  were chosen and not as the ability resolved. It now limits the spec's domain,
  which both steps read. Guard: none for the class; a restriction belongs in the
  domain unless it depends on the other targets.

- **A token copy could not have "equip abilities cost {2} less".** A copy kept
  only the activated and mana abilities its exception gave it, and the card
  table refused a cost rule about the permanent itself, so Firion's card could
  not be played. Both now accept a cost rule. Guard: the rules-library scenario
  of Firion's token.

- **Damage moved to a creature still counted as dealt to a player.** With Great
  Power's "All damage that would be dealt to you is dealt to enchanted creature
  instead" sent a spell's damage to the creature, but "if a player is dealt
  damage this way" on that spell still held, because the damage instruction
  looked at how much was dealt and not at what was dealt it. Guard:
  `a_player_whose_damage_is_redirected_is_not_dealt_damage_this_way` in
  `damage_totals.rs`.

- **One spell's damage to several recipients was several events for one
  creature.** While a creature was dealt damage in place of others, a spell that
  damaged you and that creature triggered "whenever this creature is dealt
  damage" once for each of them. The damage of one time is now replaced before
  any is dealt, and one source's damage to one permanent is added up. Guard:
  `one_sources_damage_to_several_is_dealt_to_the_turtle_as_one_amount`.

- **An Aura's "enchanted creature doesn't untap" did nothing.** A creature
  enchanted with Watery Grasp untapped in its controller's untap step, and the
  Aura was the permanent the rule kept tapped: the untap step asked each
  permanent for the rules its own abilities make and never looked at what is
  attached to it. It now reads an attached permanent's rule as the bans on
  attacking and blocking do (`static_untap_lock`). Guard: "the abilities of a
  permanent stuck in Summoner's Sanctum can't be activated", which passes
  through that untap step.

- **An emblem's "whenever a creature dies" never triggered.** Sephiroth's emblem
  took no life when a creature died. A trigger on a permanent leaving the
  battlefield looks back at the abilities that existed just before the move, and
  that search visited permanents and the cards in other zones but no emblem. It
  now visits the emblems of a game that has one waiting for such a move. Guard:
  the scenario `EMBLEM_AS_IT_TRANSFORMS`, which XMage and Forge also play.

- **A spell was called payable when its payment had no option.** A land with
  "{1}, {T}: Add {G} for each creature you control." beside one creature that
  sacrifices itself for mana could not pay {1}{G}, but casting legality and the
  payment plans said it could: they counted the creature that the land's {1} had
  to sacrifice, and carrying out such a plan made mana that did not exist. Each
  plan of such a board is now run on a copy of the state, and the amount is read
  as the source is activated. `reference_sequences` counted the same way and no
  longer does. Guard: the board in `granted_sacrifice.rs`, compared with
  `reference_sequences`.

- **A permanent with two restricted mana abilities only ever paid with the
  first.** Steelswarm Operator's "{T}: Add {U}{U}. Spend this mana only to
  activate abilities of artifact sources." could not activate anything, because
  a payment looked for one restricted ability on each permanent. Payments now
  take the ability whose restriction accepts them. Guard: Steelswarm Operator's
  rules-library scenario that activates Courier's Capsule.

- **A daybound creature with no abilities still transformed at night.** Day and
  night read daybound from the printed face, so an effect that removed all
  abilities did not stop it. It now asks the layers once any effect can remove
  abilities. Guard: Xu-Ifit's scenario returning a daybound creature at night.

- **Returning a creature with entry changes crashed the game.** Xu-Ifit returned
  a creature card and the engine stopped with "derived read while dirty":
  starting the changes read the new permanent's controller before the layers had
  caught up with its arrival. Guard: the debug assertion that fired, which
  Xu-Ifit's scenario now reaches.

- **A game with Xu-Ifit could not name the Skeleton subtype.** The walk that
  collects the subtypes a game's cards can give read only continuous effects of
  a resolving instruction, not the changes a permanent enters with. Guard:
  Xu-Ifit's scenario, which checks the subtype.

- **Manual payment reached a question with no option.** Paying by hand with
  Gaea's Cradle beside creatures that sacrifice themselves for mana, the player
  was offered the sacrifice while the rest of the cost still needed the Cradle
  to count that creature. Where the counted source also had a price, mana spent
  on the spell at once could be the mana that price needed. Each option's test
  counted the other sources' amounts as they were before the option was taken.
  With a counted amount, an option is now offered only if some sequence of steps
  after it pays the rest, and mana stays in the pool where a later step needs it
  (`engine/crates/vellum_rules/src/mana/manual.rs`). Guard: the generated boards
  in `engine/crates/vellum_rules_tests/tests/all/payment/granted_sacrifice.rs`
  now hold a land with "{1}, {T}: Add {G} for each creature you control."

- **A stack of identical tokens paid only once through a mana ability that taps
  or sacrifices a chosen permanent.** In a game large enough to hold identical
  tokens as one stack, a spell that needed two of the tokens sacrificed to
  Phyrexian Altar was not offered, because the search for a payment takes each
  permanent once and counted the stack as one. The search now runs on a copy of
  the game with enough tokens taken off each stack (`pays_through_outlets` in
  `engine/crates/vellum_rules/src/mana/rich/outlets/several.rs`), at most 16
  from one stack. Guard:
  `a_stack_of_tokens_pays_a_spell_through_two_activations` in
  `engine/crates/vellum_rules_tests/tests/all/mana_stacks.rs`.

- **Listing payment plans took seconds beside Cabal Coffers and two Mystic
  Gates.** With a dozen lands under Urborg, Tomb of Yawgmoth, every land makes
  one of two colors. The fuzzer's reference checks list the plans of several
  costs at every decision, so one shared-deck game took up to 44 minutes, and
  two nightly searches reached their 30-minute limit without a result. For each
  set of priced mana abilities, `rich::plans` tried every choice of lands and
  colors, although nearly all repeat an outcome it already offered. The plain
  path stops at `MOST_PLANS_WEIGHED` payments once it has a plan, and this path
  had no limit. It now applies the same limit to each set of priced abilities,
  as does the look-ahead for a human's payment, which runs the same search.
  Guard: `plans_beside_many_two_color_lands_and_priced_abilities_are_listed` in
  `vellum_rules_tests/tests/all/payment/many_lands.rs` lists plans on a larger
  such board, which took over 40 seconds without the limit and takes under two
  with it. No check fails on a search that is only slow.

- **Conceding during a cast, a combat declaration or a resolution crashed the
  game.** In a game of three to six players, a player conceded while a question
  was open: choosing a target, a blocker, how to divide combat damage, or what
  their resolving spell asked. Their objects left the game, but the question
  still named them. Another player conceding could do the same, by taking the
  last option or by changing which option a recorded answer named. A player who
  left was also still counted among those who had passed, so the stack could
  resolve before everyone passed. Leaving now settles every kind of question
  (`engine/crates/vellum_rules/src/game/leave/question.rs`), and a paused
  resolution starts over and keeps the answers that still mean the same. Guard:
  the `match` there is exhaustive, so a new kind of question must say what
  leaving does to it, and `a_player_leaves_at_each_open_question` in
  `engine/crates/vellum_search/tests/all/commander.rs` has players concede at
  every kind that random Commander games reach.

- **A creature killed by -1/-1 counters forgot its +1/+1 counters.** Skinrender
  put three -1/-1 counters on an Arcbound Ravager with two +1/+1 counters, and
  modular then moved none. State-based actions removed the counters in pairs
  before they collected the creatures that die, so modular, persist and undying
  read the permanent after the removal, against CR 704.8. The pairs now go only
  in a check that moves no permanent. Guard: scenarios for modular, persist and
  undying in `vellum_cards/src/library/keywords/`.

- **The engine refused every deck with a card whose cost it had no code to
  pay.** A game with Llanowar Envoy ("{1}{G}: Add one mana of any color."), Mana
  Confluence ("{T}, Pay 1 life: Add one mana of any color.") or Brittle Effigy
  ("Exile this artifact") could not start: `payable::check` in
  `engine/crates/vellum_kernel/src/payable.rs` knew no mana ability that costs
  life or that mana alone buys without limit, no permanent that exiles itself,
  and no cost that both discards a card and sacrifices a permanent. The payment
  search in `engine/crates/vellum_rules/src/mana/rich/` now plans such mana
  abilities. It never takes more life than the player has, less the life the
  spell or ability still costs (CR 119.4), and it takes life only where other
  sources cannot pay. Guards: the brute-force payer in
  `engine/crates/vellum_rules/src/reference/sequences.rs` reads the same costs,
  and `life_price_mana.rs` in `vellum_rules_tests` compares the two.
  `generated_scenarios_pay_life_mana_exile_and_upkeep_costs` in
  `engine/crates/vellum_cards/src/tests/derive.rs` plays each kind of cost.

- **A player who conceded at their own cleanup discard crashed the game.** In a
  Commander game of four, the active player conceded as they were asked to
  discard down to seven cards. Their hand left the game with them, but the
  question stayed open, so the engine asked for a discard from an empty hand.
  The legend rule's question had the same fault: once the only player with two
  legends of one name left, no group was left to choose from. Leaving now
  settles both questions. Guard: the tests in
  `engine/crates/vellum_rules_tests/tests/all/multiplayer/leave_questions.rs`
  have a player concede at each of them.

- **An ability that triggers only once each turn triggered on every sacrifice.**
  Tolls of War ("Whenever you sacrifice a permanent during your turn, create a
  1/1 white Ally creature token. This ability triggers only once each turn.")
  made an Ally for each fetch land its controller sacrificed in one turn.
  Abilities that trigger on a permanent dying, leaving the battlefield or being
  sacrificed are matched before the permanent moves (CR 603.10a), and
  `look_back` in `engine/crates/vellum_rules/src/stack/trigger/look_back.rs`
  queued them through `enqueue`, which never read the ability's `Limit`.
  `enqueue` now holds every trigger it queues to "triggers only once each turn"
  and "Do this only once each turn" (`within_limit`), so a new caller can't skip
  the limits. Found by a random scenario that Forge played differently. Guard:
  "a second sacrifice in the turn makes no second Ally" in
  `engine/cards/cards_2025_h2/tla/tolls_of_war.rs`.

- **A creature that entered with zero counters triggered "whenever counters are
  put on" abilities.** Nimbus Swimmer cast with X = 0 triggered Enduring
  Scalelord, though no counter was put on anything (CR 122.6).
  `entered_with_counters` in
  `engine/crates/vellum_rules/src/replacement/event/moved_triggers.rs` matched
  one placement for each kind of counter the permanent's replacement effect
  names, whatever the amount, where `counters::add` already ignored a placement
  of zero. It now skips an amount of zero. Found by a random scenario that Forge
  played differently. Guard: "a creature that enters with zero counters does not
  trigger it" in `engine/cards/cards_2015/dtk/enduring_scalelord.rs`.

- **An ability was offered when the permanent its cost taps had to make its
  mana.** With no other land than a second Heap Gate, Heap Gate's Treasure
  ability was offered, and the game crashed paying it: the other Gate can't both
  tap for the {1} and be the untapped Gate the cost taps. The offer check left
  only the ability's source out of the mana payment. It now also keeps back the
  permanents the cost taps, and the choice of them offers only those that leave
  the mana payable. Guard:
  `engine/crates/vellum_cards/tests/taps_beside_mana.rs`.

- **A mana ability that names some colors asked for any of the five.** A
  sacrifice ability that asks its color as it is activated offered white even
  where its text left white out, and choosing it crashed the game. The question
  now offers only the colors the ability names. No printed card in the pool
  reached it: an altered Archaeological Dig in the mutation check did. Guard:
  `a_mana_ability_asks_only_for_the_colors_it_names`.

- **A token sized by an instruction was not counted among what its card
  creates.** The walk of the tokens a card's text creates skipped the
  instruction Shark Typhoon makes its X/X Shark with, so the mutation check left
  that instruction naming the old token when it altered the Shark, and a game
  crashed for want of it. Guard:
  `a_mutant_of_a_sized_token_creates_the_altered_token`.

- **A payment with Phyrexian Altar and Gaea's Cradle could offer no option and
  panic.** A player with one creature could cast Culling Drone ({1}{B}) by
  tapping Gaea's Cradle and then sacrificing the creature, so the spell was
  offered. The payment's options only listed mana abilities of permanents the
  Altar could sacrifice, and sacrificing first left the Cradle with nothing to
  count, so no option remained (`a spell offered is payable`). A permanent whose
  mana amount is counted is now offered too (`mana::floats_first`). Guard: the
  scenario "Gaea's Cradle taps before the Altar takes the creature it counts" in
  `engine/cards/cards_2000/inv/phyrexian_altar.rs`; the `exhaust` pool search
  found it, and no type can stop the class, because the payability check and the
  list of options are computed separately.

- **A Siege's protector was picked for its controller.** With several opponents,
  the first one in turn order became a Siege's protector, both as the Siege
  entered and when its protector had left the game, and its controller was never
  asked. The engine now asks in both places. Guard: the `PROTECTOR_CHOSEN`
  scenarios in `vellum_cards/src/library/multiplayer/leaving.rs` choose an
  opponent who is not first in turn order, with three and four seats.

- **A player leaving a multiplayer game was mishandled in four ways.** Skewer
  the Critics was not offered for its spectacle cost when the opponent who had
  lost life had left. A creature phased out under a departed player never phased
  back in, and that player's own phased-out permanents did not leave with them.
  A creature attacking a battle was removed from combat when the battle's
  protector left, and the protector changed at once. Separately, Commander deck
  validation refused Grist, the Hunger Tide, which is a creature card while it
  is in a deck. The rulings for these cards had been marked untestable as if
  games had two players. Guard: the `rulings` check refuses that reason, and
  `engine/crates/vellum_cards/src/library/multiplayer/` plays the rulings with
  three seats.

- **A few firebending attackers stalled the small game layout.** Mana kept until
  end of combat stored one entry per mana in a list of four in `Small`, so two
  creatures with firebending 4 moved every such game to the slower `Large`
  layout, and a lockstep run of the two layouts stopped. An entry now holds how
  much mana of its color it marks, and
  `kept_mana_of_one_color_fits_the_small_layout` holds it there.

- **A modal ability offered a mode it had no target for.** A mode that targets
  "another" permanent was judged legal when the ability's own source was the
  only candidate, so choosing it left a target prompt with no answers. The check
  of which modes are legal did not pass the ability's source on to the candidate
  count, which therefore ignored "another". It now does, the source is a
  parameter every caller of `legal_modes` has to give, and Appa's generated
  scenarios reach the position.

- **Four crashes that only a fuzzed game reached.** Debug builds stopped on an
  assertion, and release builds would have read a stale or missing value.
  Casting Disruptor Flute beside any card with its own cost reduction read the
  filter of the Flute's battlefield rule before a name was chosen. An expend
  trigger was matched against stale layer results when a static ability read a
  tally that the payment changed. Offering a conditional ability of Shard
  Phoenix from a shared graveyard asked for the controller of a card that has
  none. Combat damage to a player asked whether the player's life could change
  just after noting the damage made the layer results stale. Each needed two or
  three unrelated cards in one game, so no card's own scenarios showed it. The
  guard is the kernel's debug assertions under the seeded fuzz searches, which
  found all four, plus a scenario for each in the card files of Disruptor Flute,
  Bark-Knuckle Boxer and Screaming Nemesis and in
  `engine/crates/vellum_cards/tests/shared_zones.rs`.

- **Two cards misplayed with more than one opponent.** In a Commander game,
  Villainous Wrath made the targeted opponent lose life for the creatures of
  every opponent, and Bloodghast had haste only while the life totals of all
  opponents together were 10 or less. Each card was written as though a game had
  two players, which `AGENTS.md` then said, and its entry in
  `data/card-text-allowlist.json` excused the difference from Oracle with that
  claim. The two-player scenarios could not show it. Now the check of rendered
  card text refuses an entry whose note relies on two players, a static
  ability's condition refuses the summed life of several opponents and reads the
  lowest instead (`Amount::Fewest`), and three-seat scenarios in
  `engine/crates/vellum_cards/src/library/multiplayer.rs` play both cards. The
  word comparison behind that check also counted "your opponents" and "an
  opponent" as the same word, so either card would have passed with no entry
  once an oracle had confirmed it in a two-player game. It now tells them apart,
  and no entry can allow a card to name every opponent where Oracle names one.
  The `rulings` check refuses a ruling skipped as untestable because games have
  two players or no commander.

- **A shortcut proposal ran without asking a player who could only pass.** The
  session answered "Accept" for them, as if answering a proposal were a
  priority, so a loop could end the game with nothing shown to the player it
  killed. Every other human is now asked. The session test
  `a_human_who_could_only_pass_is_asked_before_the_loop_runs` proposes the
  Acererak and Aluren loop against a human with nothing to cast; no type says
  which seats a proposal must wait for.

- **A modal double-faced permanent ignored an instruction to transform it.** The
  engine turned over only cards with one mana cost, whose back face is always
  reached by transforming. The rule excludes only a permanent that no
  double-faced card represents, and Miles Morales has a mana cost on each face
  and an ability that transforms him. Both kinds of double-faced card now
  transform. The scenario "Miles transforms and keeps his counter" in
  `engine/cards/cards_2025_h2/spm/miles_morales.rs` plays it in Vellum and in
  the oracles.

- **A land that chooses a type and may cost life asked about the life first.**
  Multiversal Passage says "choose a basic land type. Then you may pay 2 life",
  but playing a land always asked for its life before anything else. A land with
  no other cost to enter is now asked for its value first. The card's scenarios
  play that order in Vellum, XMage and Forge.

- **An instruction to transform a modal double-faced card did nothing.** Gwen
  Stacy's "Transform Gwen Stacy" resolved and left her front face up. The engine
  transformed only cards whose two faces are printed as transforming, but the
  rules let every double-faced card transform (CR 701.27a). It now asks whether
  the card is double-faced. The rules scenario "Gwen Stacy's card is played on a
  later turn, after she transformed" checks the size of her back face. Fixed in
  02a79b2d69.

- **Showing a player's mana pool read the rules in force in games where no card
  keeps unspent mana.** A debug build stopped with "rules read while dirty" when
  a view was built just after a permanent moved. The function that says what
  happens to unspent mana now returns early unless a card in the game keeps or
  replaces that mana. The view test
  `a_commander_cast_twice_that_dealt_damage_shows_its_tax_and_damage` builds a
  view in that state.

- **A permanent that enters with counters "if it was cast" for a certain cost
  entered without them.** The condition was read of the permanent, which
  remembers what its spell paid only after it has entered. It is now read of how
  the permanent is entering. The rules test
  `x_counts_as_zero_in_the_returned_creatures_mana_value` casts such a creature.

- **A game with Secret Identity crashed when its creature became a Citizen.**
  The card table gives a number to each creature type that a card of the game
  has or can give. It read the types that a spell's one effect gives, and never
  those that a mode of a modal spell gives, so the game panicked with "no card
  of the game names the subtype Citizen". `CardDef::given_subtypes` now reads
  every effect of an ability, modes included, through `Ability::data_effects`,
  the walk that the other queries of a definition use. A rules-library scenario
  casts the spell in a game with no other Citizen.

- **A creature that gets a bonus for each tapped permanent kept its old size
  when one was tapped.** The engine recomputes characteristics only when
  something that a static ability reads has changed. It looked for "tapped" and
  for counters in the permanents an ability affects and in its "as long as", but
  not in the amounts it adds. It now looks there too. The rules test
  `an_amount_that_counts_tapped_permanents_changes_as_one_taps` taps and untaps
  a land that such an amount counts.

- **A card in a hand or graveyard whose power counts permanents counted a stack
  of identical tokens as one.** Large games keep identical tokens in one record
  with a count. The reading for cards off the battlefield counted the records.
  Every amount over permanents there now goes through one function that finds
  the permanents, and multiplies by the count. The rules test
  `a_power_off_the_battlefield_counts_each_token_of_a_stack` reads such a card
  in a library.

- **An ability waiting for a chosen creature to die this turn could not fire.**
  The delayed trigger store checked the source leaving and earthbent lands, but
  ignored the object a spell had chosen. The death check now compares the stored
  object with the permanent just before it leaves. A Fatal Fissure scenario
  kills a different creature first and checks that only the chosen creature's
  death lets the player earthbend.

- **A creature card in a graveyard could be cast when an effect gave it
  flashback.** Flashback allows only a cast whose spell is an instant or
  sorcery. The rules that cast the card asked that, but the list of cards
  castable from a graveyard asked only whether flashback was granted, and a card
  on that list with no permission of its own was offered as a plain cast. Both
  now ask `keywords::flashback::granted`. The test
  `only_instants_and_sorceries_of_its_controller_have_it_in_their_turn` checks a
  creature card beside an instant card.

- **Enduring Scalelord triggered only once when one spell put +1/+1 counters on
  several creatures.** Its ruling says that it triggers once for each of those
  creatures. A "whenever one or more counters are put on a creature" trigger was
  matched once against everything an instruction did, so it stopped at the first
  creature. `match_batched_counters` in
  `engine/crates/vellum_rules/src/stack/trigger/counters.rs` now triggers once
  for each permanent (CR 603.2c), with the number of counters put on that
  permanent as the amount. An existing rules test had asserted the wrong count,
  so the guard is a scenario the oracles also play, "Enduring Scalelord triggers
  once for each creature a spell puts counters on" in
  `engine/crates/vellum_cards/src/library/counters_of.rs`.

- **A spell that costs less for some targets could not be cast when the player
  could pay only the lower cost, and could be aimed at a target whose cost they
  could not pay.** The check of the total cost came before any target was
  chosen, at full price, and the check of each target only looked at targets
  that raise the cost. Where a rule can lower the cost, the engine now offers
  the spell if some target leaves it payable, and offers only those targets. The
  rules library casts Swampsnare Trap with two Swamps beside a creature with
  flying and one without.

- **Path to Redemption, sacrificed for its own ability, exiled nothing.** "Exile
  enchanted creature" read what the Aura was attached to where it was, and an
  Aura sacrificed as a cost is in the graveyard, attached to nothing. The engine
  now keeps the last known information of a source whose ability on the stack
  names what it was attached to, and reads the attachment from it (CR 608.2h).
  The guard is the rules scenario "An Aura sacrificed for its ability exiles the
  creature it was on", which XMage and Forge also play.

- **Slimefoot's controller gained only one life when Deafening Clarion killed
  Slimefoot and a Saproling together.** The engine could forget Slimefoot's
  granted lifelink and ignored it once Slimefoot left the battlefield. Damage
  now uses the source's last known keywords and controller. A rules scenario
  checks that the controller ends at 22 life and the opponent at 19 after the
  trigger resolves.
  [Fix](https://github.com/thurn/vellum/commit/5506d4cdf2fe4f885db8f1f37264e10c593a3505).

- **Two copies of The One Ring with one burden counter each cost only one life
  when one phased in beside the other.** The legend rule put one Ring into the
  graveyard while its upkeep trigger was waiting. Reading counters did not cause
  the engine to save the source, and the snapshot omitted counters stored in the
  table. The engine now saves a source's counters for waiting and stacked
  abilities that read them. A rules scenario checks that the controller goes
  from 20 life to 19 and then to 18. Kernel tests check that both field and
  table counts survive zone and layout changes.
  [Fix](https://github.com/thurn/vellum/commit/2b543e85f37ed0aabed54731abf465c71dd59a8a).

- **A spell offered with several mana of any one color could fail during
  payment.** The solver grouped the source with ones whose colors could be
  chosen separately for each mana. It now plans one color for the entire
  activation. The tests in `mutation::coverage::mana` pay a blue spell, rule out
  a blue and black spell, and check the mana left after tapping or sacrificing
  the source.

- **Transforming a permanent that granted a mana ability could stop the game.**
  The engine looked up the grant on the front face even when the back face
  supplied it. The table of grants now numbers abilities across the card's
  faces. The test `a_transformed_granter_supplies_its_back_face_mana_ability`
  casts a spell using a grant found only on the back face.

- **A spell was offered even though every creature had protection from it.**
  With Absolute Law on the battlefield and Painter's Servant naming red, the
  engine could offer a spell such as Unsummon and then find no targets after it
  moved to the stack. The cast check used the chosen face's copiable values and
  skipped effects that change spells on the stack. Target restrictions now read
  the spell's chosen face with those effects applied. The integration test
  `protection_from_a_color_added_on_the_stack_prevents_casting` checks the casts
  offered before and after Painter's Servant makes the spell red.

- **A `{Q}` mana ability untapping the only tapped creature was accepted as
  paying an additional cost requiring a tapped creature.** When casting a spell
  with `CostAction::ReturnToHand` filtered to tapped creatures (such as
  Spider-Man, Web-Slinger with web-slinging `{W}`), `plans_accepting` in
  `engine/crates/vellum_rules/src/mana/solver.rs` skipped the `accept` check
  whenever `paying.tap_cost` was `None` and the plan sacrificed no source
  (`sources.sacrificed(p) == 0`). A rich plan that paid `{W}` with Pili-Pala
  (`{2}, {Q}: Add one mana of any color`) untapped the only tapped creature and
  was then accepted, leaving `Decision::is_empty()` at `CastStep::Objects`.
  `RichActivation` now tracks `untaps`, `Sources::untaps` checks whether a rich
  sequence activates an untap mana ability, and `plans_accepting` runs `accept`
  (and avoids `by_outcome` shortcutting) when a plan untaps a permanent. Guard:
  the scenario
  `untapping the only tapped creature for {W} cannot pay web-slinging` in
  `engine/cards/cards_2025_h2/spm/spider_man_web_slinger.rs`.

- **`sacrifice::instruction` read derived battlefield state while dirty.** When
  `Effect::Sacrifice` ran inside `for_each_player` (such as Living End
  sacrificing each player's creatures in turn order), the first player's
  sacrifice moved permanents and left the layer cache dirty. On the next
  player's iteration, `sacrifice::instruction` in
  `engine/crates/vellum_rules/src/actions/sacrifice.rs` called
  `run.permanents(objects)` before refreshing layers, hitting
  `debug_assert!(!self.flags.derived_dirty, "derived read while dirty")` in
  `State::permanents_with_derived`. `sacrifice::instruction` now calls
  `layers::refresh` before `run.permanents(objects)`, matching
  `keep_by_type_instruction` and `Run::remember`. Guard: the `Living End`
  scenario with a continuous-effect creature on the battlefield in
  `engine/cards/cards_2006/tsp/living_end.rs` (plus the shrinking fuzz pool seed
  `3104048624` in `shrink::pool_games_keep_the_invariants`).

- **A tapping self-sacrifice mana ability of a different kind and amount beside
  a `{T}` mana ability was undercounted by `Funds` and `rich::pays`.** When a
  permanent had both a `{T}` mana ability (such as one granted by Cryptolith
  Rite) and a tapping self-sacrifice mana ability of different kinds and amount
  (such as `{T}, Sacrifice this creature: Add {W}{W}`), `capacity`
  conservatively recorded the smaller amount in `Funds::units`, but
  `Funds::gather` in `engine/crates/vellum_rules/src/mana/pool.rs` did not set
  `amounts = true`, and `rich::pays` in
  `engine/crates/vellum_rules/src/mana/rich/mod.rs` only added a `Split` for
  `other.is_alternative()`. Both now check tapping twin classes with different
  kinds and amounts. Guard:
  `granted_tap_and_self_sacrifice_agree_with_reference_sequences` in
  `engine/crates/vellum_rules_tests/tests/all/payment/granted_sacrifice.rs`
  verifies 300 generated boards mixing granted `{T}` mana with tapping and
  non-tapping self-sacrifice abilities against `reference_sequences` on both the
  plain and priced-source paths.

- **Venerated Rotpriest triggered for a creature card targeted in a graveyard.**
  When a spell targeted both a creature permanent on the battlefield and a
  creature card in its controller's graveyard (such as Soul Transfer choosing
  both modes), `MatchedEvent::Targeted` in
  `engine/crates/vellum_rules/src/stack/trigger/fires.rs` checked
  `Filter::Types(Types::CREATURE)` and `Filter::Whose(Players::You)` without
  requiring the targeted object to be on the battlefield. Because
  `Filter::Whose` falls back to the card's owner in non-battlefield zones, the
  graveyard card matched "a creature you control" and triggered Rotpriest a
  second time. `MatchedEvent::Targeted` now requires
  `s.object(object.slot).zone() == Zone::Battlefield` (CR 109.2). Guard: the
  Venerated Rotpriest scenario targeting both a battlefield creature and a
  graveyard creature card with Soul Transfer asserts a single trigger on the
  stack and one poison counter.

- **The payment reference reported a false failure when one creature made mana
  twice.** An Eldrazi Spawn could tap for mana granted by Cryptolith Rite, then
  sacrifice itself for colorless mana. The reference treated the two abilities
  as alternatives. The sequence reference now checks the combined activation,
  and the regression casts Lightning Greaves using only the Spawn, both with and
  without a card that changes mana production in the deck.

- **One Powerstone could appear to pay for two mana.** In a game with a priced
  mana ability, `Sources::of` could add the Powerstone to both the restricted
  mana classes and the sequence search. Each entry represented the same tap
  ability. `SourceScan::classify` now chooses between sequences and classes for
  each permanent. Only the classes variant of `Production` can supply a
  `RestrictedSlot` to the restricted mana queue. The regression
  `a_restricted_source_is_counted_once_in_sequence_payments` checks that the
  engine recognizes an affordable cost and produces no plan for a cost above
  what the permanent can produce.

- **A manual payment could spend mana from the pool on nothing.** When a manual
  payment option added mana that paid no part of what was left of the cost,
  `manual_step` in `engine/crates/vellum_rules/src/mana/manual.rs` still took
  one unit of it from the pool and then let `pay_unit` leave the cost unchanged.
  When none of an ability's mana types can pay, `activated_kind` falls back to
  the first type. The outlet solver also tries sources whose mana pays nothing,
  but it checks whether it can spend that mana separately. Rule 106.4 lets
  unspent mana stay in the pool. Guard: `manual_step` checks `helps` before
  spending and asserts that `pay_unit` paid. `manual_payment_keeps_unspent_mana`
  checks the pool, the cost left to pay and the mana spent after a tap, a
  self-sacrifice or a Treasure token, with and without an outlet in the deck.
  `reference_outlet_outcome` checks final pools and permanent states against
  legal reference payment sequences across all 200 seeded outlet boards and the
  Treasure token and untap tests.
  [Fix](https://github.com/thurn/vellum/commit/61c59e80e73ae5352e2b8b33abf713167a2c6665).

- **Timetwister gave the nonactive player seven cards after the active player
  won with Jace, Wielder of Mysteries.** The draw loop stopped the winning
  player's remaining draws, but `drawing::instruction` still moved to the next
  player. The instruction now stops when a player's draws end the game. Jace's
  Timetwister scenario checks that the active player wins and the nonactive
  player's hand stays empty in both slot layouts.

- **Dress Down let a manifested Exalted Angel turn face up for four mana.** The
  engine offered the printed morph cost even when the creature would lose morph
  face up. It now applies continuous effects to the face-up permanent in a copy
  of the game state when abilities could be lost. Two Abhorrent Oculus scenarios
  check that four Plains cannot pay for morph and six still pay for manifest.
  The face-down rules tests also check that a land keeps morph, a creature loses
  disguise and paying for manifest gives no counter for a lost megamorph
  ability.
  [Fix](https://github.com/thurn/vellum/commit/d494225d06f8d6509289cf8aacabd8088b2bc6c7).

- **A permanent with both a `{T}` mana ability and a non-tapping self-sacrifice
  mana ability could only use one of them.** With Cryptolith Rite ("Creatures
  you control have '{T}: Add one mana of any color.'") and an Eldrazi Spawn
  ("Sacrifice this creature: Add {C}."), a 2-mana spell was not offered even
  though the player can tap the Spawn for a colored mana and then sacrifice it
  for `{C}`. `Sources::of` in `mana/sources.rs` and `Funds::of` in
  `mana/pool.rs` treated every self-sacrificing mana ability beside a `{T}` mana
  ability as a mutually exclusive twin, which is right when the sacrifice also
  requires `{T}` (as Svyelunite Temple does) but wrong when it does not.
  `sacrifice_alternative` now records whether the sacrifice ability requires
  `{T}` (`SacrificeAlternative::taps`): only tapping sacrifice abilities carry
  `CLASS_SHARED_TAP` and form twins, while non-tapping ones add an independent
  `CLASS_CONSUMED` class (at `CONSUMED_RANK`, so payment taps first and
  sacrifices second) and `manual::list` counts the `{T}` class as used when
  checking whether sacrificing first keeps the rest payable. Guards:
  `a_creature_under_rite_taps_and_sacrifices_itself_for_two_mana` and
  `"Outlet Rite"` in `OTHERS` on the 200 seeded boards of
  `vellum_rules_tests/tests/all/outlet_payment.rs`.

- **A payment by itself tapped and untapped a permanent without end.** With
  Cryptolith Rite, a creature with "{2}, {Q}: Add one mana of any color" (as
  Pili-Pala), another creature and a sacrifice outlet such as Ashnod's Altar,
  casting a 3-mana spell under the Greedy payment profile overflowed the stack.
  No plan pays a cost that needs an outlet, so the payment takes step options,
  each of which keeps the rest payable, and Greedy takes the first. The Rite
  lets the Pili-Pala tap for one mana and its own ability untaps it for one more
  at a price of two, so tap, untap, tap was always first, the same position came
  round again, and the outlet was never reached. A lone option taken without a
  stop could loop the same way, and so could a payment while a spell resolves.
  Every such step now goes through `mana_payment::taken_alone`, which never
  takes a {Q} ability: each other step taps a permanent, sacrifices one or
  removes a counter, so a run of steps taken without asking must end, and where
  only {Q} steps are left the payer is asked. Guard: `taken_alone` is the one
  place both payments pick an option by themselves, and
  `a_payment_by_itself_never_untaps_a_permanent_for_mana` in
  `vellum_rules_tests/tests/all/outlet_payment.rs`.

- **A manual payment picked a color the payment could not use, then had no
  option.** With Krark-Clan Ironworks ("Sacrifice an artifact: Add {C}{C}"), two
  Lotus Petals and Mana Reflection, paying {2}{U} by hand could end at a
  decision with no options (`debug_assert!(!d.is_empty())` in `engine.rs`).
  Reflection changes a Petal's mana, so the Petal is offered as one
  `Opt::Activate` rather than one option per color, and it is offered when some
  color it makes keeps the rest payable. `manual_step` in `mana/manual.rs` then
  added the first color that paid toward the cost, so with {1}{U} left it made
  white for the generic part. The doubled white floated unspent and nothing was
  left to make blue. It now picks, through `activated_kind`, the first color
  after which the rest stays payable, tried on a copy of the state, which is the
  test the option was offered under. Guard:
  `a_manual_activation_adds_the_color_that_keeps_the_rest_payable` in
  `outlet_payment.rs`. Both bugs were found by adding a Cryptolith Rite-shaped
  card to the seeded outlet boards, which also found a third that is not fixed
  yet: a permanent that taps for a granted mana ability and has its own
  "Sacrifice this: Add {C}" (Eldrazi Spawn under Cryptolith Rite) is one source
  the solver uses for one ability or the other (a twin class in
  `mana/sources.rs`), so a 2-mana spell it and the Rite could pay is not
  offered.

- **A self-sacrificing source could not pay the price of a permanent an outlet
  had tapped.** With Springleaf Drum, an untapped creature with "{2}, {Q}: Add
  one mana of any color" (as Pili-Pala), a tapped Eldrazi Spawn and {C} in the
  pool, the payability check (`mana::payable` and `Funds::pays_for`) called
  {W}{W} unpayable, though the brute-force reference found the payment: the Drum
  taps the creature for {W}, the Spawn makes {C}, and the two {C} pay the {2} as
  the creature untaps for a second {W}. The search over outlets
  (`mana/rich/outlets/prices.rs`) puts one of the player's other sources into
  its pool to pay such a price, but `tap_for_price` skipped every source whose
  ability sacrifices it (a Spawn, a Treasure, a Lotus Petal). It now takes them,
  and counts them as gone rather than tapped. Guards:
  `an_outlet_taps_a_permanent_that_then_untaps_for_its_own_price` in
  `vellum_rules_tests/tests/all/outlet_prices.rs`, and the seeded boards of
  `outlet_payment.rs`, which found it once they had more outlets, a self-tapping
  artifact outlet, charge counters and a mana-doubling effect. Those boards also
  showed that the test's walk over every answer to a payment never ended where
  the rules allow a mana-neutral loop (an outlet taps the {Q} creature, which
  untaps for the mana it cost). The walk now skips a position it has already
  passed through (`State::canonical_hash`), and fails with the board when a
  payment asks more questions than any could, rather than overflowing the stack.

- **A land that taps itself and another Gate reached a decision with no
  options.** In a `card ingest --measure` run of 250 drafts, every card that
  reached the oracle step was rejected because `vellum_scenario dump` panicked
  at `debug_assert!(!d.is_empty())` in `engine.rs`. Heap Gate's third ability
  costs "{1}, {T}, Tap an untapped Gate you control", and Heap Gate is itself a
  Gate. The legality checks (`ability_payable` in `casting/legal/activation.rs`
  and `parts_payable` in `casting/cost_choice.rs`) counted Heap Gate as the
  untapped Gate, because it is untapped until its own {T} is paid. So the
  ability was offered with no other Gate on the battlefield. The parts are paid
  in printed order, so {T} tapped Heap Gate first and the choice of a Gate to
  tap had no candidates. CR 118.3 says "a permanent that's already tapped can't
  be tapped to pay a cost", so the source can't pay both parts.
  `parts::beside_source` now reads a chosen tap part as "another" whenever the
  same cost taps its source, as `mana/outlet.rs` already did for mana abilities.
  Guards: the scenario "Heap Gate alone can't tap itself twice for a Treasure"
  in `cards_2022_h1/clb/heap_gate.rs`, and the generated scenario that activates
  the ability with another Gate. The panic hid every oracle result because the
  dump generated scenarios for every card in the build, including drafts the
  oracle run did not name. A dump that names cards now generates only theirs
  (`derive::of_card`), and the ingest oracle and UI steps split a crashing run
  in halves. No type can express "the source is already spent by another part",
  so the empty-decision assertion and generated scenarios remain the guard.

- **Four-player Commander games failed the attack reference check under
  Propaganda.** Starting single-player Commander with Fair deal on in a debug
  build stopped the session after minutes: `assert_sound` panicked with "attack
  candidate disagrees with enumerating reference". Propaganda taxes attacks on
  its controller only (CR 802.3a). The enumerating reference in
  `reference/combat.rs` priced every attacker at the first defending player's
  cost, so with one creature already paying to attack P1 it called a second
  creature unaffordable, though that creature could attack P2 for free. The
  engine was right in that position, but `combat/attack_cost.rs` also priced
  creatures already attacking at the dearest player's cost, and new attackers at
  the dearest cost when every player charged one. So it refused a creature that
  two Plains could pay for to attack the opponent with one Propaganda, while
  another opponent had two. Now both sides price each attack by the player it
  attacks: declared attackers at their own target's cost, and new attackers at
  the cheapest target's cost (the reference tries every way of splitting them
  among the players). Guards: two four-seat scenarios in
  `cards_1997/tmp/propaganda.rs`, and seeded four-player games of the Commander
  test-bed decks in `vellum_cards/tests/commander_decks.rs` (seed 246 runs by
  default, and `commander_rollouts_keep_the_references` runs any number). Only
  two-player games had played against the reference before. The rollouts are the
  guard for this class of bug: any multiplayer difference between the engine and
  a reference shows up within a few hundred games.

- **A stack of new tokens in a reused slot broke the stacked-token invariant.**
  In the same Commander rollouts, a Palace Jailer exiled a Human token "until an
  opponent becomes the monarch". The token ceased to exist and its pool slot was
  freed, but the delayed return kept its `ObjectRef` to that incarnation. Later,
  Adeline made a stack of Human tokens in that slot, and the kernel invariant
  reported "a stacked token is named by another object or target". The invariant
  matched delayed triggers and stack targets by slot alone, though every use of
  those references checks the incarnation (`State::current`), and
  `cease_to_exist` documents that they go stale. The invariant now counts only
  those that name the current incarnation. Guard: `individual_token_references`
  yields `ObjectRef` values for carried objects, delayed triggers and targets.
  `State::current_slots` checks each incarnation before the invariant sees a
  slot. The tests `a_stale_target_does_not_name_a_stack_made_in_its_slot` and
  `a_stale_delayed_trigger_does_not_name_a_stack_made_in_its_slot` in
  `vellum_kernel/src/stacks/tests.rs` cover slot reuse, as does seed 31 of the
  Commander rollouts. The other things the invariant forbids (attachments,
  combat, memos) name slots that are live by construction.

- **A stale `carried_objects` row broke the stacked-token invariant.** In
  four-seat Commander fuzzing, a delayed trigger carrying multiple objects kept
  an `ObjectRef` in `State::carried_objects` after one carried token ceased to
  exist and its pool slot was freed. When a new stack of tokens reused that
  slot, `check_stacks` inserted `row.object.slot` without checking
  `self.is_current(row.object)`, even though `carried_group` already checked the
  incarnation. Guard: `carried_group` and `check_stacks` now both use
  `State::current_slots`. The test
  `a_stale_carried_object_does_not_name_a_stack_made_in_its_slot` in
  `vellum_kernel/src/stacks/tests.rs` checks that the group keeps the surviving
  token and the invariant accepts the new stack.

- **Host game failed in the installed app after a fix that claimed to repair
  it.** This is a client and process bug, kept here because the class it belongs
  to can hide any feature, rules included. On 2026-12-18, Host game and Join
  failed in the shipped `Vellum.app` with "the session refused a command:
  disconnected", on a build that already held commit `066858eed8` ("feat:
  connect Host, Join and Rejoin to iroh"), and the multiplayer epic had closed
  with every acceptance item holding. The client builds its session (`Live`) in
  two places. `client/crates/vellum_client/src/app/run.rs` is the standalone
  `vellum` binary's, which tests, autoplay and `just mp-pair` use.
  `src/app/feeds.rs` is the library's, which the desktop and phone hosts load
  through `vellum_client_new`. The review session that filed the fix searched
  for `Live::new(`, got both files back, read only `run.rs`, and called it "the
  app's session factory". The fix's acceptance named that code ("`run.rs` builds
  `Live` with `hosting_with`") and tests, not Host game working in an installed
  build. The worker met it exactly. Every multiplayer test built `Live` itself,
  and the session that verified the epic had no network and pressed Host game
  nowhere. Prevention: `run.rs` and `feeds.rs` are to build `Live` through one
  shared function, so they differ only in arguments, each with a comment. A test
  is to start the client as the installed app does and press every action on the
  Start screen and the pages it opens, failing on any refused command. Both
  guards are tickets of their own and had not landed when this entry was
  written. For the process, the `ignite` skill and `docs/ignite.md` now ask that
  a ticket about the shipped app state its acceptance as what a player sees, and
  that verifying an epic that ships a player-facing feature exercise it in a
  client built as the installed app is built.

- **The installed app could not host, join or rejoin.** In `Vellum.app`, Host
  game, Join and Rejoin all failed with "the session refused a command"
  (`disconnected`). The app built its `Live` session in `app/feeds.rs`, a second
  place from the standalone binary's `app/run.rs`, and only `run.rs` had been
  given `hosting_with` and `joining_as`, so `OpenRoom`, `Join` and `Rejoin`
  found no endpoint or guest to use. An earlier fix connected only `run.rs`.
  Prevention: `multiplayer::connect` (and `connect_iroh`) is the one function
  that connects a `Live` to multiplayer, and both places call it. The test
  `client/crates/vellum_client/tests/all/connect.rs` opens a room and joins it
  on apps built through that function.

- **Abilities that work everywhere skipped the command zone.** After the command
  zone got a bit in `ZoneSet`, `ZoneSet::ALL` (built as "every bit below
  `Nowhere`") and `ZoneSet::iter` (a hand-written list of six zones) still left
  it out. So an ability made with `Ability::everywhere`, such as a
  characteristic-defining ability, did not work in the command zone (CR 113.6a),
  and the `Zone::Command` arm of the trigger code's `away` could never run. Each
  of the three places kept its own idea of which zones a set holds. Prevention:
  `ZoneSet::HELD` is now the one list. Each zone's bit is its position there,
  and `ALL` and `iter` are built from it. `bit` matches every `Zone` variant, so
  a new zone does not compile until it is put in the list or given no bit, and a
  compile-time assertion checks that the list fits the byte. The tests in
  `engine/crates/vellum_card/tests/zone_set.rs` check `ALL` and `iter`.

- **Doomsday with five or fewer cards left crashed the search.** A
  `just deckbench` run on `legacy-doomsday` aborted with "an answer among the
  objects" in `pick_prepared` when the agent cast its second Doomsday with five
  cards in its library and one in its graveyard. With no more cards than it
  finds, Doomsday's search (`search::cards_instruction`) took them all without
  asking, and also without looking at the library, so its caster did not know
  the cards it was then asked to order. The ordering question offers one answer
  per group of identical cards, decided by the cards' real identities. The
  search samples games from its player's view and deals unknown cards anew, and
  a sampled game that dealt two of those slots the same card offered one answer
  fewer than the real question, whose answer it was given. A search of a library
  now looks at its hidden cards (CR 701.23a) before it takes them all.
  Prevention: a debug assertion in `arrange_in_place` that a player orders only
  cards they know, which every scenario and test game checks for every card, and
  `doomsday_that_finds_every_card_unasked_orders_cards_its_caster_knows` in
  `vellum_search/tests/all/doomsday.rs`, which checks that sampled games ask the
  same question.

- **A shortcut proposal could wait forever on a seat handed to the agent.** A
  human seat handed to the agent after a proposal was made, before it was asked
  to answer, was still asked, and nothing answered for it. A proposer handed to
  the agent who then withdrew the proposal got back a human priority that no
  human was to answer. The session now answers for a handed seat when its turn
  to answer comes, and a handed proposer's priority goes back to the agent.
  Prevention:
  `a_seat_handed_to_the_agent_while_a_proposal_waits_is_answered_for` in the
  session's shortcut tests; no type stops a waiting state from naming a seat
  whose player changed.

- **The payability check said {U}{U} was unpayable for a player with two Plains,
  a tapped Pili-Pala and Phyrexian Altar, and a fuzz game failed with "the
  payability prefilter disagrees with the outlet reference".** The lands pay
  Pili-Pala's "{2}, {Q}: Add one mana of any color" for {U}, and the Altar then
  sacrifices Pili-Pala for a second {U}. The engine's search over outlets (mana
  abilities that sacrifice or tap a chosen permanent) lets a permanent activate
  its own priced mana ability before an outlet sacrifices it, but it paid the
  price only from mana already in its pool, and it counts the lands and other
  sources only once the outlets are done. A creature with "{2}, {T}: Add one
  mana of any color" had the same gap. The search now taps one of the other
  sources into its pool while such a price is larger than the pool, the step it
  already took for a {Q} ability after an outlet tapped the permanent.
  Prevention: `a_sacrificed_permanent_pays_its_own_price_from_the_other_sources`
  and `a_sacrificed_creature_pays_its_tap_ability_price_from_the_other_sources`
  compare the check with the outlet reference on this board. The seeded boards
  of `outlet_payments_agree_with_the_reference_on_200_seeded_boards` now include
  both creatures ("{2}, {T}" and "{2}, {Q}: Add one mana of any color") and tap
  one permanent in four, so they reach this class (a priced or {Q} mana ability
  beside an outlet, on a tapped or untapped permanent) on every seed.

- **A player with Springleaf Drum, an untapped Pili-Pala and two Forests was not
  offered a {W}{W} spell.** The Drum can tap Pili-Pala for white mana, and then
  Pili-Pala's "{2}, {Q}: Add one mana of any color" can untap it for the second
  white, which the payment carries out: the Drum is one step and the {Q} is in
  the plan. The engine's search over outlets (mana abilities that tap or
  sacrifice a chosen permanent) left every permanent an outlet tapped out of the
  remaining sources, so it never counted the {Q} ability. The search now
  activates a {Q} ability of a permanent an outlet tapped, and taps the other
  sources into its pool to pay that ability's price. This takes back half of the
  limitation recorded in the entry "A fuzz game reported the payability check
  disagreeing with the outlet reference for {W/U}{W/U}": the reference for
  outlets now lets a permanent an outlet tapped untap with {Q}, then uses it no
  further, as the payment does. It still leaves out the other order, {Q} first
  and then the outlet tapping the permanent, which no payment makes. Prevention:
  the scenario "The Drum taps Pili-Pala, which untaps for more mana" in
  Springleaf Drum's card file, which the outlet reference checks at every step,
  and `an_untap_ability_is_paid_only_by_a_tapped_permanent`.

- **A tapped creature that Agatha's Soul Cauldron lent a {Q} mana ability could
  not pay for a spell.** A fuzz game had a tapped Courser of Kruphix with
  Pili-Pala's "{2}, {Q}: Add one mana of any color", lent by the Cauldron, and
  eight untapped lands. The payability check said {B} was unpayable, though two
  lands pay the {2} and the {Q} untaps the Courser. `can_untap` asked only the
  printed face whether it had a {Q} mana ability, so a lent or granted one was
  never read. It now also reads the abilities lent or granted to the permanent,
  as `abilities_if` does for the other rare kinds of mana ability.
  `a_lent_untap_mana_ability_pays_for_a_tapped_borrower` checks the reference
  and the prefilter. The class (a rare mana ability found only on the printed
  face) is already covered by the invariant check that compares the prefilter
  with the sequence reference over random games, which found this.

- **A fuzz game reported the payability check disagreeing with the outlet
  reference for {W/U}{W/U}.** The reference was wrong, not the engine. It let a
  mana ability with the untap symbol {Q} (Pili-Pala's) activate on a permanent
  that was untapped, which CR 107.6 forbids, so it found a payment that no play
  makes (Springleaf Drum tapping Pili-Pala, then Pili-Pala untapping itself).
  The reference for outlets now pays {Q} only with a tapped permanent. The
  payability check still misses two legal payments that tap and untap one
  permanent in a single payment, since it reads each permanent once as it stood
  when the payment began; the reference leaves those out too.
  `an_untap_ability_is_paid_only_by_a_tapped_permanent` checks the reference,
  the prefilter and the cached funds on the same board.

- **The search panicked on an empty blight choice after Phyrexian Altar paid for
  Bogslither's Embrace.** Embrace's additional cost is "blight 1 or pay {3}".
  The engine offered blight because the caster controlled a creature, and then
  the mana planner sacrificed that creature to Phyrexian Altar, so no creature
  was left to put the counter on. `CostPart::requires_permanent` did not look
  inside a choice of costs or count a blight, and the planner never learned
  which alternative was chosen. Now `requires_permanent` covers chosen
  battlefield parts and the alternatives of a choice of costs. The planner,
  manual payment and outlet checks are given the chosen alternative and keep its
  parts payable. Casting legality checks the cheapest alternative whose parts
  can be paid. Prevention: the two Phyrexian Altar scenarios in
  `engine/crates/vellum_cards/src/library/actions/blight.rs`, and
  `a_blight_is_not_offered_when_its_mana_sacrifices_the_creature` in
  `engine/crates/vellum_rules_tests/tests/all/blight.rs` for the same stall with
  an Eldrazi Spawn's mana, found by `fuzz:shrink/4460557031705752+100`.

- **Casting a spell with conspire could leave the player with no second creature
  to tap.** The engine counted a creature both as a mana source and as one of
  the two creatures needed for conspire. It now checks that enough creatures
  stay untapped after paying mana, both when offering the spell and when
  choosing a payment. `conspire_cannot_tap_the_same_creature_for_mana` checks
  that the spell needs a separate source to pay for it with conspire when only
  two creatures qualify.

- **Casting Thought Monitor could panic when Krark-Clan Ironworks sacrificed
  itself for mana.** The engine counted artifacts again after the sacrifice, so
  affinity reduced the cost by one less than when the player started paying. The
  engine now keeps the cost locked through mana abilities. The
  `casting::AFFINITY` scenario checks that the Ironworks and three Islands pay
  exactly {4}{U} with two artifacts initially in play.
  [Fix](https://github.com/thurn/vellum/commit/3530e125f96118951071be1eb02884e828cada92).

- **Sacrificing one token from a stack for mana could stop a session.** The
  engine gave that token a new slot, but the script first heard of it when it
  tapped. The kernel now requires an event sink for every split. It reports both
  slots and the number of tokens split off so the script can show them before
  the tap. A kernel test checks both references and counts. Two session replays
  cover mana added to a pool and mana spent on an ability.

- **A session game slowed down without bound once a dozen mana floated.** A
  card-shape fuzz game ran for over 40 minutes without finishing. Its player had
  floated over a dozen mana of five kinds and had priority with Illusionary
  Mask's {X} ability. Each such payment offered around 2,000 plans that differ
  in which floating mana they spend. The solver's pass that drops plans that tap
  sources only to leave mana floating compared every pair in full, which took
  half a second per payment. The view's payment preview then paid every plan of
  every value of X on its own copy of the game. The pass now screens each pair
  by tap counts and floating amounts computed once per plan. The preview takes
  the default plan for a value of X, the only payment the UI reads. Prevention:
  `each_value_of_x_is_paid_by_its_default_plan_alone` in
  `engine/crates/vellum_session_tests/tests/preview.rs`, the replay test
  `the_game_that_floated_mana_for_illusionary_mask_replays` in `fuzz.rs`, and
  the session fuzz harness, which now logs every case's seed and fails a game
  that passes the engine's budget of turns or decisions per turn.

- **A game stopped at cleanup could show expired effects or panic.** The session
  could draw the board after the last pass or discard, before the next engine
  call refreshed the layer results. Cleanup now refreshes them when effects
  expire. `the_shared_game_stopped_at_cleanup_replays` replays the 419 choices
  that led to this stop and draws the board for both seats.
  [Fix](https://github.com/thurn/vellum/commit/ed9dbd4e244cf7bd541cb2cd59fdd62ca7ecdcbf).

- **A debug game could panic when two creatures transformed as night fell.**
  After the first transformation, coverage read the next creature's granted
  abilities while the layer results were stale. The engine now records the
  abilities of all matching permanents before it transforms any of them.
  `night_transforms_both_daybound_creatures` checks both back faces in a game
  whose deck includes a card that grants abilities.
  [Fix](https://github.com/thurn/vellum/commit/ed9dbd4e244cf7bd541cb2cd59fdd62ca7ecdcbf).

- **The mana look-ahead cached its payability answers in a `HashMap` and a
  `HashSet`.** The engine crates must not use randomly seeded hashing, so that a
  game replays the same way from its seed. The caches in `mana/rich/mod.rs`
  (`PaysMemo` and `Searched`) are now a `BTreeMap` and a `BTreeSet`, keyed by
  the extras' activation counts as a `Vec<u8>`. Prevention:
  `the_engine_crates_use_no_banned_types` in
  `engine/crates/vellum_rules_tests/tests/all/banned.rs`, which caught it on the
  release train.

- **A fuzz game stopped after a player cast Urza, Lord High Artificer with
  Simian Spirit Guide in hand.** Lion Sash had tapped to attack, so Urza could
  not tap it for blue mana. The player could still exile the Guide for red mana.
  The reference for outlets (mana abilities that tap or sacrifice a chosen
  permanent) counted only floating mana and permanents.
  [Commit `08405af3cc`](https://github.com/thurn/vellum/commit/08405af3ccf269f4e8e84c182f90fcb728061ded)
  made both exhaustive payment searches count each eligible card in hand once
  before trying abilities on the battlefield.
  `outlet_payments_count_hand_mana_once_even_with_a_tapped_artifact` checks the
  reference, the payability prefilter and the cached funds with the artifact
  tapped and untapped.

- **Drawing cards with the top of the library revealed could panic.** An earlier
  draw changed the player's hand size and invalidated continuous effects that
  depend on it. `reveal_top` then read rules before the engine recomputed those
  effects. The draw loop now recomputes the effects before each `reveal_top`.
  `the_game_that_drew_with_stale_layers_replays` replays the failing game and
  exercises the assertion in `rules_for` that catches reads of stale rules in
  debug builds.
  [Fix](https://github.com/thurn/vellum/commit/a0e0d411b153a072025bef5ec8d99487efb31635).

- **A Damping Sphere did not shrink a Temple's restricted mana in the cached
  funds.** Eldrazi Temple's {C}{C} for colorless Eldrazi spells was counted at
  its printed amount, so Kozilek's Command looked payable with a Forest and a
  Temple while P1 controlled a Damping Sphere (which makes the Temple's two mana
  one {C}). `Funds::pays_restricted_with` now leaves the answer to the rich
  path, which applies mana changes, when one affects a restricted source. The
  guard is `a_damping_sphere_cuts_the_temples_restricted_mana` in
  `payment_references`. This fix first landed in 619fb9992e and was silently
  reverted by a commit from a stale working tree; the landing refusal for
  changes that undo recent commits now guards against that.

- **Sacrificing a creature for mana could make its power-up ability impossible
  to pay for.** The engine recalculated the cost after the sacrifice, when it
  could no longer see that the creature had entered this turn.
  [Commit `ca7836badb`](https://github.com/thurn/vellum/commit/ca7836badb5081bd6a4a842d8dd34ef66df90b52)
  keeps the cost determined before activating mana abilities.
  `sacrificing_the_source_for_mana_keeps_the_power_up_discount` checks that two
  lands and the sacrifice pay for the ability and that it resolves.

- **Armasaur Guide's attack trigger put its counter on a different copy when
  slots were renumbered.** The engine offered one of two identical Balduvian
  Bears as a target, keeping the one with the lowest slot number. When the slots
  were reversed, the other copy got the counter and the blocker decision showed
  their toughness in the opposite order. When the engine collapses
  interchangeable permanents, it now keeps the one that entered the battlefield
  first. `exhaust::every_scenario` compares the blocker decision across slot
  orders.

- **A release train waited almost two hours for checks that no longer existed,
  and said nothing.** On 2026-12-16 train 2 generation 3 waited from 3:08 AM to
  4:56 AM Pacific although every listed check had passed. The hub requires as
  train witnesses the checks that each landing in the train displaced, and later
  commits in the same train had renamed or deleted eleven of them.
  `require_train_witnesses` turned each into a missing entry that was never
  reported and had no platform, so every round ended waiting with no log line
  and no report. Fixed: a witness that its family's complete local listing
  (every entry keyed, nothing scoped or partial) leaves out is dropped from the
  obligation, logged, and recorded in the train evidence as `dropped_witnesses`.
  A family whose listing failed still holds the train, but each waiting train
  round now logs what it waits for, and a missing listing that the verifier does
  not run is reported once when a second round still waits on it. The guards are
  `a_witness_a_complete_listing_no_longer_names_is_dropped_but_a_failed_listing_still_waits`
  and the tests in `ignite_daemon`'s `tip/tests/train_witnesses.rs`, added in
  f9dbb40c1.

- **A `Small` game could offer a spell that the `Large` game it widens to finds
  unpayable.** With more restricted mana sources than a `Small` payment holds
  (three Caverns of Souls), the payability check answered "may be payable" so
  that the payment would widen the game. The AI chose such a spell, the widened
  game listed fewer options and `apply` panicked with "choice out of range". A
  check that answers without computing now notes it (`mana::approximate`), and
  `decision` returns `Full` in a `Small` game, so the game widens before it
  offers the decision. `engine/crates/vellum_cards/tests/widened_decisions.rs`
  pins it with Eldrazi Obligator beside two Caverns of Souls, three Eldrazi
  Temples and two Ancient Tombs: it checks that `Small` offers the candidates
  the widened `Large` offers, or stalls, with the Caverns naming Eldrazi and
  naming another type.

- **The bound on what a player can pay ignored extra mana of a source the plain
  funds already counted.** Under Yavimaya, Cradle of Growth the plain funds
  count Ancient Tomb as one mana, and its priced {C}{C} ability was skipped, so
  a cost of four looked beyond reach and the spell was hidden (a debug build
  panicked on the assertion that re-checks the bound). The bound now adds what
  such a source makes beyond its one counted unit. A scenario in `ancient_tomb`
  casts a four-mana spell that only the Tomb's two mana can pay for.

- **The smart stops asked how to pay a payment whose taps the table had already
  marked.** After a player tapped Haunted Fengraf for {C}, casting Chart a
  Course with five Islands marked one Island beforehand. The cast then stopped
  at a "Pay {1}{U}." prompt, because the session asked about any payment made
  while mana was floating. Casting Hogaak, Arisen Necropolis, which no mana can
  pay for, marked the only two creatures that could convoke it, then asked the
  player to tap them. The session now spends floated mana first, as Arena's Auto
  Pay does, choosing the plain plan that leaves the least mana in the pool. It
  also taps the convoke creatures itself when every creature that can convoke
  must be tapped. Prevention: `auto_pay` in `vellum_session_tests` replays both
  reported games and asserts that each cast taps the permanents it marked with
  no payment prompt. No type ties the cast preview, which answers every payment
  with the engine's first plan, to the session's own answers, so a new payment
  that the session asks about can still disagree with the preview.

- **A player could choose an untap cost on an untapped mana source.** A second
  mana ability could put that permanent on the list of sources available at
  priority. The engine then offered any ability with a mana price when the
  permanent could tap. The tap and untap paths now check their respective cost
  symbols. A test in `untap_costs` checks the choices on a permanent with both
  abilities before and after it taps.

- **A player could be asked what a noncreature token attacked or offered a
  battle when the effect specified a player or their planeswalker.** The engine
  asked before removing noncreatures from combat and filtered planeswalkers
  alone by defender. It now asks only for attackers and offers battles only for
  unrestricted attacks against their protectors. `token_arrival` covers a land
  copy with a planeswalker in play, and `multiplayer::combat` checks the choices
  for tokens attacking different opponents.

- **A spell could omit payable values of X above 62.** When the fixed list of
  choices filled, the engine returned it without checking the next value. It now
  returns `Full` when the choices outgrow the list. A test in `divide` checks
  that the same casting decision offers 256 after widening to `Large`.

- **A card could declare a strive increase that also worked in hand.** The load
  check excluded the battlefield but allowed other zones alongside the stack. It
  now requires the stack alone. A test in `strive` checks battlefield,
  mixed-zone and stack-only definitions.

- **A creature gained first strike when Archetype of Courage left even though
  Coordinated Assault had resolved while the creature could not gain it.** The
  layers removed first strike each time they ran, but the engine had stored the
  grant for the rest of the turn. The engine now checks which keywords each
  permanent can gain as the spell resolves and stores only those grants. The
  Archetype of Courage combat scenario checks that the blocker keeps its power
  bonus and dies before it can strike. The tests in
  `vellum_rules_tests/tests/all/keyword_loss.rs` also check that one spell can
  give different keywords to different creatures.
  [Fix](https://github.com/thurn/vellum/commit/63ada05bfb71d975388e84123499ea267b610be5).

- **A player could not cast Repeal when the only target had mana value two.**
  Priority checked targets only at X = 0. With a zero-mana target as well, the
  player could choose X = 1 and reach an empty target decision. Priority and the
  X decision now check all required targets and payment for the same X. The
  casting tests in `vellum_rules_tests/tests/all/stat_filters.rs` cover gaps in
  the legal values, casting restrictions, free casts, large values and a target
  whose mana value changes before resolution.
  [Fixing commit](https://github.com/thurn/vellum/commit/361f91f8559393ceca508e24635720487b6a6894).

- **Starting a combat band from a stacked token panicked with "a band has an
  attack target".** In `vellum_rules/src/combat/mod.rs`, the
  `Opt::Attack { slot, band: Some(first) }` arm called
  `stacks::peel_one_if_stacked(s, slot)` without updating `first` when
  `slot == first`. When a stacked token in `Large` (such as multiple Wolves of
  the Hunt tokens from Master of the Hunt) started a new band, peeling moved the
  attacking token into a new slot while `first` still pointed at the remaining
  unattacking stack. `banding::attack` then saw `first != attacker.slot()`,
  treated the creature as joining an existing band, and panicked reading
  `attack_target()` on the unattacking stack. The arm now records
  `let starting = slot == first` before peeling and passes the peeled slot as
  `first` when `starting` is true. Prevention:
  `stacked_tokens_starting_and_joining_a_band_preserve_the_attack_target` in
  `vellum_rules_tests/tests/all/combat/attack_cost.rs` and the `combat` family
  in `shared_games_of_every_family`.

- **Casting a convoke spell in a game with a target-priced tax could produce an
  empty target decision.** In `fuzz_games_keep_the_invariants`, Player 1 cast
  Stoke the Flames using three lands and a red creature for convoke in a game
  whose libraries included Icefall Regent. Because `targets::costs::priced` was
  true, `targets::costs::affordable` filtered every target through
  `mana::payable_without_outlets`, which ignores convoke, delve, Phyrexian life
  and mana outlets, and ran even when the target did not increase the spell's
  cost. All targets were dropped and `debug_assert!(!d.is_empty())` fired.
  `affordable` now keeps any target with `raise <= 0` and checks increased costs
  through `Payability::covers`. Prevention: the non-empty decision invariant in
  `fuzz_games_keep_the_invariants`.

- **Starting an emerge cast with a priced self-sacrificing mana artifact led to
  an empty decision.** In a shrinking fuzz game, Player 1 began casting
  Crabomination for its emerge from artifact cost with Chromatic Star on the
  battlefield, and the emerge sacrifice choice (`casting::reduced::decision`)
  returned no candidates, hitting `debug_assert!(!d.is_empty())` in
  `vellum_rules/src/engine.rs`. When checking whether an emerge or harmonize
  cast was payable (`casting::legal::reduced_cost::refused`), the fallback path
  for games with priced, rich, or restricted mana (`pays_fallback`) did not
  exclude the candidate permanent (`kept`), so it counted Chromatic Star's
  priced mana ability (`{1}, {T}, Sacrifice: Add one mana of any color`) as able
  to pay for the spell even though Star also had to stay on the battlefield to
  be sacrificed for emerge. Once the spell was on the stack, `reduced::choices`
  excluded `kept` and found no payable candidate. `reduced_cost::refused` now
  checks reduced-cost payability through `Funds::pays_for` with `kept` excluded
  (and threads `kept` into `whole_cost_payable` and `PermanentCost` as well).
  Prevention:
  `a_priced_self_sacrificing_mana_artifact_is_not_spent_on_its_own_emerge` in
  `vellum_rules_tests/tests/all/sacrifice_costs.rs`, alongside the non-empty
  decision invariant in `fuzz_games_keep_the_invariants`.

- **An attack trigger used zero for its source's power if the source died before
  the trigger resolved.** The game kept source snapshots for target filters that
  read power, but omitted effects that read their source's power or toughness
  directly. Those amounts now use the same snapshot capability. Jacked Rabbit's
  last-known-power scenario checks that destroying it in response to its attack
  trigger still produces three tokens.

- **Waterbend could be offered with too little mana.** The payment check counted
  an artifact with a priced mana ability twice, once as a tap for waterbend and
  again as a mana source. It now includes those artifacts in the source list and
  tries the two uses separately. A test in `hand_mana` checks the shortfall, the
  same payment with one more mana from hand, and tapping three artifacts whose
  mana abilities the player cannot afford.

- **Playing a land from a shared graveyard could panic when it asked for life.**
  The question looked up the land's owner before the land left the graveyard.
  The active player now makes the choice. The shared graveyard test in
  `land_plays` checks who gets the question, pays the life and controls the
  untapped land.

- **Drawing multiple cards with the top card revealed could panic after the
  first draw.** A creature that counted cards in hand made the layer results
  stale. The draw loop now refreshes them before checking whether to reveal the
  next card. A test in `revealed_top` checks both the opponent's knowledge of
  the second card and the creature's power after the draws. Another checks that
  the opponent sees only the first card when the reveal requires an empty hand.

- **Casting a spell with Pentad Prism could panic while Simian Spirit Guide was
  in hand.** The payment sequence ordered every mana source as a permanent, even
  when the plan used no mana from hand. It also tried to tap any hand card it
  chose. Both payment paths now share source selection, and the sequence
  activates a chosen hand card by exiling it. A regression in `hand_mana` checks
  how many charge counters manual and automatic payments spend and verifies that
  the Guide stays in hand or moves to exile exactly once. The Azorius Signet
  scenario checks that the player exiles the Guide to pay for the Signet's mana
  ability and uses that mana to cast Wetland Sambar. A second payment test
  spends only the white mana and checks that the blue mana remains in the pool.
  [Fixing commit](https://github.com/thurn/vellum/commit/4d896b7c0748c6643ed4a6704e87a75ad0430526).

- **`Amount::Power(Objects::This)` and `Amount::Toughness(Objects::This)`
  returned 0 after the source left the battlefield.** In
  `vellum_rules/src/interpret/scene/amounts.rs`, `Amount::Power` and
  `Amount::Toughness` handled last-known information for `Objects::TriggeredOn`
  and `Objects::Paid`, but fell through to `self.total` for `Objects::This`.
  Because `self.objects(Objects::This)` is empty once a permanent dies and
  `self.moved(Objects::This)` returns nothing, a dies trigger reading its
  source's power (such as Heartfire Hero) dealt 0 damage instead of using the
  permanent's last-known power. Both arms now read `self.subject.of.source` from
  `self.s.last_known` when `self.objects(Objects::This)` is empty. Prevention:
  Heartfire Hero's "dies with two counters and deals 3 damage to opponent"
  scenario.

- **A `{Q}` mana ability with a mana price was not offered as a standalone
  activation at priority.** In `vellum_rules/src/mana/priority.rs`,
  `is_mana_priced`, `has_mana_priced`, and `add_activations` checked `can_tap`
  and `is_tap_with_mana_price`, omitting `can_untap` and
  `is_untap_with_mana_price`. A tapped permanent such as Pili-Pala could pay for
  spells through the mana solver, but could not be activated directly when a
  player had priority. `priority.rs` now checks `can_untap` and
  `is_untap_with_mana_price` alongside the `{T}` path. Prevention: Pili-Pala's
  scenario "Pili-Pala untaps after attacking to add green mana" activates the
  ability directly at priority.

- **A spell that required two life gained this turn could stay unavailable after
  its caster gained the life.** The game table looked for turn counts in
  abilities and casting options but missed the face's casting restriction. It
  now checks that restriction too. A test in `cast_conditions` gains one life
  twice and checks when the spell becomes available.

- **Amplify reported the entering card's zone as the source of cards to
  reveal.** The entry replacement put the entering card in `Decision::about`,
  which the session uses to find the zone a pick shows. The amplify pick now
  supplies that zone through its hand card candidates. The prompt contract test
  runs Aven Warhawk's reveal scenarios and checks that a pick's candidates
  belong to its object set when it supplies one.

- **`Effect::ChangeMana` and `Effect::PermitCast` with a bound or end-of-combat
  duration did not set `Capability::BoundDurations`.** In
  `vellum_kernel/src/table/capability/body.rs`, `walked_capabilities` matched
  `Effect::ChangeMana` in its first `if` branch and checked `Duration` only in
  an `else if` branch that omitted `ChangeMana` and `PermitCast`. Moving the
  duration check into its own `if` covering every `Effect` variant with a
  `Duration` field ensures `Capability::BoundDurations` is set whenever any
  instruction uses `WhileControlled`, `WhileSource`, or `EndOfCombat`.
  Prevention: `a_game_with_a_bound_duration_has_the_capability` in
  `vellum_rules_tests/tests/all/source_durations.rs` checks `ChangeMana` with
  `Duration::EndOfCombat`.

- **A player could not win by an effect if an opponent could not lose.** The
  engine applied the restrictions on losing to the opponents of a winner. It now
  checks only the restrictions on winning when an effect says a player wins. The
  tests in `game_locks` exercise each restriction on its own.

- **A "becomes blocked" trigger recorded the attacker's controller instead of
  the defending player.** In `vellum_rules/src/stack/trigger/blocked.rs`,
  `BlockedTrigger::BecomesBlocked { by: None }` built `TriggerInfo` with
  `s.controller(pair.attacker.slot)` as its player. Because
  `Players::DefendingPlayer` reads `info.player()`, an ability such as afflict
  ("Whenever this creature becomes blocked, defending player loses N life")
  would make the attacking player lose life instead of the defending player.
  `BecomesBlocked { by: None }` now records
  `s.defending_player(pair.attacker.slot)` (falling back to the attacker's
  controller if no defending player is recorded), and
  `Trigger::records_defending_player` accepts `BecomesBlocked { by: None }`.
  Prevention:
  `afflict_triggers_once_for_multiple_blockers_and_hits_defending_player` in
  `vellum_rules_tests/tests/all/combat_triggers.rs` verifies that the defending
  player, not the attacker's controller, loses life when an afflict creature is
  blocked.

- **Resolving tokens created "tapped and attacking" panicked in debug builds.**
  Folding `Effect::CreateAttackingTokens` into `Effect::CreateTokens` with an
  `Arrival` removed the old variant's line from `Effect::asks`
  (`vellum_card/src/effect/asks.rs`), so Hero of Bladehold's Soldiers asked
  which defender to attack while their ability declared that it never pauses,
  and `debug_assert!(self.ability.asks())` in `vellum_rules/src/resolution.rs`
  fired in the specs and oracle scenario dumps. `Effect::asks` now matches
  `CreateTokens`, `CreateCopies` and `PutOnto` whose arrival attacks named
  players. Prevention: `an_arrival_attacking_named_players_may_ask` in
  `vellum_rules_tests/tests/all/token_arrival.rs`. When a variant is folded into
  a more general one, each exhaustive `match` that listed it in an arm apart
  from the general one needs a pattern on the new field, not a deleted line.

- **A sorcery with sneak was offered in the declare blockers step, but clicking
  it said it could not be cast.** While sneak's window was being written, the
  priority options (`cast_options` in `vellum_rules/src/casting/legal.rs`)
  offered the sneak cast of Donatello's Technique outside sorcery timing, but
  `refusal` in `casting/legal/refusal.rs`, which explains to a player why a
  clicked card can't be cast, rebuilt the ways to cast it without the window and
  refused it for timing. The two reread the same rules in two places. Both now
  call the window's own functions in `casting/legal/window.rs`. Prevention: the
  state check "a card offered at priority was also refused", which every
  generated scenario runs, found it on the sneak recipe the scenario generator
  now plays (`window_recipes` in `vellum_cards/src/derive/recipe.rs`).

- **A player who attacked with no blockers declared was never stopped in the
  declare blockers step, so a sneak cast could not be offered.** Seen as the
  spec generator for Foot Ninjas failing to reach the sneak offer: the game ran
  on to a later turn. `quiet_combat` in `vellum_session/src/game/playing.rs`
  kept the attacker's priority back after no blocks unless they could activate
  ninjutsu, and sneak is cast, not activated. It now also stops the attacker
  where a cast from hand is offered in a game with `Capability::SneakWindow`.
  Prevention: the Foot Ninjas spec moments (`foot-ninjas/...-ways-4`), which the
  `script` check plays from both seats and which fail as skipped candidates if
  the offer is missing.

- **Repeated token doubling filled the `Large` token pool or peeled batched
  triggers one by one.** In the `doubling`, `swarm`, and
  `shared_games_of_every_family` fuzz games, Scute Swarm created copies across
  multiple landfalls and either ran out of `Large` token slots or hit the
  per-turn decision limit. Token coalescing previously merged only tokens with
  the same timestamp and ran only when a stack already existed, and
  `resolve_top` skipped batch resolution whenever any replacement could ask a
  question. `State::coalesce_tokens` now merges tokens whose timestamp is
  unobservable (`TokenMerge::AnyTimestamp`, determined by
  `tokens::stack::merge_policy`), runs during untap, cleanup, and when the token
  pool fills (`reclaim_token_slots`), and `resolve_linear` still batches token
  and self-copy creation when no `ReplacementKind::Move` replacement is present.
  Prevention: `coalesce_tokens_merges_across_timestamps_when_policy_allows` in
  `vellum_kernel/src/stacks/tests.rs` and the `doubling` and `swarm` fuzz
  families.

- **A craft ability exiled a mana source before paying its mana cost.** In the
  `every_family_together` fuzz game (seed 66), Tithing Blade's craft ability
  (`{4}{B}`, exile this permanent, exile a creature) was offered at priority,
  then panicked with "a spell offered is payable" at `casting/steps.rs`. Craft
  paid `CostPart::This(CostAction::Exile)` and `CostPart::Materials` before
  mana, so exiling the craft permanent or a creature that produced or enabled
  mana could leave `{4}{B}` unpayable; `ActivationPayment` only planned mana
  first for `chosen_sacrifice` abilities. Craft costs (`Cost::materials`) now
  set `Capability::ActivationSacrifice`, pay mana before exiling the source and
  materials (`mana_before_parts`), and verify through `ActivationPayment` that
  the craft permanent and its materials remain available after paying mana.
  Prevention: the payability assertion in `casting/steps.rs`, which the
  `every_family_together` fuzz games reach.

- **A draw read the rule changes in force from stale layer results.** In a
  random game, a resolving spell drew cards after an earlier instruction of the
  same resolution had left the layer results stale, and `draw_cards` read "can't
  draw more than one card each turn" from them, so the debug assertion "rules
  read while dirty" fired. A release build would have read the rule changes as
  they were before that instruction. `draw_cards` and `draw_with_replaced_count`
  now bring the layers up to date (`rule_change::settle_for_draws`) before
  reading the limit, in a game whose cards change player rules. Prevention: the
  debug assertion in `State::rules_for`, which the random fuzz games reach.

- **Changing a target to an ability above its entry broke the stack's names.**
  With Bolt Bend resolving, the fuzzer changed the target of a Spellskite
  ability to another Spellskite ability higher on the stack, which the rules
  allow (CR 115.7a), and the invariant "an ability target names no ability below
  its own entry" failed. The kernel names a targeted ability by its place on the
  stack and repaired those names only in the entries above one that left, on the
  assumption that only an entry above an ability can name it. A name that
  pointed upward would have gone stale, or named a later entry at the same
  place, once its ability resolved. `remove_from_stack` and `peel_stack_entry`
  now repair every entry, and `take_top_of_stack` and `pop_resolving_entry` make
  a name of the departed top entry gone. Prevention: the invariant now checks
  that each ability target names another ability on the stack, and the kernel
  test `a_target_changed_to_an_ability_above_is_repaired_when_it_leaves` in
  `vellum_kernel/src/stacks/tests.rs`. The `retarget` family's fuzz games play
  the cards.

- **A spell paid through a sacrifice outlet was offered with no way to pay it.**
  Player 1 cast Blood Moon ({2}{R}) with an untapped Wastes, Mox Opal (on with
  three artifacts), Springleaf Drum and Krark-Clan Ironworks. The only payment
  taps Mox Opal for red before sacrificing an artifact for {C}{C}. The outlet
  payment question (`casting/outlets.rs`, `step_options`) offers each mana
  ability of a permanent an outlet could sacrifice only if the rest stays
  payable afterwards, and it tried Mox Opal's "one mana of any color" as one
  `Opt::Activate`, which floats mana without a cost to aim at and so made white.
  No option was left, and the engine stopped on "a spell offered is payable".
  Such an ability is now offered once for each kind it makes, as `Opt::Mana`
  (`mana::each_kind`). Prevention: the payability check stays an assertion, and
  the shared-deck games of every keystone family reach it.

- **A card in the shared graveyard read its controller while checking a
  condition.** In a shared-deck game, `cast_options` checked a card's casting
  condition through `interpret::holds_for`, which built the card's subject with
  `ability_of`, which read `State::controller`. A card with no owner has no
  controller, so the debug assertion fired. `of_player` now builds the subject
  with the player casting as "you" without reading the controller. Activating an
  ability of such a card hit the same assertion in
  `mana::is_standalone_activate`, which now reads `State::controller_or_owner`.
  Prevention: the debug assertion in `State::controller`, which the shared-deck
  fuzz games reach.

- **The payment reference counted an exhaust mana ability already used.** Loot,
  the Pathfinder's "Exhaust — {G}, {T}: Add three mana of any one color" can be
  activated only once. The brute-force reference that checks the payability
  prefilter (`reference/sequences.rs` and `reference/outlets.rs`) read every
  mana ability without its activation limit, so after Loot's was used it still
  said {B} was payable and the check failed. The engine itself was right. Both
  references now leave out a limited ability whose use is recorded. Prevention:
  the reference checks run on every fuzz decision, and the `once-only` family's
  games use the card.

- **A target filter comparing a stat against `StatValue::Amount` passed
  `CardDef::check()` and compared against 0.** When `Filter::Stat` replaced the
  narrow stat filters, `Scope::filter` in `vellum_card/src/check/scope.rs`
  rejected `StatValue::Amount` only for `Comparison::Equal` and
  `Comparison::MoreThan`, allowing `AtMost`, `AtLeast` and `LessThan` on
  `TargetSpec`s. `compared_with` in `vellum_rules/src/casting/targets.rs` does
  not evaluate `StatValue::Amount`, so such a target filter would silently
  compare against `x = 0`. `Scope::ability_targets` now rejects any target
  filter where `reads_amount().is_some()` with `Malformed::StatValue`.
  Prevention: `a_target_filter_with_an_amount_fails_the_check` in
  `vellum_rules_tests/tests/all/stat_filters.rs` verifies `CardDef::check()`
  rejects an `AtMost` `StatValue::Amount` target filter.

- **Conceding a Commander game locked the app in that game on every launch.** On
  the owner's Mac, the player conceded a four-player Commander game, chose
  "Leave" on the defeat screen and quit. Every later launch put them back into
  the same game at the decision before the concession. Conceding again only left
  them watching the three AI players. In a game of more than two, a player who
  concedes or loses leaves the game and the others play on (CR 800.4a). The
  session saved the replay only at the human's open decision or at the game's
  end (`publish_view` in `vellum_session/src/session.rs`), and after the human
  leaves there is neither, so the file never recorded that they left. A human
  who lost on an AI player's turn had the same problem. On launch,
  `Sessions::resume_latest` resumed any saved game that was not over, and a game
  the human had left was not over. The session now saves and flushes the replay
  at the first AI decision after the human leaves (a save part way through a
  step does not replay), and `resume_latest` treats a saved game the human has
  left as finished. Prevention: the test
  `a_game_of_four_the_human_left_is_saved_and_never_resumed` in
  `vellum_session_tests/tests/resume_folder.rs` leaves a four-player game by
  concession and by drawing from an empty library through `Sessions`, reads the
  save and resumes from it. No check stops this class: each way a game can stop
  for the human needs its own save and resume test, and the app smokes never
  relaunch with a saved game. What limits the harm is a guard in
  `resume_latest`: once three launches in a row have resumed one save at the
  same point (the same length of choice log, recorded in `.resumes` in the
  replay folder), the next launch moves it to `unreadable` and opens the start
  screen (`a_save_resumed_three_launches_in_a_row_at_one_point_is_moved_aside`).

- **A spell payable only by tapping an Eldrazi Spawn to Springleaf Drum and then
  sacrificing it was not offered.** With Springleaf Drum ("{T}, Tap an untapped
  creature you control: Add one mana of any color"), an Eldrazi Spawn
  ("Sacrifice this creature: Add {C}") and {C} floating, the payability check
  said {3} could not be paid, though the Drum taps the Spawn for one mana and
  the tapped Spawn can still sacrifice itself for {C}. The search over outlet
  activations (`Search::dfs` in `vellum_rules/src/mana/rich/outlets.rs`) left
  every permanent it had tapped out of the payer's other sources, including its
  mana abilities whose cost has no {T}. The search now offers, for each
  permanent it has tapped, its own mana ability that sacrifices it without {T}
  (`Search::tapped_mana`). Prevention: Outlet Spawn joins the seeded boards of
  `outlet_payments_agree_with_the_reference_on_200_seeded_boards` in
  `vellum_rules_tests/tests/all/outlet_payment.rs`, which compares the check
  with a brute force over every sequence of mana abilities. The differential
  test catches this class only for the cards on its boards, so each new kind of
  outlet or fodder belongs there.

- **A search panicked replaying a discard made before another player's
  question.** In a four-seat Commander game, Tomb of Annihilation's Veils of
  Fear ("Each player loses 2 life unless they discard a card") paused at a later
  player's question after an earlier player had discarded. The paused resolution
  recorded the discard as an index into the question's candidates, in which
  copies of a card that only their owner knows count as one. The search deals
  the cards a player doesn't know anew, so in its world the discarding player's
  hand had fewer distinct cards, the index named no card, and `pick_prepared`
  panicked with "an answer among the objects". In other worlds it named another
  card, or the first world answered the pick silently and another asked it, so
  every later answer was read for the wrong question. A discard's pick is now
  recorded as the slot it took, whether it was asked or not
  (`choices::pick_shown`, `Asking::recorded_pick`). Prevention: the test
  `a_discard_before_another_players_question_replays_in_every_world` in
  `vellum_cards/src/tests/knowledge.rs` replays the resolution in the worlds the
  next player's search deals. Other picks from a hand that pause before another
  player's question, such as an optional discard (`may_pick`), still record an
  index, so the class is guarded only where such a test exists.

- **Memorial Vault exiled one card where it should have exiled one plus the
  sacrificed artifact's mana value.** The count of "the top X cards"
  (`Objects::LibraryTop`) became an amount that can read what a cost took, but
  `Objects::names_paid` in `vellum_card/src/effect/reference.rs`, which decides
  whether an activated ability remembers the object its cost took, did not look
  inside that count. The sacrificed artifact was not remembered, and its mana
  value read as 0. `names_paid` now reads the count. Prevention: the test
  `library_top_reads_the_mana_value_of_a_sacrificed_artifact` in
  `vellum_rules_tests/tests/all/cost_slots.rs`. `names_paid` is a `const fn`
  with its own match, apart from the `walk` visitor that the capability table
  reads, so no type keeps the two in step; a test of each expression that can
  hold `Objects::Paid` is the guard.

- **A creature whose power or toughness is defined by devotion would have
  panicked off the battlefield.** The layers could read "your devotion to white"
  in layer 7a, so the card table admitted such a definition, but the read for a
  card in a hand, graveyard or exile or on the stack (`State::defined_pt` in
  `vellum_kernel/src/query/defined_power.rs`) still treated devotion as an
  amount nothing admits and hit `unreachable!`. No card had such an ability yet;
  Daxos, Blessed by the Sun would have crashed the game the first time a player
  looked at it in hand. The off-battlefield read now counts devotion as the
  layers do. Prevention: the test
  `in_a_hand_its_toughness_is_its_owners_devotion` in
  `vellum_rules_tests/tests/all/defined_toughness.rs`. The two reads of a
  characteristic-defining amount are separate matches over `Amount`, so no type
  ties them; a test of each amount the layers admit, read in a hand, is the
  guard.

- **Mentor's counter was lost when the mentor left before its trigger
  resolved.** Mentor's target is "attacking creature with lesser power", which
  compares with the mentor's own power. Once the mentor had left the battlefield
  the target rules looked for its last known power, but nothing had recorded it,
  so they found none, called the target illegal and the trigger did nothing.
  Arcane Proxy and Guardian Scalelord read their source's power the same way. A
  game whose cards compare with a source's power now records the last known
  information of each departing permanent that is the source of an ability
  waiting or on the stack (`keep_power_sources` in
  `vellum_rules/src/stack/trigger/look_back.rs`). Prevention: the test
  `source_power_uses_the_last_known_power_of_a_source_that_left` in
  `vellum_rules_tests/tests/all/stat_filters.rs`. No type ties a reader of last
  known information to the code that records it, so the test is the guard.

- **The definition check sized a spree spell's targets for one mode.** The check
  that a modal spell's targets fit a stack entry multiplied by `Modal.choose`,
  which was 1 for spree even though a spree spell may choose every mode, so a
  spree spell whose modes together had more than eight targets would have passed
  the check. `Modal.choose` is now a `ModeCount` with a minimum and a maximum,
  and `Modal::spree` sets the maximum to every mode, so the check, the casting
  steps and the scenario generator all read the same most. No spree card has
  enough targets to have hit it.

- **An enters trigger's intervening "if" read X as 0.** A creature cast with X
  whose enters trigger said "if X is 5 or more" never triggered, because the
  condition was read as the trigger fired with no resolving spell, so with no X.
  Its stack entry already carried the spell's X (CR 107.3m). Both now read X
  from one function, `stack::trigger::trigger_x`, so the condition as it
  triggers and the ability as it resolves cannot disagree.
  `entry_choices_counters::ravenous_with_x_five_draws_a_card` casts a ravenous
  creature with X = 5 and checks the draw.

- **A four-seat game hung for an hour checking one cost through outlets.**
  `just play` of the four Commander test decks at `--work 1M` stopped on turn 18
  while the Reki player's search ran, with one core busy and memory growing past
  20 GB. A rollout was asking whether an X spell could be paid at a large X:
  {147}{G} with Phyrexian Altar, 143 creatures (mostly Scute Swarm copies), a
  Forest and four Eldrazi Spawn ("Sacrifice this creature: Add {C}").
  `mana::rich::pays_through_outlets` first checks that the most mana the outlets
  could make pays the cost. That bound counted each Spawn both sacrificed to the
  Altar and sacrificed for its own {C}, 148 mana where the board makes 144. The
  search then proved the cost unpayable over every set of creatures the Altar
  could take, keeping each set it saw. The bound now counts a permanent whose
  own mana ability sacrifices it once, for whichever makes more. The search also
  takes the permanents that no other mana ability of the payer reads, grouped by
  the outlets that could take them, as a count rather than a set
  (`Search::plain_groups`), so that a cost the bound still lets through is
  searched in time that grows with the board, not exponentially. The guard is
  `outlet_payment::costs_past_the_first_bound_are_searched_by_counts_of_alike_fodder`,
  whose costs get past the bound beside 30 Thopters that are all different. As
  sets they took 2^30 positions, and the test ran for minutes before it was
  stopped.

- **Exiling a stolen permanent could give its controller a token instead of
  returning the permanent.** The test for who controlled it read the owner after
  exile. It now reads the controller saved when the effect moved it. Two
  mutation tests steal a creature in opposite directions before turning
  Unyielding Gatekeeper face up. They check who gets the tapped creature back
  and who creates the Detective.

- **The Lucca corpus pin failed on staging right after a repin landed.** A
  commit written before c6548661bf ("combo look-ahead at priorities only at the
  root") was rebased after it and landed the reached-state hash of the tree it
  was written in, so `corpus_never_changes` failed at that commit with the hash
  c6548661bf produces. Reverting c6548661bf on that commit restored the old
  hash, which confirmed no later commit moved the states. The pin now names the
  commit that last moved it, and its failure message prints both hashes and says
  to repin only after reverting the suspected change restores the old pin.

- **A random card pick could refer to another card after the game widened.** The
  paused resolution recorded its slot as a number, so changing layouts copied
  the old slot number even when the player's deck started elsewhere. The record
  now distinguishes slots from numeric outcomes and keeps random picks separate
  from player choices. The kernel test
  `widening_relocates_random_cards_but_keeps_rolls_and_player_choices_distinct`
  puts the same number in both kinds of entries and checks a replay. A separate
  retry test checks that replacing an ineligible pick in a search deal leaves
  the next player answer in place.

- **Restarting a Commander game lost the commanders.** In a four-seat Commander
  tournament, P3 activated Karn Liberated's last ability after P1 had lost. The
  game ended on the invariant "a deck card is nowhere" at P0's commander slot.
  `State::restart` built the new game from each remaining player's library slots
  (`in_game_card_slots`), which leave out the commander, whose slot comes after
  the library. The new game's command zone store was also empty, so no card was
  a commander any more. A player who had left the game before the restart also
  lost the ownership of their cards, which the same invariant rejects. A restart
  now puts each commander back into the command zone as a game's start does (CR
  903.6), keeps one that Karn carries in exile (CR 728.5), and keeps a departed
  player's cards and commander out of the game but still theirs
  (`State::keep_departed_cards`). Prevention: the Karn Liberated scenario
  "Karn's restart puts each commander back in the command zone", in a three-seat
  game where one player concedes first. The invariant itself caught the bug, but
  only at the end of a tournament game, because tournaments check invariants
  only there. `vellum_cli play` now keeps the transcript up to the failing
  decision, so a replay shows which move lost the card.

- **Transforming a permanent could stop a game in a debug build.** The engine
  looked up abilities that trigger on either entry or transformation in the same
  list as ordinary entry triggers. It offered the transformation to every
  ability in that list, violating the event check in `fires`. The second lookup
  now matches only the abilities that name both events.
  `day_night::entry_and_transformation_each_fire_only_the_matching_pair` puts
  all three kinds of trigger on both faces and checks the life gained on entry
  and on transformation.

- **A choice asked of an opponent who had left the game went to the object's
  controller.** In a game of four, P0's creature attacked P3 with a trigger
  saying "defending player chooses a creature you control". P3 conceded with the
  trigger on the stack, and when it resolved, P0 chose. CR 800.4g says the
  controller picks another player to make the choice, and another opponent when
  the original chooser was an opponent. The interpreter built the question for
  the departed P3, and `State::decider` sent every decision of a departed player
  to the next player in turn order (CR 800.4h's rule for choices the rules ask),
  which after P3 is P0. The choice instructions (`Effect::Choose` and
  `Effect::ChooseValue`) now take their chooser from `Run::chooser`, which
  routes a departed player to `game::leave::chooser`: the next opponent of the
  controller in turn order. Prevention: the test
  `multiplayer::leave::a_choice_of_an_opponent_who_has_left_goes_to_another_opponent`.
  An instruction that adds a chooser must use `Run::chooser` rather than
  `Run::one`; no type tells a chooser from a player who performs an action, so
  the test is the guard.

- **Every Treasure was a mana source of its own, and a four-seat game hung.** In
  a four-seat Commander tournament, a game made no decision for 45 minutes. A
  rollout of the hidden-information search was casting Craterhoof Behemoth with
  13 lands and 66 Treasures, and the payment search walked through 55 classes of
  Treasures, one or two Treasures each. The solver groups interchangeable
  sources into one class (`Class` in `vellum_rules/src/mana/sources.rs`). A
  sacrificed source such as a Treasure joined a class of its card only if
  `sacrifice_alternative` found no mana ability that sacrifices the class's
  member. That check was meant to keep out the consumed class of a source that
  also taps for mana without being sacrificed, as Svyelunite Temple does. But it
  also found the Treasure's own ability. The game reads `sacrifice_alternative`
  only when some card in it can both tap and sacrifice for mana, so the bug
  appeared only in games that had such a card. In the small layout, 17 Treasures
  overflowed its 16 classes and the game stalled. In the large layout, the walk
  tried every subset of the Treasures. A sacrificed source now stays out of a
  class only when the class's member also has a class for its other mana.
  Prevention: the scenario "Twenty Treasures beside Svyelunite Temple pay for
  Craterhoof Behemoth", which stalled on capacity before the fix. No check
  measures how much work one payment costs. `vellum_cli play --decisions` shows
  each decision's wall time, and a stack sample (`sample` on macOS) of the stuck
  game showed the walk.

- **Three mistakes found reviewing the M7 activation and combat mechanics.**

  - Firebending mana kept mana it had not made. Zuko, Exiled Prince attacked and
    added {R}{R}{R}. The player spent all three, then tapped a Mountain for {R}
    in the same step, and that {R} stayed in their pool into the next combat
    step. `State::spend_mana` lowered the pool's counts but not the markers that
    say how much of the pool is kept until end of combat, so at the step's end
    `keep_combat_mana` found three markers and kept the ordinary {R}.
    `spend_mana` now drops the markers of a color beyond what the pool still
    holds of it. Prevention:
    `firebending::mana_added_after_spending_the_firebending_mana_is_lost`. A
    type could not have stopped this, because the markers and the counts are two
    stores, so the test is the guard.
  - A creature that came under its controller's control this turn could tap to
    pay the {T} half of a choice of costs, such as "{T} or {3}: Draw a card".
    The summoning-sickness check in `casting/legal/activation.rs` reads only the
    cost's own tap flag, which a `CostPart::OneOf` does not set, and
    `cost_choice::parts_payable` checked only whether the creature was tapped.
    `parts_payable` now applies CR 602.5a too. No printed card has this shape
    yet. Prevention:
    `blight::a_summoning_sick_creature_cannot_pay_a_tap_alternative`.
  - The card table accepted an activated ability that reads what its cost
    discarded or exiled (`Objects::Paid(CostAction::Discard)`), and the engine
    then read 0 for it: the discarded card is a new object, and only a
    sacrificed permanent keeps its last-known information. `keeps_paid_object`
    in `vellum_kernel/src/payable.rs` now refuses any action but sacrifice and
    tap, so such a card fails when it is built instead of misplaying.
    Prevention: the table refusal test in `payable/tests.rs`.

- **Three more trigger counts were wrong in the large layout.** In the large
  layout, alike tokens are one token stack and alike spell copies are one
  batched stack entry, and three trigger paths counted events of a stack or a
  batch wrongly or slowly.

  - Three alike lifelink tokens attacking as one token stack with Ajani's
    Pridemate out triggered it once, for all 6 life, instead of three times (CR
    702.15e: each lifelink source is its own life gain event). The combat
    lifelink tally in `combat/assignment.rs` gained the stack's life in one
    event. It now gains it once and matches the triggers with
    `MatchedEvent::LifeGained` carrying `events`, one for each token, which
    `stack/trigger/times.rs` turns into one batch of that many triggers.
  - `SpellCopied` for a batched entry of N copies matched triggers N times in
    `objects/copy.rs`, so a magecraft permanent made "copy it a billion times"
    take minutes. The copies now match once, as `MatchedEvent::Copied` with
    `copies` set, and the trigger is one batch of N.
  - An ability that "triggers only once each turn" and counts each occurrence
    (Whenever a counter is put on a creature) queued one trigger for each of
    three counters put at once, in the batched trigger path of
    `stack/trigger/mod.rs`. Its batch is now cut to one trigger for each member
    of its source's stack (`times::once_each_turn`).

  The guards are
  `life_gain_triggers::a_token_stack_of_lifelink_attackers_triggers_once_for_each_token`,
  `magecraft::a_billion_copies_in_one_entry_trigger_it_as_one_batch_of_a_billion`
  (minutes long, past the test timeout, if copies are matched one at a time) and
  `counters_put::a_once_each_turn_stack_triggers_once_for_each_token_for_three_counters`.
  The class is the same as the entry below: a trigger path that the large
  layout's stacks and batches reach and the small layout's tests do not.

- **Granted, merged and lent abilities slipped their activation limits.** A
  creature with an exhaust mana ability lent from a graveyard (Necrotic Ooze
  with an exhaust creature card in a graveyard) could pay with it every time,
  because `mana/limits.rs` recorded and read the use of an exhaust mana ability
  only for an own ability. Separately, the use memos of "Activate only once each
  turn", exhaust and power-up were keyed by the ability's index on its face, so
  a merged permanent's top card and the card under it, each with a limited
  ability at the same index, shared one limit. The memos now hold an
  `AbilityKey`, the ability's kind and index, built from its `ObjectAbility` on
  the mana and non-mana paths alike. The guards are
  `activation_limits::a_lent_exhaust_mana_ability_pays_once`,
  `activation_limits::a_merged_permanent_uses_each_cards_once_each_turn_ability_once`,
  and the type: a use memo cannot be written from a bare index any more.

- **Copies of an X/X token lost its size.** A Clone entering as a copy of a 3/3
  Shark token was a 0/0 and died, and so was a 2/2 that became a copy of the
  Shark. An X/X token remembers its size as its X (`Memo::X`), which its
  power-and-toughness ability reads, and the effect that created the token made
  that size one of its copiable values (CR 111.3). Only token copies
  (`Effect::CreateCopies`) carried the X over. Entering as a copy
  (`replacement/entering.rs`) kept the X of the copier's own spell, 0 for Clone,
  and becoming a copy (`continuous/mod.rs`) wrote no X. Both now take the
  original's X when the copied values define their size by X, through the same
  `zones::tokens::sized_x` that token copies use, and `State::take_x` replaces
  the X a permanent that becomes a copy already had. Prevention: the tests
  `cycling_triggers::a_clone_of_a_three_three_shark_is_three_three` and
  `a_creature_that_becomes_a_copy_of_a_three_three_shark_is_three_three`. No
  type ties every way to copy values to one function, so a future copy path must
  call `sized_x` as these do.

- **A spell was offered that its payment then could not pay.** A four-seat
  Commander tournament aborted with "a spell offered is payable" in
  `casting::outlets::pay_mana`. On turn 133 the Reki player cast Reki from the
  command zone for free under Aluren, owing {18} of commander tax, with 14
  Forests (one of them a creature), Command Tower, Chromatic Lantern, a floating
  {W} and Phyrexian Altar. That is 17 mana, and 18 only if the creature Forest
  is tapped for its own mana and then sacrificed to the Altar. The castability
  check (`mana::rich::pays_through_outlets`) counted that, but the payment's
  options (`step_options`) did not. They come from `mana::manual_candidates`,
  which lists one option for each class of interchangeable mana sources, named
  by its first member. The creature Forest was in a class with 13 other Forests
  and the Lantern, so the option named another Forest, which the Altar could not
  take, and the payment offered nothing. `manual_candidates` now also names each
  member of a class that an outlet could sacrifice. Its three callers pass those
  permanents. The guard is the Phyrexian Altar scenario "The Altar sacrifices
  Dryad Arbor after it taps for mana". The general lesson is that a payability
  check and the option list it promises must enumerate the same choices, and a
  list that collapses sources into classes must not collapse away a property,
  here being sacrificeable, that the check relies on.

- **The check of a cost through outlets used gigabytes.** With a 256 MiB search
  stack (below), the four-seat tournament was killed for memory within three
  minutes instead of overflowing its stack. `mana::rich::pays_through_outlets`
  searches every set of permanents its outlets could take, after a first check
  that even the most mana they could make pays the cost. That bound was too
  loose in two positions. It counted Phyrexian Altar's mana as able to be
  colorless, so a cost with {C} beside 37 creatures got through it. It also
  counted 21 Treasures as both tapped by Urza, Lord High Artificer and tapped
  for their own mana. Both were costs no order of activations pays, so the
  search visited millions of positions to prove it. The bound now gives each
  outlet's mana only the kinds that outlet makes. It counts a permanent's own
  tap and an outlet's tap of it as one or the other, and counts an outlet whose
  cost has {T} once. The guard is only the bound itself and the tournament: no
  check measures a payability search's size, and a cost that the bound lets
  through but no order pays is still searched in full.

- **The check of a sacrifice-cost spell took every creature before it tried
  green.** Four-seat Commander tournaments ended in "thread has overflowed its
  stack" inside a search's rollout. The Reki player had Natural Order in hand
  ({2}{G}{G}, sacrifice a green creature), Phyrexian Altar and many creature
  tokens, and the second {G} could come only from the Altar. Deciding whether
  the spell could be cast (`PermanentCost::payable`) searched through outlet
  activations one at a time, recursing after each. Each activation tried its
  colors in order, white first, and white still left the cost payable while any
  creature remained to sacrifice. So the search sacrificed every creature for
  white, one recursion level each, before it backtracked to green, and the
  threads that grow several search trees at once had only the default 2 MiB
  stack. `ActivationPayment::payable` had the same recursion. Both now stop
  after `outlets::most_activations` activations, the cost's mana value: each
  activation adds at least one mana, and an activation whose mana goes unspent
  can be left out. The search's threads now get a 256 MiB stack
  (`vellum_search::threads`), as the CLI's own workers already did. A spell
  offered as castable whose payment then finds no plan is now a hard error in
  release builds too, where before it was cast with nothing paid. The guard is
  `outlet_payment::a_sacrifice_cost_spell_pays_green_through_an_outlet_beside_many_creatures`,
  which checks the spell on a 1 MiB stack. More generally, a search that
  recurses once per permanent needs a bound that does not grow with the board.

- **Five trigger counts were wrong, four of them only in the large layout.**
  Reviewing the M3 trigger events found five places that miscounted triggers.
  Four of them only arise in the large layout, where alike tokens are one token
  stack and alike spell copies are one batched stack entry.

  - Three creatures dealing a player 381 combat damage at once triggered
    "whenever you're dealt damage" for 255. The per-recipient combat total in
    `stack/trigger/damage.rs` saturated the small layout's one-byte count,
    instead of returning `Full` so that the game is replayed in the large
    layout.
  - A stack of five tokens dealing damage to a player triggered "whenever you're
    dealt damage" five times. `stack/trigger/times.rs` scaled every
    player-recipient trigger by the source's multiplicity, which is right only
    for "whenever a creature deals damage to you".
  - Alike copies of a "deal damage" ability resolved as one batch dealt their
    damage and gained their lifelink life in one event. So "is dealt damage" and
    "whenever you gain life" triggered once instead of once per copy. The batch
    in `stack/batch/mod.rs` now takes copies one at a time when the game has
    such a listener.
  - A spell copied three times with the same new targets triggered magecraft
    once. `objects/copy.rs` added the second and third copies to the first
    copy's stack entry without raising `SpellCopied` for them.
  - Separately, in either layout, a "one or more" trigger matched across
    permanents (counters put on creatures, permanents put into a graveyard)
    ignored "This ability triggers only once each turn". The once-each-turn test
    lived only in the main trigger path, and
    `zone_batch::queue_batched_zone_trigger` now makes it too.

  The guards are
  `dealt_damage::a_combat_total_past_the_small_count_needs_the_large_layout`,
  `dealt_damage::a_token_stack_dealing_you_damage_triggers_you_are_dealt_damage_once`,
  `magecraft::each_copy_triggers_it_when_the_large_layout_holds_alike_copies_as_one_entry`
  and
  `counters_put::a_one_or_more_ability_on_several_creatures_triggers_only_once_each_turn`.
  The batched "deal damage" change has no test of its own: it takes the same
  copy-at-a-time path that games with a damage listener already take. The class
  of bug is a trigger path that the large layout, or the batched matching,
  reaches and the small-layout tests never do. The `discarded-push` check does
  not cover a saturating add, so prefer `checked_add` returning `Full` for any
  count a trigger reads.

- **A die roll whose result row asked a question rolled again.** While writing
  die rolls, a roll of 15 for Arcane Investigator paused to ask which of three
  cards to keep, and could then run the row for a different result. A resolution
  that pauses for a question runs its effect again from the start after the
  answer, so the roll drew a fresh number and a save recorded two rolls.
  `vellum_kernel::chance::roll` now notes its result in the paused resolution's
  record and a later run reads it back, as a random pick and a coin flip do, so
  the roll is drawn and recorded once. The guards are
  `dice::a_row_that_asks_is_asked_once_and_rolls_once` and
  `dice::a_recorded_roll_replays` in `vellum_rules`' tests.

- **Search answered a paused random pick as if it were another card.** A
  four-seat Commander game aborted with "entered unreachable code: mode" in
  `modal::answer` inside the hidden-information search. Crabomination's trigger
  had exiled a card at random from an opponent's hand (Lightning Bolt in the
  real game), its controller cast it, and the resolution paused at the spell's
  target question. A paused resolution runs its body again from the start for
  each answer, and the search's sampled game draws from random streams dealt
  anew, so the run there picked Mystic Confluence from the hand instead and read
  the recorded target answer as a mode answer. Separately, `keep_what_was_seen`
  treated any change to the random streams as identities being dealt anew, so a
  random pick made the picked card unknown to the searcher. A paused resolution
  now records each card picked at random and each coin flip before its question
  among its answers (`Resolving::random`), and later runs replay them through
  `Asking::random_outcome`. Random bottom orders now draw from the shuffle
  stream, so `State::keep_seen` treats only a change of that stream as
  identities dealt anew. The guard is
  `random_pick_replay::a_paused_resolution_replays_its_random_pick_in_every_determinization`.
  More generally, a run of a paused body must take every random outcome from its
  record, never from the state's streams.

- **A foretold spell was offered with no legal target.** In a four-seat
  Commander game a search's rollout aborted at an empty Target question:
  priority had offered a foretold Kaya's Onslaught whose only creature had
  protection from white. Whether a spell has a target is asked before its card
  leaves its zone, and protection read the source's colors from the card where
  it was (`replacement/protection.rs`). Face down in exile a foretold card has
  no color (CR 708.2), so protection from white let it through, though the white
  spell then had no target on the stack. Hexproof already read the face being
  cast (`SpellPreview::Cast`), and a card with another face cast from its zone
  had the same gap for protection. `targetable_by` now takes the face being cast
  and reads colors, types and subtypes from it. Prevention: the scenario "A
  foretold spell with no creature it can target is not offered" in Kaya's
  Onslaught's card file. The colors had two readers, one for hexproof and one
  for protection, and only one knew about the face being cast. Both now read the
  same preview.

- **A spell copied with new targets lost the choices made as it was cast.** A
  copy of a spell that its copier may give new targets (Twincast's "You may
  choose new targets for the copy") did not keep how many times the original was
  multikicked or the cards spliced onto it, and could read them from an
  unrelated object instead. `choose_new_targets` in
  `vellum_rules/src/objects/copy.rs` replaces the copy entry's object with
  `ObjectRef::default()` before the copy exists, and `put_copy` then read "the
  original spell" from that entry, so it looked at slot 0. `put_copy` now takes
  the original spell from its caller. Found while making copies keep the
  opponent a gift was promised to. Prevention:
  `gift::a_copy_of_a_promised_spell_gives_the_gift_again`, which copies with new
  targets.

- **Ward could counter the wrong ability on a tall stack.** In the `Large` state
  representation the stack has no fixed size. When a ward trigger named an
  activated or triggered ability at place 64 or higher on the stack,
  `Scene::abilities` in `vellum_rules/src/interpret/scene.rs` built its 64-bit
  mask with `1 << place`. That panicked in debug builds, and in release builds
  the shift wrapped onto a lower place, so ward countered a different ability.
  An ability target at such a place had the same fault. Both now use a checked
  shift and leave out a place the mask can't hold, so the effect does nothing to
  that ability. Prevention: the checked shift. No test builds a stack of 65
  entries, because only a `Large` game can hold one and no deck produces it.

- **Client tickets that changed a desktop profile could land only on a Mac.** A
  Linux worker finished a Commander desktop layout change to
  `data/client/profiles/desktop.json`, and its landing gate ended incomplete,
  asking for a cached macOS pass of each `client-interface` check whose digest
  the profile changed. The ticket waited hours for a Mac, and the Mac that took
  it was over its build-ticket limit and gave it back. The family listed Linux
  but deferred it, and the daemon's digest gate demanded a pass on every
  required platform other than the landing machine's own, so dispatch also kept
  such tickets for a Mac. The digest gate now trusts the landing machine's own
  run, since tip verification runs the other platforms before `master` moves,
  and dispatch no longer infers a system from those paths. The guard is
  `ignite manifest lint`, which fails a family that lists macOS or Linux but not
  both while requiring itself from its ordinary inputs
  (`a_family_tying_ordinary_inputs_to_one_system_fails_the_lint`). Fixed in
  `e65b84e042`.

- **A permanent with start your engines! crashed the state-based actions.**
  While speed was being built, a game in which Walking Sarcophagus was on the
  battlefield panicked with "derived read while dirty" in debug builds. The
  state-based action of CR 704.5aa (`game::speed::starts`) set the player's
  speed, which marks the layer results stale because a max speed ability and a
  static ability that reads a speed depend on it, and the next state-based
  action read the stale results. `starts` now refreshes the layers after it sets
  a speed. The guard is the kernel's debug assertion that no read sees stale
  layer results, which every scenario of Walking Sarcophagus and
  `vellum_rules_tests/tests/all/speed.rs` runs through. An action performed
  before the other state-based actions must leave the layer results fresh, as
  the other such actions in `sba.rs` do.

- **Necrotic Ooze entering with other permanents ended the game with a panic.**
  A four-seat Commander game aborted with "the layers read the amounts of a part
  that has some" when an effect returned several permanents of one player to the
  battlefield at once, Necrotic Ooze among them. To decide whether to ask for
  the order of their timestamps, `parts` in
  `vellum_rules/src/continuous/layers/together.rs` turned every static ability
  part it could not settle into `LayerChange::Read`, the change for an amount
  the layers read as they apply. Necrotic Ooze's part lends abilities
  (`Modification::Lend`), which has no amount, so `amounts_of` panicked. `parts`
  now builds the unsettled change with `granted::unresolved_static_change`, as
  the layers do, which gives a lending part its own `LayerChange::Lend`. The
  guard is
  `entering_together::a_lending_creature_enters_together_with_another_static_ability`.
  The two functions that build a layer change from a static ability part could
  disagree because nothing made them share code. Now they share it.

- **Paying a cost with many mana sources took minutes.** In a four-seat
  Commander game, an Urza deck with dozens of mana artifacts made single
  decisions of the champion run for up to 12 minutes. The payment that keeps the
  most later costs payable (`Payment::KeepMostPayable`) rated every plan that
  paid the cost exactly, and with some forty different sources a cost of six has
  millions of plans. `plans_accepting` in `vellum_rules/src/mana/solver.rs` now
  stops after `MOST_PLANS_WEIGHED` plans once it has one to offer. Every plan it
  weighs is a legal payment, so a payable cost never looks unpayable. No check
  measures how much work one payment costs. `vellum_cli play --decisions` logs
  each decision's wall time and steps, which is how this one was found.

- **Delve's Submit did nothing with every graveyard card picked.** Casting
  Gurmag Angler with five lands and three cards in the graveyard, a player who
  picked all three cards and pressed "Submit 3" saw the prompt stay open. The
  engine takes a cost's graveyard cards from the bottom up, one pick at a time,
  and does not ask a pick that has one answer. `Pile::asked` in
  `vellum_view/src/prompt/pick/zone.rs` predicted which picks it would ask by
  assuming it offers only cards that leave room for every pick still planned,
  which holds for an exact count but not for delve, which offers any card that
  keeps the cost payable. It left out two picks the engine did ask, so the
  answers it sent never finished the cost. The plan is now every picked card's
  kind, lowest card first, and the run's `Step::Upward` in `prompt/held.rs`
  skips a planned card the engine took without asking, so the session no longer
  predicts the engine's offers. Prevention:
  `zone_picks::submit_delves_every_card_picked` compares the clicks with the
  engine's own picks, and the `client-completion` family finishes the Delve
  prompt of the Gurmag Angler spec moment through the UI.

- **Terminus's arrange prompt locked the game.** After Terminus put every
  creature on the bottom of its owner's library, each owner's "Order Cards"
  prompt opened with no cards in it, and its Done button answered nothing, so
  the game waited for ever. `arrange_in_place` in
  `vellum_rules/src/zones/library.rs` moves the cards to the bottom of the
  library before it asks their owner to arrange them there, but `Split::open` in
  `vellum_view/src/prompt/split.rs` read the cards to show from the top of the
  library down, where they did not lie. A prompt whose two places are both the
  bottom now reads its cards from the bottom (`Table::laid_at_bottom` in
  `vellum_view/src/prompt/held.rs`). The guard is
  `splits::cards_put_on_the_bottom_are_arranged_there`, which presses Done on
  the prompt and checks the library, and the `client-completion` check
  `completion/split/arrange/1/3`, which finishes the prompt through the UI. Like
  the Doomsday bug before it, no type yet ties a decision's offered cards to
  where the session looks for them.

- **Identical "whenever you gain life" triggers were asked about differently in
  the two layouts.** Two lifelinkers dealing combat damage gain life twice, so
  Ajani's Pridemate triggers twice with exactly the same waiting trigger. In
  `Small`, the controller was asked to put one of the two on the stack, then
  asked again for the second. `Large` merged the two into one waiting entry with
  a batch count of 2 (`State::queue_trigger` and
  `State::queue_trigger_coalescing` in `vellum_kernel/src/stacks.rs`) and put
  both on the stack after one question. The layout comparison runs its `Large`
  game on a table from `GameTable::without_batches`, but trigger merging never
  read that flag, so the two games reached different decisions. A table without
  batches now keeps each trigger apart in `Large` too: `fire_through` takes the
  `Small` path, and `trigger::queue` in `vellum_rules/src/stack/trigger/mod.rs`
  calls the new `State::queue_trigger_apart`. Widening a `Small` game still
  merges identical triggers, so `State::first_difference` merges both sides'
  waiting triggers before comparing them. The guard is the layout comparison in
  `every_card_has_scenarios_and_they_pass`, which plays the Pridemate scenario
  in `vellum_cards/src/library/life.rs`.

- **A random pick depended on how the deck's slots were numbered.**
  Crabomination's generated scenario exiled Sink into Stupor at random from the
  opponent's hand and then cast it. With the deck's slots numbered in reverse,
  the same seed exiled Oust instead, so the cast was not offered.
  `pick_at_random` in `vellum_kernel/src/chance.rs` indexed the candidates in
  slot order, and slots are handles that the deal fills at random. It now
  indexes them in `State::in_game_order`. The guard is
  `exhaust::every_scenario`, which replays each generated scenario under every
  slot numbering. That check had been switched off, which is why the bug reached
  green. A type that keeps a `Bitboard` from being indexed by position would
  stop the class, but none exists yet.

- **A mutant that the definition check refuses reached the engine.** The
  mutation test in `vellum_cards` gave Jace, the Mind Sculptor a fateseal of 2
  cards, and the engine's debug assertion "the engine fateseals one card"
  panicked. That panic ended `every_card_has_scenarios_and_they_pass` before it
  reported anything else. `mutants` in `vellum_card_mutants/src/lib.rs` now
  drops every mutant that `CardDef::check` refuses, since no card can be written
  that way. The guard is the same test, which now builds no ill-formed mutant
  for any card.

- **A four-seat Commander game hung on whether a spell could be cast.** With
  Phyrexian Altar and several creatures on the battlefield, the champion's third
  decision of a four-seat game ran for over 20 minutes. Its search asks at every
  position it visits whether each spell is castable, and
  `PermanentCost::payable` in `vellum_rules/src/casting/mana_payment.rs` tried
  every order of outlet activations, each sacrificing every permanent in every
  color, before it could answer no. It now asks `mana::payable` first, which
  counts the mana outlets can make and says no at once where no order of
  activations can pay. `takes_any` and `Found::First` in `outlets.rs` also stop
  at the first activation that keeps the cost payable. Prevention: two Natural
  Order scenarios with Phyrexian Altar check both answers: castable where the
  Altar's creatures can pay, and not where they are too few. No check measures
  how much work one payability question costs. `vellum_cli play --decisions`
  logs each decision's wall time and steps, which is how this one was found.

- **Convoke paid at most 255 creatures.** `convoke::payable_count` clamped the
  number of creatures that could pay a cost to 255, so Chord of Calling with an
  X in the hundreds left the rest of its cost to mana that the spell was never
  checked to have. Only a game in `Large` reaches such a count. The count is now
  a `u64`, and `step_count` in `vellum_rules/src/casting/parts.rs` reports
  `Full` where it is more than the step holds. Prevention: the `discarded-push`
  rule's reasoning applies to a count as well as a push, so a narrowing
  conversion in rules code reports `Full` rather than clamping.

- **Doomsday's "Order Cards" prompt locked the game.** After Doomsday's five
  cards were chosen, the order prompt showed the wrong cards, and its Done
  button did nothing, so the game could not go on. `put_in_any_order` in
  `vellum_rules/src/zones/library.rs` moved only the cards from outside the
  library to its top before asking their owner to arrange them. Cards chosen
  from the library itself stayed where they lay until after the arrangement. The
  session builds the order prompt from the top of the library down
  (`Split::open` in `vellum_view/src/prompt/split.rs`), so the row held the
  graveyard's cards and whatever lay under them, and its answer could not name
  the cards still deep in the library. `arrange_in_place` now puts every card at
  the arranged end of the library before the first question. The guard is
  `splits::doomsdays_order_shows_the_five_cards_chosen_and_its_button_answers`,
  which casts Doomsday, presses Done on the order prompt and checks the library.
  No type yet ties a decision's offered cards to where the session looks for
  them.

- **The power and toughness of a triggering creature that left read as 0.** An
  ability that reads "that creature's power" of the object it triggered on, as
  evolve's "if that creature's power is greater than this creature's power"
  does, read it in `Scene::value`
  (`vellum_rules/src/interpret/scene/amounts.rs`) only while the object was
  still the same permanent. Once it had left the battlefield before the ability
  resolved, the amount was 0, where CR 608.2h says to use its last known
  information, so evolve did nothing if the creature that entered died in
  response. `keep_triggering_objects` in
  `vellum_rules/src/stack/trigger/look_back.rs` now keeps the last-known row of
  such an object, as it already did for one whose controller the ability names,
  behind `Capability::ReadsTriggeringController`, and the scene reads power and
  toughness from that row. The guard is
  `counter_growth::evolve_uses_the_last_known_size_of_a_creature_that_left`; no
  type yet ties an amount about the triggering object to the row it needs.

- **One lifelink source dealing damage to several recipients gained life in
  several events.** A lifelink creature blocked by two creatures, or trampling
  over a blocker, gained life once for each recipient: `apply` in
  `vellum_rules/src/combat/damage.rs` called `life::gain` as each assignment's
  damage was dealt, and an instruction that dealt damage to several recipients
  did the same for each. The life total was right, but CR 702.15e makes each
  source one life gain event, so Heliod, Sun-Crowned or Ajani's Pridemate would
  have triggered twice. In a game with a "whenever you gain life" ability,
  combat damage (`deal_totalled` in `combat/assignment.rs`) now totals each
  lifelink source's damage and gains it once after the step's damage, and an
  instruction (`damage::OneGain`) gains once after all its recipients. The
  guards are the tests in `vellum_rules_tests/tests/all/life_gain_triggers.rs`,
  which count a listener's triggers; no type stops a new damage path from
  gaining per recipient.

- **A dies trigger that asks whether a cost was paid always found it paid.** A
  trigger's "if its [kind] cost was paid" is read by `Scene::paid` in
  `vellum_rules/src/interpret/scene.rs`. For a trigger that did not keep its
  source's paid costs, it fell back to `entered_with`, which answers "yes" for a
  source that is no longer on the battlefield, as an evoke creature's enters
  trigger needs after the creature has left. A trigger of a permanent's own
  leaving, such as blitz's "When this permanent is put into a graveyard from the
  battlefield, draw a card" that it has only while its blitz cost was paid, is
  always asked after its source has left, so a creature cast for its mana cost
  would have drawn a card too. `look_back` in
  `vellum_rules/src/stack/trigger/look_back.rs` now copies the leaving
  permanent's `Memo::Paid` into the trigger's controller (`with_cast_costs`)
  while the permanent is still on the battlefield. The guard is
  `blitz::a_creature_cast_for_its_mana_cost_has_no_haste_and_draws_nothing`; no
  type yet stops a condition from being read through the fallback.

- **A shield counter's last counter let the second blocker's damage through.** A
  creature with one shield counter blocked by two creatures kept the first
  blocker's damage off and died to the second's. The combat damage step deals
  each assignment in turn and marks the recipient as shielded once its shield
  counter applied, but `shield_counters` in
  `vellum_rules/src/replacement/damage.rs` offered the prevention effect only
  while a counter was left, and the first assignment had removed the last one.
  CR 122.1c makes the counters one prevention effect over damage dealt at the
  same time, so it now also applies to a recipient already marked shielded. The
  guard is `two_blockers_damage_is_all_prevented_and_one_counter_is_removed` in
  `vellum_rules_tests/tests/all/shield_counters.rs`, which uses one counter.

- **A shield counter and a regeneration shield never asked their controller.**
  "Destroy target creature" on a creature with both always removed the counter,
  because the spell resolved on the state itself, where a question takes its
  first answer without asking. `resolution_may_ask` in
  `vellum_rules/src/replacement/mod.rs` decides whether a resolution may stop
  for a replacement effect's choice, and it did not know this one. It now says
  yes in a game with shield counters while any regeneration shield exists. The
  guard is the pair of
  `a_shield_counter_and_a_regeneration_shield_let_the_controller_choose_*` tests
  in `vellum_rules_tests/tests/all/regeneration.rs`. No check ties a new
  replacement choice to `resolution_may_ask`.

- **Splice text that creates a delayed ability or asks a question broke the
  spell.** Splicing Through the Breach onto Glacial Ray panicked on a missing
  ability when the spell resolved, and splicing a card whose text asks a
  question stopped resolution with "a body paused outside a scratch copy". A
  delayed trigger (`delayed_triggers::source`) looked its ability up on the face
  of the spell resolving, where the index named an ability of the spliced card
  instead, and `resolution_may_ask` decided whether a resolution may pause by
  looking only at the spell's own ability, so spliced text that asks ran on the
  committed state. `Resolution::text_of` now names the spliced card whose text
  is running, and `splice::text_may_ask` adds the spliced text to the question.
  The guards are `a_delayed_ability_in_spliced_text_is_the_spliced_cards` and
  `spliced_text_that_asks_a_question_pauses_the_resolution` in
  `vellum_rules_tests/tests/all/splice.rs`. No type yet ties an ability index to
  the face it indexes.

- **A delayed ability that carried no object still triggered.** Through the
  Breach with no creature put onto the battlefield put a trigger on the stack at
  the end step that sacrificed nothing, which neither oracle does.
  `delayed_triggers::instruction` created the ability even when "those", the
  objects the instruction before acted on, was empty; it now creates none. A
  delay that names its object another way, as Animate Dead's does, still creates
  it. The guard is the Through the Breach scenario "may put no creature onto the
  battlefield", run against XMage and Forge by `just card check`.

- **Shuffling a token into a library duplicated one card and lost another.**
  When a token copy of Darksteel Colossus was put into a graveyard, it was
  shuffled into its owner's library, and after the shuffle the library held a
  second Darksteel Colossus and one land fewer. Any effect that shuffles a token
  into a library had the same result, because a token stays there until
  state-based actions remove it. `rebind` in `vellum_kernel/src/zone.rs` dealt
  the card identities of every slot in the library anew, including the token's
  slot. A token slot keeps its "is a token" flag, so a card's identity dealt to
  it vanished with the token, and the token's identity dealt to a card slot
  became a card. `rebind` now leaves token slots out of the dealing. The guard
  is `a_token_copy_ceases_to_exist_instead_of_shuffling_a_card` in
  `vellum_rules_tests/tests/all/self_shuffle.rs`, which compares the library's
  card names before and after. No type separates token slots from card slots in
  a library.

- **Paying with more than 16 kinds of mana source panicked in `Large`.** The
  start screen still said "Dealing…" for good after choosing the Lands deck. The
  fair deal's playouts of that 61-card deck, which is dealt in `Large`, reached
  a payment where the payer controlled more than 16 classes of interchangeable
  source. `Sources::classes` holds any number of classes in `Large`, but `pay`
  in `vellum_rules/src/mana/rich/carry.rs` counted each class's taps in a
  `[usize; CLASSES]` array, sized for `Small`'s 16, and indexed it out of
  bounds. That count is now one entry per class. Every other `[_; CLASSES]`
  array in `mana/` counts extras (`Sources::extras`), which stay at 16 in every
  layout. Commit `b738a0ac25` exposed it by dealing 61-card decks in `Large`.
  The guard is `every_deck_on_the_start_screen_gets_a_fair_deal` in
  `vellum_session_tests/tests/fair.rs`, which runs the fair deal's playouts for
  every deck the start screen offers. No type yet separates a per-class table
  from a per-extra one.

- **A devour creature entered without asking what to sacrifice.** In a game
  whose only card that asks as it enters was the devour creature, casting it put
  it onto the battlefield with no counters, and its controller was never asked
  which creatures to devour. Whether a resolving permanent spell may stop for a
  question is decided by `enters_choosing` in
  `vellum_rules/src/replacement/mod.rs`, which kept its own list of the entering
  rewrites that ask. `Rewrite::Devour` was added to the capability list in
  `vellum_kernel/src/table/capability/face.rs` but not to that list, so the
  resolution ran on the state itself and `answer` took the first option, "Done".
  The engine tests missed it because their table also had a counter replacement,
  which lets every resolution ask. The kernel and both rules lists now read one
  method, `Rewrite::asks_as_enters`, and
  `devour_asks_in_a_game_with_no_other_question` in
  `vellum_rules_tests/tests/all/entry_choices.rs` plays devour in a table with
  no other card that asks.

- **Casting a spell with a stack of 1,000,000 Treasures never finished.**
  `pay_mana_with_stacked_treasure_tokens` in
  `vellum_rules_tests/tests/all/stack_creation.rs` spun at full CPU until the
  tip rounds killed it. `Sources::of` splits a stack of more than 255 tokens
  into classes of at most 255 that hold the same slot (`push_split` in
  `vellum_rules/src/mana/sources/split.rs`), up to 2,048 of them in a `Large`
  game. The plan search (`walk` in `mana/solver.rs`) treated each part as a
  separate class, so it tried every spread of the cost's three taps over 2,048
  parts, about 1.4 billion plans of the same mana. A plan now taps a part only
  once the part before it is full (`Sources::waits_for_part`, used by `walk` and
  by the rich path's `walk_class`), so each number of tokens tapped from a stack
  is one plan. Commit `9f90f9da8f` introduced it. The guard is that test, which
  every landing runs; no type can bound a search's size.

- **Abilities of the third seat and later named the wrong player.** In a game of
  more than two players, a triggered or activated ability controlled by `P2` or
  a later seat read back as controlled by `P0` or `P1`. `AbilityController` kept
  the seat in one bit. `TriggerInfo::subject` read every value from 2 up as a
  carried group, so a trigger about `P2` to `P5` lost its player. Both were
  sized for two seats, and only a `debug_assert!` noticed. The seat now takes as
  many low bits as `SlotId::PLAYERS` needs (one in `Small`, three in `Large`).
  Group handles start after the layout's seats, and replicated-cast codes sit at
  the top of its index type. Relayout moves both between layouts, so `Small`'s
  bytes and hashes are unchanged. The guard is
  `stack_records_name_every_seat_of_a_large_game` and
  `a_carried_group_widened_from_small_keeps_its_objects` in
  `vellum_kernel/src/seating/tests.rs`. Both encodings are now derived from
  `SlotId::PLAYERS`, so a change to the seat count changes them too.

- **Ancient Tomb under Yavimaya could not pay beside a priced mana ability.**
  With Ancient Tomb, Talon Gates of Madara and Wastes under Yavimaya, Cradle of
  Growth, the player could not cast a {2}{U} spell, though tapping the Tomb for
  {C}{C}, Wastes for Talon Gates' {1} and Talon Gates for {U} pays it. Commit
  `b681db9f80` plans the Tomb as two twin classes, {G} and {C}{C}, but the
  payability check of the payment's rich path (`pays_from_units_with` in
  `vellum_rules/src/mana/rich/mod.rs`), which covers abilities with a mana
  price, still read the pair as one mana of either kind (`capacity`). It now
  divides the Tomb between its two amounts as it divides Cavern of Souls between
  its two abilities (`Split::either_pays_price`). The same commit made the rich
  plan search tap the Tomb for either amount, which switched off its pruning by
  recolored mana and cost the `legacy-lands` deck seven times the median
  instructions per step. The search now taps the Tomb for {G} and taps it for
  {C}{C} only where it finds no plan otherwise. The guard is
  `legacy_lands_tomb_and_talon_gates_pay_together_under_yavimaya` in
  `vellum_search/tests/all/legacy_lands.rs`, which fails without either change,
  and `counts:champion` for the cost.

- **A 61-card deck could not be dealt.** The session dealt every new game in the
  `Small` layout, which holds 60 cards per deck, and refused any deck that did
  not fit (`Misfit::DeckTooLarge`), though a game that outgrows `Small` later
  already goes on in `Large`. The Lands main deck has 61 cards, so choosing it
  on the start screen left the app on "Dealing…" for good. `perturb::new_game`
  in `vellum_session` now deals in `Large` when `Small` does not fit and returns
  the state in its layout (`Dealt`). The guard is
  `every_deck_on_the_start_screen_deals_and_reaches_a_view` in
  `vellum_session_tests/tests/sessions.rs`, which deals each deck the start
  screen offers.

- **A stack of more than 255 lands under Mana Reflection stalled the game.**
  `real_big_mana_production_multicolor_payment_and_x_one_million_endless_one` in
  `vellum_cards` ended in `Stalled(Capacity)` with 500,000 Swamp tokens in one
  stack. The payment's rich path (`collect_extra` in
  `vellum_rules/src/mana/rich/terms.rs`), which reads sources whose mana an
  effect changes, had just begun counting a stack's tokens and returned `Full`
  for a stack whose count did not fit in the byte a plan counts with. A `Large`
  game cannot widen further, so it stalled. Such a stack now counts as 255,
  which never says it pays what it cannot, as a twin class's stack already did
  (`twin_count`). Commit `bfece76cf2` introduced it. The guard is that test,
  which a landing runs.

- **Ancient Tomb under Yavimaya, Cradle of Growth left a {C} floating after a
  payment.** Debug builds of legacy-eldrazi-aggro against legacy-lands panicked
  at the end of `pay_whole` (`vellum_rules/src/mana/pay.rs`) in 11 of 100 seeded
  games, because the payment left mana the plan had not expected. Release builds
  floated the {C}. Under Yavimaya every land is a Forest, so the Tomb taps for
  {G} with a Forest's intrinsic ability or for {C}{C} with its own.
  `read_source` (`mana/sources/production.rs`) read those two abilities as one
  source class, one mana of {G} or {C}. When a plan paid a {C} with the Tomb,
  the payment activated the only ability that makes {C}, which makes two. The
  same class also made the payability checks refuse costs that the Tomb's {C}{C}
  pays. `Sources::of` now plans such a source as two twin classes, one per
  amount (`amount_alternatives`, `CLASS_ALTERNATIVE`), which a plan taps for one
  or the other. The payment activates the ability of the amount its class makes,
  and the cached funds ask those classes (`Funds::pays_by_amounts`) where their
  single count says no. The guards are two Ancient Tomb scenarios under Yavimaya
  and the debug assertion in `pay_whole`, which seeded games of that pairing in
  `eldrazi_games_agree_with_the_references` reach. No type stops the class: a
  source class holds one amount by design.

- **+1/+1 and -1/-1 counters on one permanent did not cancel.** A permanent with
  both kinds kept both, because no state-based action implemented CR 704.5q ("N
  +1/+1 and N -1/-1 counters are removed from it"). No card in a deck placed
  -1/-1 counters until persist, which made the gap visible: a persist creature
  that returned with a -1/-1 counter and then got a +1/+1 counter still had a
  -1/-1 counter when it died, so persist wrongly did not return it again.
  `annihilate_counters` in `vellum_rules/src/sba.rs` now removes the pairs,
  checked only in a game whose cards place -1/-1 counters
  (`Capability::CounterAnnihilation`). The guard is the engine test
  `dies_keywords::persist_returns_again_once_its_counters_annihilate`. No check
  can find a state-based action that is missing everywhere;
  `just citations coverage` lists CR 704.5 subrules that no module declares, and
  CR 704.5q was among them.

- **Payability checks disagreed in games with Eldrazi Spawn tokens and Eldrazi
  Temple.** Debug builds of every legacy-eldrazi-aggro pairing panicked in
  `assert_sound` with "the payability prefilter disagrees with the reference"
  (or the sequence reference). Three bugs caused it. First,
  `reference_sequences` (`vellum_rules/src/reference/sequences.rs`) listed a
  stack of identical tokens, one slot standing for several permanents, as one
  permanent, so three Eldrazi Spawn tokens paid {1} there but {3} in the engine.
  It now lists each token of the stack, and `reference_outlets`, whose search
  taps one slot at a time, gives up on a stack. Second, the payment's rich path
  (`collect_extra` in `vellum_rules/src/mana/rich/terms.rs`), which reads
  sources under mana-change effects such as Badgermole Cub's, counted a stack as
  one source. It now counts the stack's multiplicity, as the payment that taps
  them (`mana_payment_sources`) already did. Third, under Yavimaya, Cradle of
  Growth, Eldrazi Temple taps for {G} or {C}, or for {C}{C} spent only on
  colorless Eldrazi. `capacity` counts a source whose two abilities differ in
  both kinds and amount as the smaller amount of either kind, so the prefilter
  and the cached funds said a Temple and a land could not pay Glaring
  Fleshraker's {2}{C}. `Sources::pays` and `Funds::pays_restricted_with` now try
  each way of tapping such sources (`Units::pays_with_either`). They were found
  by 100 seeded rollout games of each pairing with every reference check at
  every decision. The guards are the seeded test
  `eldrazi_games_agree_with_the_references` in `vellum_bench` and Eldrazi
  Temple's scenario under Yavimaya. No type stops the class: the references and
  the fast paths read the board separately by design.

- **A trigger whose source had phased out crashed the game as it resolved.**
  When Talon Gates of Madara phased out a Spirit token whose trigger was on the
  stack above an identical trigger, `same_trigger_again` compared the two
  sources' `State::signature`. `signature` read the derived characteristics of
  any object whose zone is the battlefield, but a phased-out permanent keeps
  that zone and has no derived characteristics, so `State::derived` panicked.
  `signature` now reads them only for an object that `Object::on_battlefield`
  says is phased in. The game was legacy-deadguy-ale against legacy-lands, found
  by 100 seeded rollout games of each Lucca deck pairing. No type stops the
  class: the zone and the battlefield index are separate fields. The guard is
  that games of the pairing now run, and `corpus_never_changes` in
  `vellum_bench` reaches positions of that pairing.

- **A shared-deck game rebuilt from a turn's beginning put cards in the wrong
  zones.** `Checkpoint::arrange` in `vellum_save/src/checkpoint.rs` rebuilt each
  side's graveyard and library on its own. In the shared-deck format both sides
  list the one shared graveyard and library, so the graveyard's cards were taken
  out of the library twice. The first library was also ordered before the second
  player's exile had been placed, and the cards put into the second player's
  hand, battlefield or exile went to the first player's, because a
  shared-library card that nobody has claimed belongs to the first seat. A
  Dandân save could not be rebuilt from any board after the first card reached
  the graveyard, and a rebuilt board gave the first player both hands. `arrange`
  now places the shared graveyard and orders the shared library once, after both
  sides' exiles, and claims each card a player takes out (`State::claim`). The
  guard is `every_shared_deck_board_rebuilds_as_it_was` in `vellum_session`,
  which rebuilds every board of a Dandân game and compares it with the record.

- **A card with no mana cost could be cast for {0}.** `option_sets` in
  `vellum_rules/src/casting/costs.rs` offered the plain cast of every face, so a
  face with `has_mana_cost: false` (Ancestral Vision, Living End, a suspend
  card) was offered from its owner's hand as if its cost were {0}. CR 118.6 says
  a missing mana cost is an unpayable cost, which only an alternative cost
  replaces (CR 118.6a). `option_sets` now refuses a set that pays no alternative
  cost for such a face unless the cast is already free, and a cast without
  paying the mana cost still works. The guard is the `no_mana_cost` engine
  tests, which check both the refused cast from hand and the free cast through
  an effect. Tests that build a spell face from `Face::EMPTY` must now say
  `has_mana_cost: true` (or use `Face::cost`) to be castable, as printed faces
  from the card store already do.

- **The payability reference check panicked on a stack of mana tokens.** In a
  `Large` game where a player controlled two identical Eldrazi Scion tokens held
  as one stack, the debug check `check_payments`
  (`vellum_rules/src/reference.rs`) failed with "the payability prefilter
  disagrees with the reference" for a `{2}{U}` cost. `reference_units` in
  `reference/payment.rs` counted one unit of mana per permanent and ignored the
  stack's multiplicity, so the reference saw two mana where the prefilter,
  correctly, saw three. The engine's payment was right; the checker was wrong.
  `reference_units` now pushes one unit per token in the stack. The guard is
  `every_lucca_pairing_finishes_a_seeded_game`, which plays every pair of the
  eight Lucca decks with invariants checked at every decision, and the reference
  check itself, which runs in every debug game.

- **A status the layers read did not refresh them when it joined another
  status.** `State::mark` and `State::unmark` in
  `vellum_kernel/src/memos/marks.rs` change a permanent's one `Memo::Marks` in
  place. Only `State::remember`, which writes a new memo, marked the layer
  results stale. So a creature that already had "doesn't untap during its
  controller's next untap step" and then became renowned or saddled kept its old
  layer results. A saddled Mount whose memo ended empty at end of turn kept them
  too, because the ended memo no longer held a status the layers read. Both now
  mark the layers stale when a status in `ObjectMarks::LAYER_INPUTS` is added or
  taken. No rule writes renowned or saddled yet, so no game reached the bug. The
  guard is the memo test
  `a_status_the_layers_read_makes_them_stale_as_it_joins_or_leaves_a_marks_memo`.
  A type cannot stop the class: any store that edits an entry in place must ask
  whether the layers read the entry.

- **A stack of 300 mana tokens paid for only 255 mana.** In a `Large` game,
  `Sources::of` in `vellum_rules/src/mana/sources.rs` gave a token stack's class
  a `u8` count, clamping the stack's multiplicity to 255, and merged a second
  stack into a class with a saturating add. A player with 300 Treasures in one
  stack, or two stacks of 200, could not cast a spell for X of 300. The
  payability prefilter in `mana/pool.rs` clamped the same way. A stack of more
  than 255 now forms several classes of at most 255 that hold the same slot and
  take no other source, `Class::has_room` takes the incoming count, and the
  prefilter counts the whole stack. The guard is the `mana_stacks` engine tests,
  which pay an X of 300 or 400 from one stack and from two stacks of rocks and
  of Treasures. A stack whose source also has a twin class (restricted mana or a
  sacrifice alternative) still counts as 255, which never says it pays what it
  cannot.

- **The cards a library look recorded depended on slot order.** When a look
  showed cards to a player without a pick (Flow State with only two cards left),
  `record_look` listed their faces in the bitboard's slot order, so the scenario
  trace differed when the deck's slots were numbered in reverse. The faces are
  now recorded top of the library first. The guard is the existing slot-order
  replay in `every_card_has_scenarios_and_they_pass`, whose Flow State scenario
  "takes the last two cards with both types" covers this case.

- **A player with 129 energy could not pay 33.** Variable counter payments
  sampled larger balances and truncated the maximum. The decision carries the
  whole range and the resolution checks the amount against the current balance.
  `Choice::in_range` checks both typed amounts and endpoint picks. The record
  writer and reader share `Asking::number_words`, so widening the game cannot
  change how many entries a payment occupies. Rules tests exercise both
  boundaries, full-width balances and widening between payments. The Wrath of
  the Skies scenario verifies that spending 33 of 129 leaves 96 energy.

- **Veil of Summer could not express both of its temporary game rules.** The
  card table gave each ability only one rule number. It now numbers each rule
  the ability can start. Veil's scenarios check that opposing counterspells and
  opposing blue or black targeting are restricted after it resolves.

- **An optional sacrifice asked for an answer even when no permanent could be
  sacrificed.** The interpreter now checks the same candidates it would offer
  for the sacrifice before it asks. Grist's scenario verifies that the ability
  returns to priority when only the opponent controls a creature.

- **A permanent could enter face down from the library despite Grafdigger's
  Cage.** The prohibition read the card's face-up characteristics before
  manifest turned it face down. Entry now checks the face-down card before
  applying enters replacements. The Abhorrent Oculus interaction also checks
  that manifest dread moves both looked-at cards to the graveyard when neither
  can enter.

- **The card table refused abilities that cost a chosen sacrifice.** Activation
  paid chosen parts before mana, which would remove a permanent that could
  produce mana for the ability. The mana planner now pays mana first and
  preserves a legal permanent to sacrifice afterward. The Elvish Reclaimer
  scenario uses one of two lands to pay both its mana and its sacrifice.

- **A permanent lost part of its mana payment when one color exceeded 255.** A
  spell that spent 256 red mana entered remembering only 255 red. The entry
  event narrowed the stored count to `u8`, and `Scene::spent_mana` also narrowed
  the counts before checking whether they could pay hybrid symbols. The entry
  event now uses the same count type as the memo, and the hybrid payment check
  uses the kernel memo API's `u32` counts. The test
  `mana_spent::a_permanent_remembers_256_red_mana_and_meets_its_hybrid_requirement`
  casts a creature in `Large` and checks both the permanent's mana memo and the
  resulting enters trigger.

- **A reflexive ability fired only once when two matching objects were
  created.** The trigger now counts each object affected by the preceding
  instruction, including tokens added by a replacement effect. Ajani's Doubling
  Season scenario checks that each token creates a separate damage trigger.

- **Replicate could offer payments the caster could not afford or omit payments
  they could afford.** The original mana cost and the replicate costs saturated
  when they shared a colored or hybrid symbol, and the cast stored its payment
  count in a byte. A rules test checks the offers, remaining mana and resolved
  copies around 255 and 256 payments, including a hybrid cost.

- **A spell on the stack lost its paid Replicate option.** The cast kept the
  count for the trigger but left the paid option out of the spell's stack entry.
  Casting records the option after payment, and cast triggers have space for the
  replicate bit in their copy of the paid costs. The session test plays the
  replicate scenario and checks the paid option in both players' stack views.

- **A delayed trigger could miss all combat damage batches.** Combat only
  produced batches when the game table advertised a listener, and the table
  omitted abilities that wait in the delayed-trigger store. The table now
  records their subscription when it is built. The Forth Eorlingas! scenarios
  exercise that subscription through a sorcery in both combat damage steps.

- **An ability could use its source's new-zone colors to bypass hexproof.**
  Moving the source ended the color effects that applied to it on the
  battlefield. The target check now reads the snapshot of that incarnation. The
  regression test changes the source to red, destroys it, and verifies that the
  pending ability still cannot target a creature with hexproof from red.

- **A permanent could not restrict its opponents' casting during its
  controller's turn.** The card table rejected conditional player rules, and the
  layer recompute did not read their conditions. The rules tests check priority
  on both turns and after the permanent leaves or loses its ability.

- **Tokens created together had to attack the same defender.** The engine asked
  one question for the batch. The rules tests give two tokens different targets
  and check the resulting damage to the player and planeswalker.

- **A delayed ability could remember a stack of identical tokens by one
  identity.** Large games now split the affected stacks when a delayed ability
  records its objects. The Mobilize rules test checks that the delayed sacrifice
  tracks both tokens after they entered attacking the same player.

- **A card with cycling that sacrifices a land could not be used in a game.**
  The card table rejected the chosen sacrifice even though the activation
  payment steps could pay it before discarding the card. The table now admits a
  mana-free cycling cost with one chosen sacrifice. The rules test
  `non_mana_cycling_requires_and_sacrifices_a_land_its_player_controls` builds
  the table and verifies that only the cycling player's lands can pay.

- **The interpreter offered optional discard with an empty hand.** It asked
  whether to discard before checking which cards the player could choose. An
  optional single-card discard now opens the chooser with a way to decline, and
  an empty hand skips the choice. Formidable Speaker's scenarios exercise the
  paths through the card and prompt checks.

- **A creature admitted by a free casting rule could be offered at instant speed
  for a different cost.** The casting scan could reuse its timing result for a
  paid cast, and the timing check treated any waived mana cost as the rule's
  cost. The scan now reuses only ordinary timing, and the flash permission
  requires `Castings::FREE` from the rule. The alternative-cost tests cover paid
  casts, printed alternative costs and free casts granted by another effect.

- **An optional sacrifice could take every token from a single stack.** When
  that stack is the only eligible choice, the payment now separates one token
  before moving it. The token-stack tests check that the rest stay on the
  battlefield and that paying prevents the effect.

- **Oubliette could move a chosen permanent before the other choices were
  made.** It now matches distinct permanents to the required types and
  sacrifices them together. The dungeon rules tests cover an artifact creature
  that can satisfy either requirement and a battlefield where only two types can
  be paid.

- **A mana-value casting restriction could omit lands represented by stacked
  tokens.** Large games can store several identical land tokens in one
  battlefield slot. Counting slots would lower the allowed mana value when a
  player controls those tokens. The casting check sums each slot's multiplicity
  and caches that total. The test
  `cast_limit_counts_each_land_in_a_large_token_stack` verifies the cast with
  70,000 lands in one slot.

- **Registering temporary attack prohibitions changed Dandân rollouts.** The
  combat requirements walker started running for the deck's printed attack
  restriction and added decisions. Temporary and printed prohibitions now share
  the attack restriction check. Dandân's `rollouts_never_change` test checks the
  complete decision count and outcomes.

- **An ability activated from hand could leave its source hidden.** The engine
  revealed the card only if the cost expressly required it. Activating the
  ability now reveals the card when it is announced. The hand-activation tests
  check the opponent's view while the ability is on the stack and verify that
  the ability cannot move the card after it is discarded.

- **The chooser could offer a costed mode that left too little mana for a
  required second mode.** Its search could count the first mode again on a spell
  that required distinct picks. The guard
  `costed_mode_offers_require_enough_mana_for_distinct_picks` checks that the
  cast is refused with insufficient mana and charges both mode costs on a legal
  cast.

- **The card table rejected hybrid convoke and spells that combine delve with
  convoke.** The casting steps could track generic and ordinary colored payments
  but had no record of the hybrid symbols creatures paid. They also checked
  delve and convoke independently. The guard
  `only_hybrid_choices_that_leave_the_spell_payable_are_offered` covers a
  payment in which an early tap can strand a later symbol.

- **A land played from a graveyard could panic during its entry choice or move
  within the graveyard when its entry cost went unpaid.** The choice looked up
  the land's owner, and the ownership invariant required an owner while the
  question was open. A land in a shared graveyard gains an owner when it leaves.
  The unpaid entry always moved the card to the graveyard, even if it was
  already there. The entry choice now asks the player playing the land, and a
  failed entry leaves a land in its graveyard in place. The land-play tests play
  a land that asks for a creature type from a shared graveyard and check that an
  unpaid land keeps its graveyard position and object identity.

- **A spell's announced X did not qualify it for mana-value cost changes.**
  Spell-cost filters read the printed mana cost with X set to zero. The X choice
  also stopped at the first unaffordable amount, so it could miss a larger X
  that unlocked a discount. The rules test
  `mana_value_discounts_can_make_x_payable_after_a_gap` checks that the discount
  uses the announced X and that the larger value can be chosen and paid for.

- **A cast trigger could run out of space remembering a spell's additional and
  alternative costs.** Adding replicate to the packed cost record moved the
  alternative costs into bits the trigger did not have. Replicate now checks the
  number of payments in `TriggerInfo.amount`, the same count the effect reads to
  make its copies. The packing of the other costs keeps its previous
  representation. The replicate tests cover the condition before the trigger is
  queued and after the original spell has left the stack.

- **Damage could panic while scanning shields in a game with 256 or more
  effects.** The shield scan counted every effect with a byte-sized index, even
  in `Large`, which can store more entries. The scan and the rules now keep the
  store's native index type. The guard is
  `a_shield_after_256_other_effects_still_prevents_damage`, which prevents
  damage with a shield beyond the byte-sized range.

- **Planning a creature spell could panic with Abundant Countryside untapped.**
  The mana planner counted the land's two mana abilities together when it built
  the supply, then subtracted one ability alone when it considered a token
  activation that would tap the land. It now uses the same `capacity`
  calculation to add and remove the land's contribution. The scenario “A
  creature payment can leave Abundant Countryside untapped” checks the payment
  plans with enough other lands to cast the creature.

- **A run of decisions the engine answered by itself had no bound.** In `next`
  (`vellum_rules`' `engine.rs`), a decision with one candidate, or a priority
  away from the player's stops, was performed before the check of
  `Limits::decisions_per_turn` and never counted, so a sequence of such
  decisions with nothing resolving between them could run without end: the
  mandatory-loop draw of rule 104.4b is checked only at resolutions. No game was
  seen doing this. Fixed: the budget check and `State::count_decision` come
  before the silent branch, so every decision counts. The guard is the rules
  test `silently_answered_decisions_count_toward_the_turn_budget`, which stalls
  a land-and-pass game on silent decisions alone.

- **Paying a spell's delve, convoke or improvise cost panicked with
  `derived read while dirty` when a cost-modifying permanent was on the
  battlefield.** Exiling cards for delve (`end_substitutes` in `vellum_rules`'
  `casting/parts.rs`) or activating a mana ability or tapping a creature during
  substitute payment dirtied the derived battlefield layer, and `pay_mana` or
  `substitute_options` then recomputed `total_cost` and read
  `permanents_with_derived` without refreshing layers first. Fixed:
  `end_substitutes` and `perform` refresh layers before calling `pay_mana` or
  `substitute_options`. The guard is the `derived read while dirty` assertion in
  `State::permanents_with_derived` exercised by `vellum_search`'s
  `a_sixty_card_game_round_trips_between_the_layouts`.

- **A permanent that names a card as it enters moved a game of large decks to
  the `Large` layout.** "As this enters, choose a card name" (Pithing Needle)
  built one decision holding every card name of the game (`catalog::decision`),
  so in a game whose decks hold more than 63 names the push past `OPTIONS`
  returned `Full` and the game went on in the slower `Large` representation.
  Only a resolving spell's choice of a name was asked in pages. Fixed: the
  choice made as a permanent enters is asked a page at a time through
  `catalog::entering_page`, both while a permanent spell resolves and while a
  land is played (`Pending::EnterChoosing` keeps the page), and
  `Rewrite::Choose` takes a filter of the names offered ("choose a nonland card
  name"). The guard is the engine tests in `vellum_rules`'
  `tests/named_entering.rs`, which name a card on the second page of an 81-name
  catalog in the `Small` layout, and the removal of `catalog::decision`, so no
  caller can build an unpaged catalog of names.

- **`Filter::ManaValueIs` in a target, effect or condition filter silently
  compared mana value against X (usually 0).** Only the cast-trigger matcher
  (`matches_cast` in `vellum_rules`' `stack/trigger/subject.rs`) evaluates the
  `Amount` inside `Filter::ManaValueIs`. Non-cast triggers, static `LayerSpec`s
  and `RuleChange`s already refused it, but nothing refused it in a
  `TargetSpec`, `Effect` or `Condition`, where `Evaluate::matches_x` read `x`
  instead of the amount. `CardDef::check` (`vellum_card`'s `check.rs`) now
  refuses `Filter::ManaValueIs` with `Malformed::ManaValueIs` (including in
  `TargetSpec` filters), and `GameTable` construction (`reads_mana_value_of` in
  `vellum_kernel`'s `filter.rs`) refuses any `Filter::ManaValueIs` that is not a
  single direct term of a cast trigger's subject with `TableError::ManaValue`.
  The guard is the refusal itself, tested by
  `mana_value_is_is_refused_outside_cast_trigger_subjects`.

- **A planeswalker that becomes a creature "during your turn" followed its
  owner's turns after another player gained control of it.** With Kaito, Bane of
  Nightmares under an opponent's control, Kaito was a creature on his owner's
  turn and a planeswalker on his controller's. A static ability whose condition
  compares "your" life total read its owner's life the same way.
  `vellum_kernel`'s `static_ability::holds` read "you" as `base_controller_at`,
  the controller before layer 2 (control-changing effects), because a condition
  on its own permanent that reads nothing of the layer results was settled
  before the layers ran. `reads_results` now says yes to `Condition::TurnOf` and
  to a comparison of `Amount::Life`, so such a condition is read as its effect's
  layer applies, and `holds` takes "you" from the new `LayerResults::you`, the
  controller after layer 2. The guard is the pair of tests
  `under_another_players_control_it_is_a_creature_on_that_players_turn` and
  `under_another_players_control_it_reads_that_players_life`, and the
  `LayerResults` trait itself: `NoResults`, passed for a condition settled
  before the layers, has no controller to give, so a new condition arm that
  reads "you" and is not routed to the layers panics in any test that reaches
  it.

- **A `PutIntoGraveyard` trigger did not fire in shared-deck games when a card
  entered the graveyard without a named taker.** In the shared-deck format,
  destroying or sacrificing a permanent, putting one into the graveyard as a
  state-based action, or moving a spell from the stack to the graveyard all ran
  `move_ordered` (`vellum_rules`' `replacement/event.rs`) with `SHARED = false`.
  Because `State::move_object` clears the owner of a card entering the shared
  graveyard before `trigger::match_event` runs, `graveyard::owner` returned
  `None` and the trigger never matched. `move_batch_with_reasons` now routes
  untaken moves through `shared::untaken` whenever the game listens for
  `EventKind::PutIntoGraveyard` and shares zones, and `shared::putters` records
  each moving object's `controller_or_owner` before the move. The guard is the
  engine test
  `in_the_shared_deck_format_non_taken_moves_into_graveyard_trigger_once`. No
  type can enforce that every zone-change entry point preserves a player for
  shared-graveyard triggers, so routing centrally in `move_batch_with_reasons`
  covers all untaken callers at once.

- **Nobody became the monarch when the creature that dealt the monarch combat
  damage died before the trigger resolved.** The monarch's ability "Whenever a
  creature deals combat damage to the monarch, its controller becomes the
  monarch" (`THE_MONARCH`, `vellum_card`'s `designations.rs`) names
  `Players::ControllerOf(Objects::TriggeredOn)`. `Scene::players` read that
  creature only where it was, so once it had died (a blocker's damage to a
  trampler, or a removal spell in response) the ability named no player. CR
  608.2h says the effect uses the creature's last-known information. A new
  capability, `Capability::ReadsTriggeringController`, is set for any ability
  that names the controller of what it triggered on; under it, a permanent that
  leaves the battlefield while such an ability waits or is on the stack keeps a
  last-known row (`keep_triggering_objects`, `vellum_rules`'
  `stack/trigger/look_back.rs`), and `Scene::players` reads the controller from
  that row. The guard is the test
  `a_creature_that_dies_before_the_monarchs_ability_resolves_still_makes_its_controller_the_monarch`.
  The class is any reference to an object an ability triggered on that is read
  after the object left. `Objects::TriggeredOn` has no type that separates "as
  it is now" from "as it last was", so each reader has to choose.

- **A permanent put onto the battlefield with a stun counter untapped as
  usual.** A card whose effect puts a permanent onto the battlefield "with a
  stun counter on it" (`PutOnto::counters` of `CounterKind::Stun`) did not set
  `Capability::Stun`, which `body_capabilities` (`vellum_kernel`'s
  `table/capability/body.rs`) set only for `Effect::AddCounters` and a granted
  keyword. In a game with no other stun card, the untap step never looked for
  the counter, so the permanent untapped on its controller's next turn. Counter
  capability discovery now runs through `vellum_card::walk`: exhaustive matches
  on `Effect` (`walk/effect.rs`) and `Rewrite` (`walk/ability.rs`) emit
  `Node::PlacedCounter(kind)` for every instruction or replacement that places
  counters, and `facts_read_by` (`vellum_kernel`'s `table/capability/facts.rs`)
  calls `counter_capabilities(kind)` in one place, so any new counter-placing
  variant must be classified at compile time. The tests
  `a_walk_meets_every_counter_kind_placed_by_effects_and_replacements`,
  `putting_a_permanent_onto_the_battlefield_with_a_stun_counter_enables_stun`
  and
  `putting_a_permanent_onto_the_battlefield_with_a_keyword_counter_enables_its_capabilities`
  verify both the walk and the resulting capabilities.

- **An emblem with a replacement effect, or with a rule that is not a player's,
  did nothing.** The card table checked an emblem's static layer effects
  (`check_emblem` in `vellum_kernel`'s `static_ability/emblems.rs`), but the
  game reads only an emblem's triggered abilities, layer effects and rules for
  players. A replacement effect on an emblem was never applied, and a combat
  rule such as "creatures you control can't attack" was added to the holder's
  player rules, where nothing reads it. The card table now refuses both, with
  `Unapplied::EmblemAbility`, so a card writer learns at once instead of seeing
  an emblem that does nothing. The guard is the refusal itself, tested by
  `a_table_refuses_an_emblem_static_the_layers_cannot_apply`.

- **A card chosen from a library to go on top in any order stayed where it
  was.** An effect that puts cards on top of (or on the bottom of) a library "in
  any order" (`LibraryPosition::TopAnyOrder`, used by Doomsday and Terminus)
  moves the cards that are elsewhere in one batch and leaves the owner to
  arrange the cards already in the library (`arrange_in_place`, `vellum_rules`'
  `zones/library.rs`). When those cards were one card or all alike, the function
  returned before moving anything, so a lone card chosen from deep in the
  library stayed at its depth. Doomsday hid this, because it exiles every other
  card afterwards. The function now asks nothing for such cards but still puts
  them at the top or bottom. The guard is the engine test
  `a_lone_card_chosen_from_deep_in_the_library_goes_on_top`. No type can catch
  the class, an early return that skips the move along with the question, so the
  guard is a test of the position the card ends at.

- **Sylvan Library did nothing when an opponent's Notion Thief replaced both
  extra draws.** With Notion Thief on the opponent's side, the Library's
  controller said yes to "you may draw two additional cards", both draws were
  replaced, and the rest of the ability was skipped: the one card drawn in the
  draw step was never chosen to be paid for or put back. "If you do" read
  `Condition::Did`, which is true only when the draw moved a card, but the
  ruling says that after a replaced draw "the rest of Sylvan Library's ability
  still happens". `may_instruction` (`vellum_rules`' `interpret/choices.rs`) now
  marks a may-draw the player agreed to as done. The scenarios
  `Sylvan Library under Notion Thief replaces both extra draws` and
  `Sylvan Library under Notion Thief puts back the one card drawn` guard it, and
  Forge plays both. No lint or type can state it: whether a replaced instruction
  counts as done is a rule of each card's wording, so the guard is a scenario.

- **Leyline of the Void exiled an opponent's token instead of letting it die.**
  The Leyline's replacement filter was "owned by an opponent", which matches a
  token as well as a card, so a token destroyed under the Leyline never reached
  the graveyard and Blood Artist and other "dies" triggers did not see it die.
  The card says "a card", and a token is not a card (CR 111.1). The filter now
  excludes tokens, and the renderer prints that filter as "a card". The scenario
  `a token still dies under Leyline of the Void and ceases to exist` guards it.
  No lint or type can catch it: a filter that is too wide still renders and
  plays, so the guard is a scenario that observes the token's death.

- **A room of a dungeon that put a card onto the battlefield panicked.** The
  Undercity's last room, Throne of the Dead Three, puts a creature card onto the
  battlefield. `put_onto_instruction` (`vellum_rules`' `zones/mod.rs`) read
  `Resolution::source` for every such instruction, but a room ability has the
  dungeon card for its card and no source object, so the game stopped with "an
  ability with a source". The instruction now reads the source only when it
  attacks or links the permanent, the two uses that need one. The guard is the
  type of `Resolution::source`, which now returns an `Option`, so every
  instruction has to say what it does without a source. Those that need one call
  `Resolution::needed_source`, which does nothing in a release build and stops a
  debug build at the instruction's line, and `CardDef::check`
  (`Malformed::NeedsSource`) now refuses those instructions at compile time in
  any dungeon room, emblem ability or designation ability. The integration tests
  in `engine/crates/vellum_cards/tests/sourceless.rs` also play every room of
  every dungeon, every emblem ability, and every player designation ability in
  `CARDS`, checking `vellum_exhaust::invariants` and ability coverage so any new
  sourceless ability exercises `Resolution::needed_source` in debug builds. The
  Undercity's scenario `Forge, Trap!, Archives and the Throne of the Dead Three`
  also plays the room.

- **A debug game stopped when a hand card supplied mana alongside sequential
  mana abilities.** The sequential payment reference counted only battlefield
  sources, so it disagreed with the solver when a card in hand supplied mana.
  Commit `93d37769ae` counted that mana for the final cost; the reference now
  also lets it pay the price of another mana ability.
  `sequence_reference_counts_mana_from_a_card_in_hand_once` guards the
  reference, and the recorded session replay checks it against the solver in a
  game with sequential mana abilities.
  `hand_mana_can_pay_the_price_of_a_mana_ability` guards payments that must
  activate a priced source first.

- **A land with two mana abilities of different amounts stopped a debug build.**
  The mana solver's `read_source` (`vellum_rules`' `mana/sources/production.rs`)
  asserted that every mana ability of a permanent makes the same amount. Ancient
  Tomb ({C}{C}) under Urborg, Tomb of Yawgmoth, which makes it a Swamp that also
  taps for {B}, made two amounts, so the asserting build panicked while the
  oracle scenarios were generated. The class now takes the smaller amount of the
  union of the kinds and is a class of its own, which never says a source pays
  what it cannot. The guard is the generated scenarios of Ancient Tomb played in
  `just card check`; the solver then pays at most one mana from such a land,
  which is safe but not exact.

- **Replacing Ancient Tomb's mana also removed its damage.** The mana solver
  added the replacement product directly and skipped the rest of the mana
  ability. The solver and manual activation now resolve the remaining
  instructions after adding the replacement mana. The Damping Sphere and Wild
  Growth scenario checks the mana payment and the life total against both
  oracles.

- **Doubling land mana could skip a replacement or remove the choice of order.**
  The engine checked the threshold against the original amount and folded all
  multipliers into one product. It now reevaluates the unused effects after each
  replacement and offers the affected player a choice when the order can change
  production. The Damping Sphere and Mana Reflection scenarios check a land that
  starts at one mana and both orders for a land that starts at two. The payment
  tests also check that the solver can use the larger outcome.

- **A delayed "whenever a creature enters" ability could trigger on a discarded
  creature card.** The delayed-trigger store is offered every event that has a
  kind, and the trigger matcher's arms for "enters" and "discards"
  (`vellum_rules`' `stack/trigger/mod.rs`, `fires`) matched any zone change: the
  table's listeners are indexed by kind, so a permanent's ability never saw the
  wrong event, but a delayed one did. A creature card discarded while "until end
  of turn, whenever a creature enters" waited triggered it. `Event::matched`
  (`vellum_kernel`'s `event/matched.rs`) now classifies each event once into a
  typed `MatchedEvent` carrying only the fields valid for its `EventKind`, and
  `ClassifiedTrigger::classify` (`vellum_kernel`'s `listener/classify.rs`)
  groups each `TriggerEvent` under the single `EventKind` that
  `listener::listens_to` indexes it under. `fires` matches `MatchedEvent`
  exhaustively and pairs each arm only with the `ClassifiedTrigger` variant for
  that kind, and `delayed::match_delayed` filters delayed triggers by
  `EventKind` before matching them. The tests
  `a_delayed_enters_ability_ignores_a_creature_card_put_into_a_graveyard` and
  `zone_change_classification_separates_enters_discard_and_graveyard` verify
  both the delayed-trigger behavior and zone-change classification.

- **A spell cast free under a rule paid an escape cost instead.** `Castings`
  (`vellum_card`'s `cost/casting.rs`) keeps the face's options in its low bits
  and the granted escape in a bit defined as `1 << Castings::MOST`. Lowering
  `MOST` to make room for the new `Castings::FREE` bit moved the escape bit onto
  it, so a free cast from hand asked for three cards to exile from the
  graveyard. Both bits are now written at fixed places, and a `const` assertion
  beside the type checks that the options, `FREE` and `ESCAPE` each have their
  own bits.

- **A fifth source of restricted mana stopped the game even in the large
  layout.** `restricted_classes` (`vellum_rules`' `mana/sources.rs`) counted the
  sources against the small layout's limit of four with a plain counter and
  returned `Full` past it in every layout, so the game switched to the large
  layout and failed there the same way. The count is now a queue of the layout's
  own kind, which grows in the large layout, as `discarded-push` expects of
  every bounded list. The guard is the engine test
  `a_fifth_restricted_source_is_full_in_small_and_pays_in_large`; no lint can
  tell a counter compared with a capacity from any other number.

- **Putting creatures on the bottom of their owners' libraries in an order the
  owners choose panicked in a debug build.** `Effect::asks` listed only
  `LibraryPosition::TopOrBottom` as a library placement that asks a question, so
  an ability with the new `TopAnyOrder` or `BottomAnyOrder` placement did not
  declare that it pauses. The debug assertion in `Resolution::answer` ("a body
  asked a question without declaring that it pauses") is the guard that caught
  it, and the engine tests in `tests/choose_cards.rs` play each placement
  through a real resolution.

- **A spell could fail while announcing divided damage to nine or more
  targets.** The target list grew when the engine switched to its large layout,
  but damage shares and target legality still used eight places. Per-target
  storage now follows the layout. The regression retries the ninth pick in the
  large layout, resolves nine and ten recipients, and checks that an illegal
  target loses only its own share. The class is also watched by the `crowded`
  tests in `vellum_search` (`tests/all/crowded.rs`), which play large-layout
  games that start with more than 255 permanents, so a fixed limit of the small
  layout that any of their cards reaches in the large layout stalls them.

- **A modal spell skipped independent instructions in a mode whose target was
  illegal.** Target legality determines whether the whole spell resolves. If it
  does, the interpreter runs each chosen mode with only its legal targets. The
  regression checks that a targeted mode still gains life after its target
  leaves, and that another mode can still affect its legal target.

- **A scenario reported no mana from activating a copy of Chrome Mox.** The
  scenario runner could pass priority into the next step and empty the pool
  after the ability resolved without a color choice. The runner now stops at the
  activating player's next priority. The Chrome Mox scenarios check that the
  original and its copy each make the color of the card they exiled.

- **A delayed trigger for the next turn's upkeep could fire in an extra upkeep
  of the current turn.** The trigger vocabulary now distinguishes the next step
  from that step on the next turn. The regression adds an upkeep to the turn
  that creates the trigger and checks that the effect waits for the next turn.

- **A combat damage trigger could not refer to the damaged player.** The card
  validator rejected `that_player()` even though the trigger stored the damage
  recipient. Ragavan's scenarios verify that the ability exiles the damaged
  player's top card and leaves its controller's library alone.

- **Players could not activate an ability by discarding a chosen hand card or
  exiling cards from their graveyard.** The card table rejected both costs on
  abilities even though the shared payment steps could choose and move the
  cards. The table now validates costs shared by spells and abilities through
  the same match in `payable::supports`. Rules tests check which cards can pay
  and where they go. The session test cancels an activation while its payment is
  pending and checks that the cards and replay return to the original priority.

- **A mana payability check could lose units above its bucket's capacity.** The
  solver clamped a bucket on the assumption that every generic cost fit in a
  byte. It now checks the plain supply bound against the layout capacities and
  counts combined rich supplies in wide buckets. The width regression checks a
  generic cost of 65,536 backed by floating and restricted mana.

- **A creature spell could fail its mana check when a source also made mana by
  sacrificing itself.** The cached restricted scan took the source's tap mana
  out of a bucket that held its tap and sacrifice options together. It now takes
  the unit from the bucket the cache used. The payment regression checks the
  same cost with the source included and excluded.

- **Reanimate returned a creature without costing its caster life.** The
  battlefield-entry instruction moved the target without saving its last-known
  information. It now records the target's characteristics before the move. The
  differential scenarios check picks from either graveyard and a creature that
  enters as a copy with a different mana value.

- **A mana ability could not charge mana and sacrifice its own source.** The
  table treated mana prices and self-sacrifice as separate cost shapes. The rich
  solver now pays the price from other sources or the pool, and standalone
  activation keeps the original source through the color choice. The payment
  tests compare spell payability against the reference solver and check that the
  sacrifice triggers a draw after the mana ability resolves.

- **A spell with several X symbols could pass a mana-value filter it should
  fail.** The stack query and printed-face filters used byte arithmetic. The
  queries now count all symbols in a wider integer and check capacity when an
  effect stores the result. The width regression checks a spell with mana value
  301 against a filter and an effect amount.

- **A rich mana payment could omit a plan that used more than 255 symbols of one
  color across the spell and its mana abilities.** The source walk used the
  clipped color counts to limit how many sources it tried. It now keeps the full
  mana total and checks every price against the pool in activation order.
  `WalkCost` updates the exact total and the representable symbols together from
  each cost. The source walk requires that value, so callers cannot supply a
  total computed from the clipped symbols. The payment regression compares
  positions with 256 and 257 blue mana available for a spell and the ability
  that makes its white mana.

- **A kicked spell could miss its cast trigger.** The trigger checked the paid
  costs of a permanent, but its source was still a spell. A trigger of the spell
  being cast now keeps the costs from the cast event and reads them again at
  resolution. The regression in `vellum_rules_tests/tests/all/triggers.rs`
  checks kicked and unkicked casts and resolves the ability after the source
  spell is countered.

- **A stolen transforming Saga could return to the wrong player.** The only
  transformed return instruction put the new permanent under the card owner's
  control. `Effect::ReturnTransformed` carries the controller choice and uses
  the same validation and dispatch for either choice. The
  `return_transformed_under` builder names the player who will control the
  permanent. The Saga rules tests and the Era of Enlightenment scenarios check
  that a stolen Saga returns under its chapter ability's controller and that a
  single-faced copy stays in exile.

- **A copy could not inherit haste from a copy exception on a back face.** The
  exception path expected granted abilities to come from a front face. Keyword
  copy exceptions now add the keyword directly to the copiable values. The
  regression in `vellum_rules_tests/tests/all/delayed.rs` creates a copy from a
  back face, removes the token's abilities, and checks that a further copy still
  has haste.

- **A delayed sacrifice could leave a token behind after a token doubler.** The
  delayed ability saved only the first token from the creation instruction. It
  now uses `State::delay_trigger`, which takes the full set, captures each
  incarnation and stores one trigger. The Kiki-Jiki scenario and the regression
  in `vellum_rules_tests/tests/all/delayed.rs` check that the end step
  sacrifices both tokens.

- **An Eldrazi Spawn could not pay for a spell or ability.** The table required
  a tap cost on mana abilities that sacrificed their source, and the solver
  checked whether each source could tap. The engine now checks the actual cost
  and counts the source as spent. The regression in `tests/sacrifice_mana.rs`
  creates a Spawn token and spends or floats its colorless mana while the token
  is tapped or newly controlled.

- **A flying counter left a creature able to be blocked by a ground creature.**
  Counter placement recorded the marker, but layer 6 never applied its ability.
  Keyword counters participate in layer 6 at their own timestamps. The
  `continuous::layers::stored` module queues counter grants and resolved effects
  together, deriving the layer from each change. The combat regression in
  `tests/many_layers.rs` checks blocking after placement, ability removal,
  another placement of the same kind, and removal of the last counter.

- **A Scute Swarm landfall trigger lost Phantasmal Image's copy exceptions.**
  When the Image sacrificed itself before landfall resolved, the trigger copied
  the Swarm's printed definition. The engine now keeps the source's copiable
  values when it leaves with a copy ability pending. The Scute Swarm interaction
  scenario checks that the token is an Insect Illusion and sacrifices itself
  when targeted.

- **A colored activation could panic after losing permission to spend any
  color.** The engine converted its mana requirement to generic before the
  player chose mana abilities. An outlet could then sacrifice the only
  permission provider, or the activation could remove its qualifying counter
  before spending mana. Payment now keeps the printed symbols, checks permission
  after the chosen mana abilities run, and spends the mana before removing a
  counter required by the activation. The payment tests cover off-color funding,
  sacrifices with and without white mana, self-sacrificing mana sources, and
  removal of the last qualifying counter.
  [Fixing commit](https://github.com/thurn/vellum/commit/28c3b20a339f325bc5a02d08c00233cb5113434d).

- **Auto Tap stopped the client from building after it landed on staging.** The
  fixed-cost planner still passed a bare plan to `outlook` after the shared
  scorer changed to take a `PlanRef`. The planner now uses `PlanRef::plain` for
  these payments. A compiler check on the combined staging revision catches the
  mismatch. The earlier landing check ran before the two changes were combined.

- **A text change made granted abilities disagree on which land type they
  named.** Mana payment used the grantor's wording, while triggers and
  activations used the text of the permanent that gained the ability.
  `State::ability_words` now reads the grantor's wording for permanent grants,
  the wording captured when a resolved effect began for its grants, and the
  original card's printed wording for lent abilities. Activated and triggered
  abilities keep their wording for the stack. The regression in
  `tests/grants.rs` changes the same word on the grantor and on the holder,
  checks mana, targeting, and the static effect, and resolves a trigger after
  its grantor leaves. A second regression activates one of two versions of the
  same grant, removes its grantor, and checks that the resolving effect still
  finds the lands the selected version names. In checked games,
  `reference::grants` also compares each granted ability's wording with its
  source's wording, counting separately when two instances of the same grant
  have different wording.
  [Fixing commit](https://github.com/thurn/vellum/commit/bb270c2368175433d90033773c4df3cb9c6f6728).

- **A spell could be ruled unpayable when one mana ability made more than 255
  mana of a kind.** The rich mana solver treated overflow while combining the
  ability's product and triggered mana as the end of enumeration. The solver now
  returns `Full` and uses the layout's mana width for evaluated products and
  payment plans. A regression in `vellum_rules_tests/tests/all/payment.rs`
  checks overflow from multiplication and from a triggered addition, then pays
  the cost after widening. The session regression in
  `vellum_session_tests/tests/promotion.rs` activates Cabal Coffers at priority,
  checks that promotion preserves all 256 black mana and reports the activation
  once, then casts a spell from that pool.
  [Fix](https://github.com/thurn/vellum/commit/bdf0961d75f377ccf0546453665294a64d577fee).

- **Wild Growth added mana when Reflecting Pool produced none.** The mana solver
  and priority activation counted fixed bonuses after a tap even when the
  activated ability made no mana. Both kinds of mana trigger now require
  production under CR 106.12a, and the independent payment reference checks the
  same rule. Wild Growth's rules-library scenario checks whether the Pool's
  controller can cast a spell that costs `{G}`. The priority activation test in
  `vellum_rules_tests/tests/all/payment.rs` checks the mana pool after the tap.

- **Players could not choose which mana a filter land produced at priority.**
  The standalone activation took the first kind from each product term. The
  priority list also dropped a filter land's unpriced tap ability because the
  plain solver skips sources with priced abilities. Each tap ability is now
  offered separately on those sources, and the existing mana-choice prompt
  carries the rest of the product through each answer. The priority payment
  tests cover every split, single choices for uniform products, and the
  triggered mana that follows. The Reflecting Pool rules-library scenario
  verifies that a player can choose blue beside an Island and a Plains. The
  scenario runner stops at the priority that follows the mana choice so the
  assertion reads the pool before the step ends.

- **A payment could sacrifice a Treasure even when lands could pay.** When a
  mana effect changed the Treasure's output, the solver ignored its sacrifice
  when comparing plans and when checking whether the spell's other costs could
  still be paid. A replacement plan could also inherit the score of the plan it
  replaced. The solver counts sacrifices from both plain and rich sources.
  `RankedPlans` owns the rating cache and updates it with every replacement. The
  casting tests in `vellum_rules_tests/tests/all/payment.rs` check that lands
  can pay without losing the Treasure, that it can only pay one part of a
  spell's cost, and that the solver uses the replacement plan's score to drop a
  redundant sacrifice.

- **A game could stall again after widening when it doubled counters.** A
  counter replacement still took a byte, so placing 432 counters returned `Full`
  in both layouts. Combat damage and trigger amounts also lost precision, and
  the mana solver read only the first 255 mana of each kind. Counter proposals,
  numeric triggers, combat damage and mana payments now keep the layout's widths
  from evaluation through application. The tests in
  `vellum_rules_tests/tests/all/widths.rs` check the resulting quantities on
  both layouts. A seeded game attacks six times with Kalonian Hydra and Doubling
  Season in `vellum_search/tests/all/outgrow.rs`. The session test
  `combat_replays_wide_counter_replacements_after_promotion` starts in `Small`,
  widens during the first attack trigger, and checks that each attack adds
  counters once and deals its full damage.

- **A paid attack offered a band its controller could not afford, and wide
  boards could stall while attackers were being chosen.** Joining a band skipped
  the target choice that checks the cost of attacking a player. The search for
  legal attackers also treated more than twelve mana creatures as a capacity
  error. Joining a band now checks what its target would cost with the joiner
  included. The search counts interchangeable mana sources and bounds each
  branch by the most requirements it could obey. Regression tests in
  `vellum_rules_tests/tests/all/combat/attack_cost.rs` play a band under an
  attack cost and finish a declaration with thirteen mana creatures available.

- **A text change to "Plains" rendered as "Plainses".** After Magical Hack
  changed Dandân's "Island" to "Plains", its trigger read "When you control no
  Plainses, sacrifice this creature." `render::words::plural` added "es" to
  every noun ending in "s", and the subtype "Plains" is its own plural. Fixed:
  "Plains" is listed with the other subtypes that take no plural ending. Guard:
  a render test in `vellum_card_text`'s `render/tests.rs` reads Dandân through
  the change. No type can say which nouns are their own plural, so the list is
  the guard, and `data/card-text-allowlist.json` shows any rendered text that
  changes.

- **Casting a spell asked how to pay when tapping lands covered the cost.** With
  an Island and Svyelunite Temple on the battlefield, casting Dandân (`{U}{U}`)
  under the smart stops showed the "Pay {U}{U}." prompt. The engine offered two
  plans, tapping both lands or sacrificing the Temple for `{U}{U}`, and
  `vellum_session` paid without asking only when no plan sacrificed a permanent,
  so the second plan forced the prompt. Fixed: the session pays with the first
  plan that keeps every permanent and the player's life, and asks only when
  every such plan costs life and another sacrifices a permanent. Guard:
  `vellum_session_tests`'s `tests/payments.rs` replays the report's game to just
  before the cast and casts Dandân, and a scenario checks that exact stops still
  offer both plans.

- **An ability that sacrifices its own source was offered when its mana could be
  paid only before the sacrifice.** In a fuzz game, the player controlled The
  Surgical Bay (`{1}{U}`, `{T}`, sacrifice it: draw a card), Reflecting Pool and
  lands that make no blue mana. The ability was offered, and its payment
  panicked with "a spell offered is payable". Reflecting Pool can make `{U}`
  only while the Bay, a land that could produce it, is on the battlefield. The
  payability check reads the sources with the Bay still there, which matches the
  rules (CR 601.2g lets the player activate mana abilities before paying costs),
  but `parts::pay` paid an ability's tap and sacrifice before its mana, so the
  Bay was gone when the mana plans were made. Fixed: an activation pays its
  source's own sacrifice after its mana (`parts::pay_removing_source`), and
  every mana path for an ability, the outlet paths included, excludes the source
  its cost taps or sacrifices (`spent_by_entry`), as the payability check
  already did, so no outlet sacrifices the source before its cost does. A
  sacrifice of another chosen permanent is still paid before the mana. Guard:
  the scenario "Reflecting Pool pays The Surgical Bay's {U} before the Bay is
  sacrificed" in `the_surgical_bay.rs`. The scenario "Krark-Clan Ironworks
  cannot sacrifice the Wheel to pay the Wheel's {5}" in `flamecast_wheel.rs`
  guards the outlet paths. The debug assertion in `pay_mana` catches the class
  in `just fuzz`.

- **The ability payment reference used the plain funds in a game with priced
  mana.** With Agatha's Soul Cauldron (which makes `check_ability_payments` run)
  and an opponent's Mana Flare, `just fuzz` reported "the cached funds disagree
  with the reference for an ability" for a `{2}` cost the player's eleven
  untapped lands could pay. Under Mana Flare no land is a plain source, so
  `Funds::pays` saw only the pool. The engine offers abilities with
  `Funds::pays_for`, which falls back to the rich path, but the check compared
  `Funds::pays`. Fixed: the check compares `pays_for`, as the spell and sequence
  checks already did. Guard: the scenario "Lands under an opponent's Mana Flare
  pay a creature's ability" in `agathas_soul_cauldron.rs`, which fails with the
  old comparison; the three checks now call the same function.

- **The combat reference ignored Mana Reflection when it priced an attack.**
  Under Propaganda with Mana Reflection on the battlefield, one Island makes
  `{U}{U}`, which pays `{2}` for one attacker. The engine offered the attacker,
  but `just fuzz` reported "attack candidate disagrees with enumerating
  reference": `reference::combat` counted one unit of mana per untapped source
  (`reference_units`), which cannot say what a change to mana or a priced mana
  ability makes. Guard: combat, spell and convoke or improvise payments now use
  `reference_payment`. It selects the sequence reference in games with
  `PricedMana` or `ManaChanges` and keeps the source scan for the unit matcher
  private. The scenario "under Mana Reflection one Island pays for an attacker"
  in `propaganda.rs` exercises the combat caller.

- **The outlet search's quick bound counted a creature for one outlet only.**
  With Phyrexian Altar ("Sacrifice a creature: Add one mana of any color"),
  Springleaf Drum ("{T}, Tap an untapped creature you control: Add one mana of
  any color") and one creature, `{W}{W}` was reported unpayable, though the Drum
  can tap the creature for `{W}` and the Altar can then sacrifice it for another
  `{W}`. Before searching, `mana::rich::outlets::pays_through_outlets` gives up
  if the cost is unpayable even with every permanent an outlet could take turned
  into its outlet's mana. That bound counted each permanent for one outlet, but
  a permanent can be tapped by one outlet and then sacrificed to another. Fixed:
  the bound counts each permanent once for the best outlet that taps it and once
  for the best one that sacrifices it. Guard: the seeded test
  `outlet_payments_agree_with_the_reference_on_200_seeded_boards` in
  `tests/outlet_payment.rs`, which compares the search with the brute force
  `reference_outlets`.

- **A spell that costs nothing offered to sacrifice to an outlet.** With
  Krark-Clan Ironworks on the battlefield, casting Ornithopter (`{0}`) asked a
  payment question offering the empty plan or sacrificing an artifact to the
  Ironworks. The payment by plan with outlets (`casting::outlets::pay_mana`) was
  entered for every cost, and a cost of nothing is still payable after any
  outlet activation, so every outlet passed the test for being offered. Fixed:
  `casting::steps::pay_mana` takes the outlet path only for a cost that is not
  zero. Guard: the Krark-Clan Ironworks scenario "An artifact sacrificed to the
  Ironworks pays Mana Tithe's {1}", which casts Ornithopter with the Ironworks
  out and fails on a question it did not script.

- **Restricted mana abilities missed live mana changes under Mana Flare.** With
  Mana Flare, Cavern of Souls naming Elemental, and `{U}` in the pool,
  Flickerwisp (`{1}{W}{W}`) could not be cast and `just fuzz` reported "the
  payability prefilter disagrees with the reference for a spell". Where a spell
  could be cast, its payment ended with one more mana in the pool than its plan
  left, and the debug assertion after `mana::pay` failed in three fuzz tests,
  because Mana Flare's mana for the Cavern was never planned. When a permanent
  matched a live mana-changing effect (`has_extra_mana`), `Sources::of` still
  added its restricted mana ability to `classes` without applying the mana
  change, while `collect_extras` skipped restricted abilities
  (`a.spend().is_some()`) and put only the permanent's unrestricted abilities in
  `extras`. That both dropped Mana Flare's extra mana on the restricted ability
  and split one permanent across `classes` and `extras` without a twin link.
  Fixed: a permanent handled by `extras` is omitted from `restricted_slots` and
  its accepted restricted abilities are collected into `extras` with their own
  terms marked restricted (and carrying their rider) while triggered extra mana
  stays unrestricted; `reference_sequences_with` also keeps restricted mana out
  of the unrestricted pool that can pay priced mana abilities. Guard: the
  scenario "Cavern of Souls under Mana Flare makes two mana for the chosen type"
  in `mana_flare.rs`; the three scenarios in `cavern_of_souls.rs` that pay with
  the Cavern under Mana Flare beside Gold Myr, beside a Swamp and for a kicker,
  one for each payment path the fuzz positions took; and `check_spell_payments`
  in `just fuzz`. Fixed in `b1da719bb`.

- **A reflexive ability triggered when its intervening condition was false.**
  The interpreter checked what the resolving ability did but queued the
  reflexive trigger without checking the trigger's own condition. It now uses
  the ordinary trigger queue's condition check after refreshing the layers. The
  reflexive integration tests check that a false condition prevents the trigger
  and that sacrificing the qualifying permanent in response stops the ability
  from taking effect.

- **A reflexive trigger's condition read stale layer results.** In a fuzz game
  with Painter's Servant on the battlefield, a creature-card exile out of a
  graveyard that a permanent reads made the layer results stale. The reflexive
  condition "a creature card was exiled this way" then read a controller through
  `State::derived` and hit the debug assertion "derived read while dirty".
  `delayed_triggers::reflexive` now calls `layers::refresh` before it reads a
  condition. Guard: the existing debug assertion, which the search test
  `a_color_given_in_every_zone_shows_nothing_hidden` hit once Agatha's Soul
  Cauldron was in the fuzz pool. No lint can say it, because the stale read is a
  runtime ordering property of each instruction.

- **A free cast offer read stale rule changes.** In a fuzz game with Agatha's
  Soul Cauldron on the battlefield, Knowledge Pool exiled a spell "with this
  artifact". The Cauldron's static ability reads the cards exiled with an
  object, so that exile made the layer results stale, and the offer to cast one
  of the Pool's cards then checked the casting timing through `State::rules_for`
  and hit the debug assertion "rules read while dirty".
  `casting::start::offer_spell`, which every "you may cast" instruction goes
  through, now calls `layers::refresh` before it finds the options. Guard: the
  Knowledge Pool scenario "The offer follows an exile that the layers read", and
  the existing debug assertion. No lint can say it, for the same reason as the
  reflexive trigger's stale read above.

- **A stopped game's view read stale rule changes.** In a shared-deck fuzz game,
  the human's last answer passed priority into the cleanup step, whose
  turn-based actions changed a layer input, and the harness then stopped the
  game. The session drew the stopped game's view straight from the state `apply`
  left. The view counts each player's land plays through `State::rules_for`, and
  the layer results were still stale because only the next `next` would refresh
  them, so it hit the debug assertion "rules read while dirty". `apply` and
  `apply_decided` now refresh the layers before they return, so every state a
  caller holds between answers is current. Guard: the replay test
  `the_shared_game_that_read_stale_player_rules_replays` and the existing debug
  assertion. No lint can say it, for the same reason as the reflexive trigger's
  stale read above.

- **A card in hand with a mana ability was refused while its ability was
  offered.** In a shared-deck fuzz game, a player who floats mana held Simian
  Spirit Guide ("Exile this card from your hand: Add {R}.") without the mana to
  cast it. Priority offered its mana ability, but `refusal` reported the card as
  refused for want of mana, so a click on it would have been rejected. The
  refusal reference failed with "a card offered at priority was also refused".
  `refusal` accepted a card whose activated ability works from the hand
  (cycling), but it did not accept one whose mana ability did. It now also
  accepts a card whose hand mana ability priority offers
  (`mana::offered_in_hand`), which uses the same conditions as the option.
  Guard: the replay test `the_shared_game_that_offered_a_refused_card_replays`
  and the existing refusal reference.

- **The sequence reference failed games with many lands under Mana Reflection or
  Mana Flare.** With Mana Reflection and seventeen lands, `just fuzz` reported
  "the cached funds disagree with the sequence reference" for a `{C}` probe that
  no permanent could pay. Under Mana Reflection every land is a source the
  solver's classes cannot describe, and with more of them than the `Small`
  layout holds, `Sources::of` is `Full` and `Funds::pays_for` answers yes on
  purpose, so that the payment's own scan moves the game to `Large`.
  `check_sequences` held that answer to the reference anyway. The layout filled
  because `collect_extra` merged lands of one card into one source only when
  `makes_card_mana` held, which no permanent does while a mana-changing effect
  or Urborg, Tomb of Yawgmoth is in play, so each land was a source of its own
  and seventeen were more than `Large` holds too: the game then stalled. Fixed:
  permanents of one card with the same activations merge, since each activation
  names the ability it activates and applies the effects that change its mana,
  and `check_sequences` skips a position where the prefilter finds the layout
  full, as the other payment checks already did. In the same games the reference
  listed one starting pool for every combination of each two-color land's output
  under Mana Flare, doubling with each such land, until a fuzz game ran for an
  hour. It now keeps each starting pool once, sorted. Guard: the scenario "Mana
  Reflection with seventeen lands of seven cards". No scenario reaches the skip
  on a full layout, which needs seventeen mana sources of different cards that
  the one-tap reference can read, and no check catches a slow reference except a
  fuzz run that does not finish.

- **A convoke spell that needed Mana Flare's extra mana was not offered.** With
  Mana Flare, one Mountain and two creatures, Stoke the Flames (`{2}{R}{R}`,
  convoke) could not be cast, though the Mountain makes `{R}{R}` and the
  creatures pay the `{2}`. Mana Flare makes every land a source that the
  solver's plain classes cannot describe, and `Funds::pays_with_objects`, which
  decides whether a convoke or improvise spell can be paid, counted only plain
  sources. Its reference (`reference_pays_with_objects`) was wrong the other
  way: it counted one mana per land and no extra mana, so the two disagreed in
  `just fuzz` whenever a player held such a spell under Mana Flare. Fixed: where
  the plain count says no in a game with priced mana abilities or mana changes,
  `mana::rich::pays_with_objects` tries the payment in sequence, with the tapped
  objects' units paying only the cost and never a price. In such games the
  reference tries every set of objects against every sequence of mana abilities
  (`reference_sequences_with`). Guard: the scenarios "Mana Flare's mana and two
  creatures pay for a convoke spell" and "A convoke spell under Mana Flare". The
  class is a fast path that a newer rich path did not reach; the references
  catch it only where a fuzzed game happens to hold both cards.

- **A mana ability lent by a lending card did not make its borrower a source of
  mana.** A creature with a +1/+1 counter beside a lending artifact such as
  Agatha's Soul Cauldron, with a creature card exiled whose only activated
  ability is "{T}: Add {G}", listed the lent ability (`ObjectAbility::Lent`)
  among its abilities, but no payment could tap it. A game with only a lending
  card never set `Capability::GrantsMana`, and the layers' test for a mana row
  (`Rederive::has_granted_mana`, `State::has_granted_mana_row`) read only rows
  granted from `Face::grants`, so `State::makes_card_mana` stayed true and the
  solver took the borrower's own face, which makes no mana. The activation in
  `mana/pay.rs` and the listing of instant-speed mana abilities also had a
  `Lent` arm that did nothing. Fixed: a `Modification::Lend` sets
  `Capability::GrantsMana`, a lent row counts as a row that may grant mana, so
  the borrower is read ability by ability, and the payment activates the lent
  ability as the lending card's own, as it does a merged permanent's. Guard: the
  engine test `a_lent_mana_ability_makes_the_borrower_a_mana_source`, and the
  payment reference (`reference_units`), which walks every ability
  `State::abilities` gives and so disagrees with the solver at any scenario
  position where a lent mana ability is skipped. No type forces a reader of
  `ObjectAbility` to do something in each arm.

- **Listing payment plans took minutes under an opponent's Mana Flare.** With
  the opponent's Mana Flare and a dozen untapped lands beside Azorius Signet and
  Skycloud Expanse, one call of `mana::plans` took up to 68 seconds in a release
  build. The fuzz's reference checks list the plans of several costs at every
  position, so `just fuzz` and the shrink tests ran for hours. Mana Flare makes
  every land a source that the solver's classes cannot describe
  (`Sources::extras`). `rich::plans` branched on each such land one at a time,
  so it tried every subset of the lands and every way to pay each priced
  ability's `{1}` with them, and asked of each result whether it was wasteful.
  Fixed: the search branches only on which priced activations a payment makes.
  For each choice, one walk picks the plain sources and the extra sources
  without a price for the cost and the prices together, as it does for a plain
  class, and stops adding sources once the chosen ones pay. Extra sources that
  make the same mana form one group whose members are always tapped in order.
  Then a short search finds the orders of the priced activations whose prices
  the pool pays. Guard: the scenario "Plans of a cost under an opponent's Mana
  Flare with many lands", whose reference checks now list every cost's plans in
  well under a second. No check fails on a slow search, though: a run that hangs
  is the only sign, and only a timeout in the scenario check would catch it.

- **Cavern of Souls' colored mana did not pay beside a priced mana ability.**
  With Mountain, Mountain, Azorius Signet and Cavern of Souls naming Elemental,
  Beza, the Bounding Spring (`{2}{W}{W}`) could not be cast, although one
  Mountain pays the Signet's `{1}` for `{W}{U}`, the other makes `{R}` and the
  Cavern makes `{W}` for an Elemental. The priced-mana path had two faults.
  `rich::pays_from_state` counted a source with an unrestricted and a restricted
  mana ability (the Cavern's `{C}` and its colored mana) as its unrestricted
  mana only, and `casting::legal::refused` asked that path with
  `Paying::NOTHING`, which reads no restriction. Fixed: `pays_from_state` tries
  every division of such sources between mana that may pay a price and mana that
  pays only the cost, and `refused` passes the spell's payment. Guard: the
  scenario "Azorius Signet and Cavern of Souls together pay for an Elemental",
  the sequence payment reference check (entry below), and `reference::refusal`,
  which checks at every priority decision that no offered card is refused.

- **The fuzz reported a false payment disagreement for spells beside Azorius
  Signet or Mana Flare.** In a game that also held a card making restricted mana
  (Cavern of Souls), `just fuzz` stopped with "the payability prefilter
  disagrees with the reference for a spell" once a player could pay for a spell
  only through Azorius Signet's `{1}, {T}` ability or Mana Flare's extra mana.
  The engine was right. `reference::check_payments` already switched to the
  sequence reference (`reference_sequences`, which activates mana abilities in
  every order) in games with priced or changed mana, but the per-spell check for
  restricted mana (`check_spell_payments`) and the spend-as-any-color check
  (`check_ability_payments`) still used the units reference, which counts one
  tap of each source and skips priced mana abilities. Fixed: both checks use the
  sequence reference in such games, and `reference_sequences_for` adds the
  restricted mana that the spell accepts. Guard: the scenarios "Azorius Signet's
  mana pays for a spell in a game with restricted mana" and "Mana Flare's mana
  pays for a spell in a game with restricted mana". No type ties the reference's
  choice of method to the capabilities that the solver branches on; one function
  that picks the reference for a cost and a payment, called by every check,
  would cover the class.

- **A cycling land could not be clicked once the turn's land was played.** In a
  Dandân game, Remote Isle in hand could be cycled only while a land play was
  left. The engine offered its cycling ability, but each priority view lists the
  cards of the hand the client should refuse a click on
  (`DecisionView::refused`), and `casting::refusal` asked only whether the card
  could be cast or played as a land, so it marked the land "land played" and the
  client swallowed the click. A spell with cycling that its owner could not
  afford to cast was refused the same way. Fixed: `casting::refusal` returns no
  refusal when the card has an ability its owner may activate now, checked with
  the same `activatable` test that builds the priority options. Guard:
  `vellum_session`'s
  `refused::a_cycling_land_may_still_be_cycled_once_a_land_is_played`, and
  `reference::refusal`, which checks at every priority and declare-attackers
  decision (in fuzzing, scenarios, and checked runs) that no offered card or
  creature is also reported as refused.

- **A fifth granted ability was silently dropped.** A permanent held its granted
  abilities in four slots of its layer result. When a fifth effect granted it
  one, as five Slivers that each grant an ability would, the layers found no
  free slot and left the ability out, so the permanent lacked an ability it had,
  and the game played on wrong instead of stalling into `Large`. Fixed: grants
  are rows of a table of the state (`State::grant_rows`), 16 in `Small`, and
  each permanent has a mask of the rows it has; a row with no place returns
  `Full`, which stalls the game into `Large`. Guard: the engine tests
  `five_grants_on_one_permanent_stay_in_small` and
  `seventeen_rows_are_full_in_small_and_fit_in_large`, and the reference
  `reference::grants` checks each permanent's granted abilities against the
  static abilities and effects that grant them at every fuzz and scenario
  decision.

- **A mandatory loop above a waiting trigger was never found, so the game
  stalled instead of ending in a draw.** In a shared-deck fuzz game of the
  identity keystone family (seed 1959), Worldgorger Dragon and Animate Dead
  looped with a triggered ability waiting under them on the stack. The game ran
  out of a capacity in the `Large` layout, because the looping card's
  `incarnation` counter overflowed after 65,535 zone changes. The loop check
  (`repeats.rs`, CR 104.4b) compares a canonical hash of the state, which reads
  each reference as how many zone changes ago its object was current. The
  waiting trigger named the looping card from before the loop, so that reference
  grew two changes staler each time round and no position ever repeated. Fixed:
  the canonical hash reads a reference more than `STALEST` (255) zone changes
  stale as `STALEST`. The kernel test
  `the_canonical_hash_reads_the_stalest_references_alike` checks which stale
  references hash alike. The Worldgorger Dragon scenario
  `Animate Dead on Worldgorger Dragon alone is a draw` checks that the engine
  ends the mandatory loop. The shared-deck fuzzers found the bug because a
  joined deck holds two copies of each keystone, where a per-player fuzz deck
  holds one.

- **A replay took a different copy of a card picked at random.** In a
  shared-deck game, Haunted Fengraf returned one of two Dandâns from the
  graveyard at random; the replay returned the other one, so the two cards
  traded places in the graveyard and the replayed game's last view differed from
  the game's. `pick_at_random` in `vellum_kernel/src/chance.rs`, replaying a
  recorded pick, took the first candidate by slot with the recorded owner and
  card, though the candidate it had just drawn from the same randomness matched
  too. Fixed: a replay keeps the drawn candidate where it matches the record.
  Guard: `vellum_session_tests/tests/shared_deck.rs` replays whole shared-deck
  games and compares their last views; nothing stops another replay path from
  binding a record to a different but equal object.

- **The mana solver split the extra mana of several multi-mana sources without
  looking at their colors.** With Svyelunite Temple and Mana Crypt untapped, the
  solver found no way to pay {1}{U}{U}, though sacrificing the Temple for {U}{U}
  and tapping the Crypt for {C}{C} pays it; fuzzing reported "the payment solver
  disagrees with the reference". `spent_by_class` in `mana/solver.rs` gives each
  tapped source of several mana at least one of its mana and then hands the rest
  of the cost's total to those sources in class order, so the Crypt spent both
  its {C} and the Temple only one {U}. Before the Temple, every source of
  several mana made colorless mana, and the order never mattered. Fixed:
  `spent_by_class` takes the cost, and where the sources of several mana make
  different kinds and the first split does not pay, it tries the other splits
  until one does; the payment in `mana/pay.rs` spends the same split. Guard: the
  scenario "Svyelunite Temple and Mana Crypt pay for Dissolve", and the
  reference payability check (`reference::check_payments`), which compares the
  solver with a matching of symbols to units at every fuzzed position.

- **A land with both a {T} mana ability and a {T}, sacrifice mana ability was
  treated as making only the smaller amount.** Svyelunite Temple ("{T}: Add
  {U}." and "{T}, Sacrifice this land: Add {U}{U}.") alone could not pay for
  Lord of Atlantis. The mana solver's `read_source` in `mana/sources.rs`
  described each permanent as one source and looked at a sacrifice mana ability
  only when the permanent had no {T}-only one, as a Treasure has none. A
  scenario's `Activate` of the sacrifice ability also matched the {T}-only
  ability's `Opt::Mana`, which names only a color. Fixed: such a source gets a
  second, consumed class linked to its first as a twin (`Class::twin`), so a
  plan taps it for one ability or the other; the payment activates the sacrifice
  ability for the consumed class; and priority and manual payment offer that
  ability as `Opt::Activate`. Guard: the scenario "Svyelunite Temple alone pays
  for Lord of Atlantis" and the card's mutation test, and the reference
  payability check (`reference::check_payments`), which now counts such a source
  at its larger amount and so compares the solver against it on every scenario
  position. No type ties the solver's description of a source to the set of mana
  abilities the permanent has.

- **Ending the turn with a copy removed the copy before the abilities it
  exiled.** When a Forked Time Stop resolved with an ability on the stack, the
  session's script check failed: the ability's removal named the copy as its
  cause, but the copy had already ceased to exist. `turn::end::exile_stack`
  moved the stack's spells to exile, which ends a copy (CR 707.10a), and only
  then told of the abilities' stack entries leaving, all under the copy's
  resolution. Fixed: the entries' departures are told first, while the resolving
  spell is still on the stack, and the spells move after them. Guard: the
  scenario "A Forked Time Stop exiles an ability on the stack" in
  `engine/cards/cards_2004/chk/time_stop.rs`, whose spec moment fails
  `vellum_cli script-check` from both seats without the fix, and
  `the_game_that_forked_a_time_stop_replays` in
  `vellum_session_tests/tests/fuzz.rs`. No type orders the events of one
  resolution, so an effect that removes the resolving object before other things
  it causes still relies on the script check to catch it.

- **Readers took one face's characteristics where the rules give an object
  another face or both.** The commonest class in this file: Tarmogoyf counted
  only the left half of a split card in a graveyard, a split card in a library
  had half its mana value, and Pithing Needle could not name a back face. Any
  rules function could call `CardDef::face`, `CardDef::front`,
  `Definition::face` or `Copiable::face` and read printed characteristics,
  instead of asking the `State` queries that handle split, fused, transformed,
  melded, face-down and prototyped objects. Two more readers were found and
  fixed this way: `State::abilities` and `State::keywords` gave a split card off
  the stack only its left half's abilities, where CR 709.4c gives it "each
  ability in the text box of each half" (now the right half's follow the left
  half's, numbered after them), and explore, the instant-or-sorcery test of a
  card put onto the battlefield, and the "mana cost could be paid by the mana
  spent on {X}" test read one face of a split card. Guard: clippy's
  `disallowed_methods` lint (`engine/clippy.toml`), denied in `vellum_rules` and
  `vellum_search`, refuses a new direct face read unless it carries an
  `#[allow]` with the reason it means one printed face. No printed split card
  yet has an ability that works off the stack other than fuse and aftermath,
  which the vocabulary models as casting options read per face, so
  `vellum_kernel/tests/queries.rs` holds the abilities and keywords of a test
  split card in a graveyard and on the stack.

- **Memos named another object by its bare slot.** Two earlier bugs had one
  cause: `Memo::ExiledWith` and `Memo::PutOntoBattlefieldWith` held only a slot,
  so once the object in it left and a new object took the slot, the memo named
  the new object. Two more memos still held a bare slot.
  `Memo::ExiledFromPileOf` named the card of a merged or melded permanent that
  went to exile with the cards under it, and `State::exiled_together` counted
  that card in the group whenever the slot held a card in exile, so a card that
  left exile and was exiled again rejoined a group it had left (CR 400.7).
  `Memo::ExiledUntil` named the permanent a card waits for, and would have named
  a new permanent in that slot if the card was ever not returned as the first
  one left (CR 610.3). Fixed: both hold a `Link` (the slot and the incarnation's
  low byte), their readers return the object only while the link is current, and
  `State::forget_links_to` ends them as `ExiledWith` links end. `Memo::PartOf`,
  `Memo::Prepared` and `Memo::CombatBand` keep a bare slot, and the kernel
  contract ("Object references") says why the object in each cannot change while
  the memo lasts. Guard: `Link`, the type a memo uses to name an object that can
  leave, and the slot-reuse tests
  `a_card_exiled_until_a_permanent_leaves_is_not_exiled_until_a_new_object_in_its_slot`
  and `cards_exiled_together_do_not_include_a_new_object_in_the_leaders_slot` in
  `vellum_kernel/src/memos/tests.rs`.

- **Haste and summoning sickness were read differently by the mana paths.** A
  creature with haste that came under its controller's control this turn could
  tap for an unrestricted mana ability, but not for a restricted one such as
  "Spend this mana only to cast a creature spell", and a summoning-sick creature
  without haste was offered its "Activate only as an instant" {T} mana ability
  at priority (CR 302.6, CR 702.10c). `mana::sources::source` made the
  summoning-sickness test with the haste exception, `can_tap` (read for
  restricted mana) made it without, and `instant_options` tested only whether
  the permanent was tapped. Fixed: all three ask `can_tap`, which now has the
  haste exception. Guard: the one query,
  `a_hasty_creature_taps_for_restricted_mana_the_turn_it_arrives` in
  `vellum_rules_tests/tests/all/remembered_mana.rs` and
  `a_summoning_sick_creature_offers_no_instant_mana_ability` in
  `vellum_rules_tests/tests/all/payment.rs`. A review found a fourth reader: the
  automatic payment's estimate of the costs a player may still pay this turn
  (`mana::lookahead`) counted a summoning-sick creature's {T} ability, so a
  payment kept mana open for an ability that could not be activated, and it
  skipped every ability of a tapped permanent, including those without {T}. Both
  estimates now read the same list, `lookahead::activations`, which asks
  `can_tap`. Guard:
  `a_payment_keeps_mana_only_for_a_tap_ability_that_can_be_activated` in
  `vellum_rules_tests/tests/all/payment.rs`.

- **A search for any card let the player find nothing.** Searching a library
  with `Filter::Any` (no stated quality) offered `Opt::Done` on every pick, even
  while cards remained in the library, although CR 701.23b allows finding fewer
  cards only when searching a hidden zone for cards with a stated quality.
  `actions::search::search_library` and `search_with_casts` always called
  `choices::pick_up_to` and `choices::search_pick`, both of which always offered
  `Opt::Done`. `choices::pick_up_to` now takes a minimum count and asks a
  mandatory `choices::pick` while fewer than that minimum have been found, and
  `choices::search_pick` omits `Opt::Done` when a search with `Filter::Any` has
  matching cards left. Guard: the Demonic Tutor scenarios (a non-empty library
  offers only its cards; an empty library finds nothing),
  `search_for_any_card_cannot_end_early_while_cards_remain`, and the mutation
  check on Sylvan Scrying and Spellseeker (whose `Filter::Any` mutants are no
  longer in `ORACLE_BLIND`).

- **Automatic mana payment chose which copy of a source to tap by slot.** When a
  payment needed one of two copies of the same land or mana creature, the rules
  tapped the copy in the lower slot. Slots are assigned by the deal, so the same
  position could tap the enchanted copy in one game and the plain one in
  another, or tap a creature that could otherwise have attacked.
  `State::mana_payment_sources` now takes copies of one definition in the order
  they entered the battlefield, and it was the last walk in slot order that
  reached a mutation from outside the kernel. Guard: `Bitboard::iter` is private
  to the kernel, so a rules module can only walk a set in an order the state
  names; `a_payment_taps_copies_in_battlefield_order` covers this query.

- **A save with a wished card could not replay.** When Burning Wish brought a
  sorcery in from outside the game, the save recorded the card's name as a
  `Reveal` entry, as it does for every hidden card a player first learns. On
  replay, `Entry::random` (`vellum_session/src/replay.rs`) looked for that name
  only in the owner's main deck, so the save failed with "player 0's deck has no
  Relentless Assault to reveal". No save had hit it, because session games had
  no sideboards until the same change. The lookup now searches the owner's
  sideboard after their main deck. Guard: the Burning Wish and Lurrus of the
  Dream-Den games in `vellum_session_tests/tests/card_shapes.rs` cut a save
  after the card is brought in and replay it under each perturbation.

- **Lurrus's graveyard permission worked on the opponent's turn.** "During each
  of your turns, you may cast one permanent spell with mana value 2 or less from
  your graveyard" let its controller cast a flash creature from their graveyard
  on the opponent's turn, which also used up that turn's permission.
  `casting/graveyard.rs` checked who controlled the permanent with the
  permission and whether it was used this turn, but never whose turn it was. The
  checks only showed up for a permanent spell with flash, and no scenario had
  one. `permitter` and `sources` now require the player to be the active player.
  Guard: the test
  `the_graveyard_permission_works_only_during_its_controllers_turn`. No check
  can tell that a permission's Oracle words name a turn its code ignores; a test
  with a flash card covers the timing words of a casting permission.

- **Two different game histories hashed alike.** The hash of a `State` added the
  turns played before a restart and the turns played in ended subgames only when
  each was nonzero, with nothing to say which was which. So a game five turns
  past a Karn Liberated restart and the same position five turns after a
  Shahrazad subgame had the same hash, although the turn limit
  (`State::turns_for_limit`) counts subgame turns and not turns before a
  restart. Each of these fields, and the suspended game, now hashes after a tag
  of its own, and an ordinary game's hash is unchanged. Guard: the tests in
  `vellum_kernel/src/subgame/tests.rs`. No check can tell that two optional
  fields share a hash prefix; a field added to the hash later needs a tag too.

- **An Aura that became a creature stayed attached.** An effect that made an
  Aura a creature left it on its permanent, although "an Aura that's also a
  creature can't enchant anything" (CR 303.4d). `attach::may_enchant` quoted the
  rule but checked only that the Aura was not enchanting itself, and the
  state-based action that puts an illegally attached Aura into the graveyard
  asks `may_enchant`. Both `may_enchant` and `may_enchant_player` now refuse an
  Aura that is a creature. Guard: the test
  `an_aura_that_becomes_a_creature_goes_to_the_graveyard`. No mechanical check
  can tell a quoted clause from an implemented one; the review of the module
  passes found it while declaring the rules `actions/attach.rs` implements.

- **A permanent an Aura put onto the battlefield stopped being linked to it when
  the Aura's card returned.** `Memo::PutOntoBattlefieldWith`, which Animate
  Dead's "enchant creature put onto the battlefield with this Aura" reads, named
  only the Aura's slot. The zone move ended the link when a new object arrived
  in that slot, so an ability of the old Aura still on the stack lost "that
  creature"; before the move, the Aura's card in the graveyard read as the same
  object. No implemented card reaches either case: Animate Dead's own leave
  trigger carries the creature. The memo now holds a `Link`, the slot and
  incarnation byte that `Memo::ExiledWith` already used, and `State::linked`
  takes an `ObjectRef`, so the type stops a caller from asking by slot alone.
  Guard: the type, and the test
  `a_permanent_put_onto_the_battlefield_with_an_object_is_not_linked_to_a_new_object`.

- **An ability lost the cards its source exiled once a new object entered the
  source's slot.** If Knowledge Pool left the battlefield and returned while one
  of its abilities was on the stack, that ability found none of the cards the
  old Pool had exiled. The same happened to a waiting ability of a token that
  had ceased to exist. `Memo::ExiledWith` named only the slot of the exiling
  object, so the zone move dropped every link to the slot when a new object
  arrived there, or else the new object would have read the old object's cards
  as its own. The memo now holds a `Link`: the slot and the low byte of the
  exiling object's incarnation. `State::linked` takes an `ObjectRef`, so the
  type stops any caller from asking by slot alone. Kernel and rules tests cover
  an ability whose source left and returned, a token that ceased to exist, and
  the 256th object in a slot.

- **The next-stop prediction could skip an extra combat.** The prediction
  excluded a creature with vigilance while it was still attacking in the current
  combat. It now checks whether the creature can attack after its current combat
  role expires. `a_vigilant_attacker_makes_each_combat_a_distinct_smart_stop`
  checks both combat occurrences.

- **An effect that moved a merged permanent lost track of the cards under it.**
  When Flickerwisp exiled a mutated creature, its "return that card" ability
  found only the permanent's own card, so the cards that had been under it
  stayed in exile. The rules say such an effect finds every card the permanent
  became (CR 731.3c, and CR 713.8c for melded permanents). The instructions that
  move permanents now add the cards under them to what they moved
  (`Run::with_piles`), and cards exiled together remember it, so a delayed
  ability that carries one returns all. Guard: Gisela, the Broken Blade's
  Flickerwisp scenario, which Forge plays the same way.

- **Flipping a permanent could make it appear attached to a player.** The flip
  flag overlapped the bits that record which player an Aura enchants. The flag
  now uses a separate bit, and a compile-time assertion checks that the two
  fields remain disjoint.

- **Narrowing a `Large` game into `Small` could panic instead of refusing it.**
  `State::try_relayout` promises a `Misfit` for a game the target layout cannot
  hold, but `State::fits` checked only the lists it named. It missed the steps
  left in the turn (extra steps and phases can push them past `Small`'s 24), the
  effects that reach other zones (four in `Small`) and each player's mana that
  remembers its source (four in `Small`). A game past one of those passed the
  check, and the copy that followed panicked on the full queue. `fits` now
  checks all three. Prevention: `fits` destructures every field of `State`, as
  `Layout::clone_state`, `State::hash_position` and `Relayout for State` already
  did, so a new field does not compile until it says whether it fits.
  `a_turn_past_small_does_not_narrow` in `vellum_search` covers the turn plan.

- **A restarted game could deal a different mulligan hand after its slots were
  renumbered.** The shuffle took the returned cards in slot order. Restart
  mulligans now shuffle from the same card definition order used to return the
  hand. The generated Karn Liberated scenarios compare the hands and bottom
  picks across slot permutations.
  [Fix](https://github.com/thurn/vellum/commit/0687a4112dbabc7edbc587bf46307499a4777f95).

- **Pithing Needle omitted the back name of a double-faced card.** The name
  catalog added a second name only for split cards. It now also records the back
  names of modal and transforming double-faced cards. A Pithing Needle scenario
  chooses Glasspool Mimic and Glasspool Shore in the same game.

- **Linked exile could leave a spell's entry on the stack.** Linked exile moved
  a card directly to exile without removing its spell. It now uses the same
  stack removal as other exile effects. The Knowledge Pool scenarios check that
  the exiled spell is gone and only the offered spell resolves.

- **A spell could use the same artifact for mana and for its sacrifice cost.**
  Casting checked the two costs independently, then offered a payment that spent
  all the available artifacts as mana sources. The casting check and mana
  options now test whether the rest of the cost is payable after consuming those
  sources. The Shrapnel Blast scenario checks that two Treasures cannot pay both
  costs, and that adding a land makes the cast possible.

- **A spell copy could target a creature without triggering its ability.**
  Copying a spell put its targets on the stack without announcing them to
  trigger listeners. Copies now use the same target announcement as spells that
  are cast. A scenario where Fork copies a spell targeting Bonecrusher Giant
  checks that the copy triggers the Giant again.

- **A front half of a split spell could show both colors.** The card store used
  the combined color field when Scryfall did not list a half's colors, and
  object queries read only one face off the stack. The store now derives missing
  split face colors from that face's mana cost. The Fire // Ice scenarios check
  that Fire is red on the stack and that both colors exist when the card is in a
  graveyard.

- **A subgame could offer the suspended game's sideboard.** Both games use the
  same card table. Sideboard choices now require the main game, while cards
  already in its library can enter a subgame from their pool slots.
  `a_subgame_carries_library_cards_from_the_pool_and_offers_no_wish` checks
  library transfer, determinization and wish resolution in the subgame.

- **A split card in a library reported only the mana value of its first half.**
  Cascade could stop at a split card whose combined mana value was too high. The
  mana-value query now reads both halves outside the stack.
  `cascade_uses_combined_split_cost_and_offers_each_half` checks the value of
  the card in exile and of the chosen half on the stack.

- **A compact enum tag changed the benchmark's position hashes.** Removing the
  old cast offer preserved the numbers of the remaining `Pending` variants. The
  new representation also changed the tag that Rust's derived hash wrote from a
  machine word to one byte. The benchmark pins then failed even though play was
  the same. `Pending` now hashes the original word-sized tags explicitly.
  `corpus_never_changes` and `rollouts_never_change` guard the hash of the
  benchmark's positions and results.

- **A creature blocking several attackers assigned all its damage to the first
  one.** The assignment step only asked about attacking creatures. It now asks
  the blocker's controller and keeps each pick with its source.
  `a_blocker_of_two_attacks_divides_for_its_controller` checks which player
  chooses and which attacker survives.

- **Returning a card transformed could put the wrong face on the battlefield.**
  The rule used the number of printed faces to identify double-faced cards. It
  now reads the generated card shape and checks that the back face can be on the
  battlefield. The regression
  `returning_transformed_keeps_a_flip_card_and_an_instant_back_face_in_exile`
  covers a flip card and a modal card whose back face is an instant.

- **A resolution that ran out of capacity could leave events from its scratch
  run.** The engine now truncates those events and restores the event scopes
  when it discards the run. This applies to costs paid while casting a spell
  during the resolution, including a mana ability that asks before the cast
  finishes. The replay tests check that only a completed run publishes its
  events.

- **Removing the final phase could still start its cleanup step.** An empty turn
  plan used cleanup as a fallback. It now advances to the next turn.
  `skipping_the_ending_phase_advances_to_the_next_turn` checks the turn number
  and its step events.

- **Advancing one step could pass through a repeated cleanup.** The engine
  compared the turn number and step name, which are the same in both cleanups.
  It now uses a position within the turn. The regression
  `an_ordinary_turn_distinguishes_repeated_cleanup_steps` covers the boundary,
  and the turn plan test checks that advancement stops for both upkeeps.

- **Checking whether a spell could pay its sacrifice or discard costs allocated
  on the heap.** The payability and choice checks built temporary vectors of
  ordered cost parts and their eligible objects. They now use the layout's
  queues, which store entries inline in the compact engine and return `Full`
  when the game needs to widen. The search allocation check plays fuzz decks
  that exercise this path and requires zero allocations.

- **Widening during a mandatory loop could delay the draw.** The loop detector
  stored a hash of the position using the current layout's storage, so it could
  miss a checkpoint made in the other layout. Both layouts now hash the position
  in `Large`. The regression `widening_preserves_a_mandatory_loop_checkpoint`
  checks that a widening game finds the draw on the same resolution, and the
  scenario and fuzz comparisons check the loop detector along with the rest of
  the state.

- **A draw could take a token or a spell copy into hand.** During a resolution,
  either object could sit above the top card until state-based actions ran. The
  draw used the last library slot, and dredge counted every slot toward its
  minimum. Draws, dredge and scry now use the same ordered card query. The rules
  report the slot the draw moved. The regressions
  `top_cards_and_draws_skip_objects_waiting_to_cease_to_exist` and
  `a_library_token_cannot_make_a_draw_eligible_for_dredge` cover draw events,
  empty libraries and the dredge threshold.
  [Fix](https://github.com/thurn/vellum/commit/15115883e5fddb1fc0342bfaf6016291982da3ef).

- **A permanent could phase in with damage from a previous turn.** Cleanup
  cleared damage from the battlefield list, which skips phased-out permanents.
  Cleanup now also clears damage from the phased-out set. The regression
  `cleanup_removes_damage_from_a_phased_out_permanent` checks that a damaged
  creature phases in with no marked damage after the previous turn's cleanup.

- **Quicksilver Gargantuan's copy of an animated artifact was reported as 7/7
  after Oko animated the copy.** The current engine applies the copy exception
  in layer 1, then applies Oko's 3/3 in layer 7b. The scenario
  `Oko makes the Gargantuan's artifact copy a 3/3` checks that the copy enters
  as a noncreature Portable Hole and becomes a 3/3 Elk after Oko's ability
  resolves.

- **Players could not activate abilities from the graveyard or exile.** The
  engine gathered candidates from the battlefield and hand, and the card table
  rejected activated abilities that declared any zone other than the
  battlefield. The engine now uses each ability's declared zones and looks for
  cards in the graveyard and exile when the game has abilities that work there.
  The Mister Immortal scenarios verify that its owner can return it tapped from
  each zone, and the Pithing Needle scenarios verify that naming it removes both
  activations.

- **Widening a game during Show and Tell could lose the nonactive player's hand
  pick.** The resolution record held the card's slot index from the smaller
  layout, which names a different slot in the larger layout. Relayout now
  converts hidden picks by the card's place in its owner's deck. The Show and
  Tell layout regression widens the game after both hand picks and compares the
  remaining choices and committed events.

- **Show and Tell asked the nonactive player where to attach their Aura first.**
  The engine gathered entry choices in the same card-name order it used to
  record the moves. It now gathers all entry choices in turn order before moving
  the cards together. The scenario
  `Show and Tell chooses both Auras before either attachment` checks the order
  of the hand picks and attachment choices, and checks that both Auras choose
  from the battlefield as it was before either entered.

- **Fork could not choose itself as the new target of a copied Counterspell.**
  Target selection looked at stack entries, and the engine had already set
  Fork's entry aside to run its effects. Spell targets now come from the stack
  zone, where the resolving card stays until it moves. Fork's regression
  scenario chooses Fork, checks that the copy leaves the stack by itself, and
  checks that the original Counterspell still counters Lightning Bolt.

- **Containment Priest exiled Clever Impersonator before it could copy an
  artifact.** The engine decided whether to redirect the move using the
  Impersonator's original type line. It now asks for the copy first and checks
  the remaining entry replacements against the resulting permanent. If a
  replacement redirects the move, the chosen copiable values are discarded.
  Containment Priest's scenarios check the copy choice and final zone when the
  Impersonator copies an artifact, copies a creature, or declines to copy.

- **Circle of Protection: Red skipped Lightning Bolt in a graveyard while
  Snapcaster Mage's trigger targeted it.** The choice looked only at permanents
  and spells, and a shield for a permanent spell lost track of its source as the
  spell resolved. The Circle now offers objects referred to by pending spells,
  abilities and effects when those references still name the current object. A
  shield follows its chosen permanent spell onto the battlefield. The Circle's
  Snapcaster Mage and Raging Goblin scenarios check the offered sources and the
  damage prevented after the spell resolves.

- **Quicksilver Gargantuan became 2/3 when it copied a 2/3 Tarmogoyf.** The 7/7
  copy exception set the copy's power and toughness. The copied
  characteristic-defining ability then overwrote both values. The exception now
  omits the ability from the copy's copiable values. The regression
  `a_power_toughness_copy_exception_omits_the_defining_ability_from_later_copies`
  checks that the Gargantuan and a Glasspool Mimic copying it are both 7/7 and
  have no copy of the ability.

- **A spell could not escape using the card sacrificed or discarded to cast
  it.** The cast check counted graveyard cards before paying any costs. The
  casting steps now pay sacrifices and discards first and check what actually
  reached the graveyard before offering the cast or a payment choice. The
  Underworld Breach scenarios verify that both kinds of cost can supply the
  third card before an opponent receives priority. They also cover tokens and
  sacrifice moves that Rest in Peace replaces with exile.

- **Phantasmal Image became an Illusion when it copied a land animated by Life
  and Limb.** The copy effect added a creature subtype to a land before the
  animation made it a creature. Copy exceptions now check the card types the
  copy has in layer 1. The scenario
  `an Image of an animated Forest gains no Illusion subtype` checks the copy
  while Life and Limb animates it.

- **A game could panic when Equipment became unattached as a creature took
  lethal damage.** The state-based check detached the Equipment before it
  classified lethal damage for regeneration. Detaching had invalidated the
  cached characteristics and could change toughness. The check now classifies
  lethal damage before applying any of its actions. The regression
  `regeneration_uses_toughness_before_equipment_detaches` checks that a creature
  regenerates when the damage is lethal at the start of the check and its
  toughness rises after detachment. The debug assertion on derived reads still
  catches attempts to use invalidated characteristics.

- **Vellum 3D drew no arrows, and attackers wore a dull salmon smear instead of
  a chevron.** The scene listed every target arrow, source line and line of
  combat (`just b3d tree` showed them), but `png` drew none. `light::arrows`
  wrote each ribbon and head as `Draw::glow(..., 1.0)`, and the glow material
  fades a glow out as its `progress` runs to 1, so every arrow was fully faded
  from the commit that added it (f558ef039). Separately, the `WEDGE` sprite was
  a 60° slice of a disc, which squashed into the chevron's thin quad came out as
  a flat trapezoid with no rim or halo, and the opponent's attackers sank out of
  sight: a battlefield row's plane rises from the near edge of an untapped card,
  the opponent's attacker moves toward the viewer, and both the card's foot and
  its mark (which lies past that edge, in the card's plane) went under the
  cloth. Fixed: arrows write `progress` 0; `WEDGE` and a new `WEDGE_HOT` draw
  the web's chevron from `glow.ts` in its glow and core colors; an attacker
  keeps its row height as it advances, and a fight mark past a card's near edge
  folds up to lie level. Prevention: the scene tests checked that an arrow
  element existed, never that its records gave light, and the text tools cannot
  see a record's `progress`. Guard: `each_case_of_point_plays_to_its_placement`
  now requires an arrow's glow records to have opacity and `progress` below 1. A
  renderer check that compares drawn pixels with the tree's elements would catch
  the rest of this class.

- **Every hub write failed with `database is locked` for minutes.** Claims,
  heartbeats and results were refused, so `ignite start` answered "Claim
  refused: no live reservation" and the pool froze. `POST /next` reserves a
  ticket inside an `IMMEDIATE` transaction, which holds the database's write
  lock, and in it `rules::backlog::ratios` summed last week's dollars with
  `json_extract` over the `metrics` table, which had grown to gigabytes. While
  rule evaluations read the same table, that scan took minutes. Hotfix 2ca7543c5
  ran one evaluation at a time; now `rules::backlog::refresh` takes last week's
  use during the hourly rule evaluation and keeps it in `meta`, so the dispatch
  transaction reads one row instead (d8cb347ea). Guards:
  `a_hand_off_reads_no_metrics_rows` renames `metrics` away and requires
  `POST /next` to still reserve a ticket, and
  `rule_evaluations_run_one_at_a_time_and_not_again_within_the_retry` covers the
  evaluation gate. Prevention in general: a write transaction reads only rows
  found through an index, and a read of a table that grows without bound is done
  outside it.
  [Fix](https://github.com/thurn/vellum/commit/d8cb347ea9d0676a817113b938a2872e74f24c18).

- **A face-down spell could expose the card that was cast.** A stack entry
  normally keeps the spell's card index. Face-down spells now record only their
  public characteristics.
  `morphs_hide_the_card_on_the_stack_and_in_saved_targets` checks that redealing
  preserves the visible stack and that a saved target identifies the face-down
  permanent by battlefield order.

- **Redealing a face-down copy could corrupt its copied values.** The hidden
  card was dealt into the field that holds the copied definition. Search now
  deals it into the memo that keeps the original card. The regression
  `redealing_the_card_under_a_face_down_copy_preserves_the_copy` checks that the
  original card can vary and the copy effect remains consistent.

- **Entering as a copy of a back face could panic.** The Aura attachment check
  looked up the copied face on the original card. It now reads the selected copy
  and applies its values in the preview used to choose a legal attachment.
  `a_copy_of_a_back_face_aura_enters_attached` covers a single-faced card
  entering as an Aura's back face and attaching to a land.

- **A draw replacement could read stale abilities during resolution.** The draw
  code consulted the battlefield after a layer input changed without refreshing
  the layer results. The replacement lookup now refreshes them before reading
  abilities or controllers. `a_draw_replacement_reads_the_current_controller`
  tests a draw immediately after a control change.

- **Seventeen damage prevention effects could stall a game.** The damage
  replacement code used the same fixed lists in both layouts, so retrying the
  event in `Large` still ran out of room. The candidate list and the list of
  effects already applied now grow in `Large`.
  `damage_uses_more_than_sixteen_shields_in_large` checks the retry and the
  amount of damage that gets through.

- **Scry could offer a token as a library card.** A token put into a library can
  still be there until state-based actions run. The top-card query now skips
  tokens and spell copies, and library reordering requires a `CardIn<Library>`.
  `top_cards_and_draws_skip_objects_waiting_to_cease_to_exist` covers the
  interval before the token disappears.

- **A spell could still affect a player who gained protection after it was
  cast.** Target selection checked protection from everything, but resolution
  only checked the target's player filter. Resolution now checks protection
  again. The Teferi's Protection scenario with Tendrils of Agony checks that
  gaining protection invalidates the spell's only target, so even the caster's
  life gain is skipped.

- **The fifth basic land text change could be dropped.** The text map stored
  only four subtype replacements, so a fifth could leave a printed Island
  reading Forest when it should read Swamp. `Words` now maps all five basic land
  types and applies each substitution without a capacity check.
  `five_land_word_changes_compose_in_live_and_captured_text` checks the live
  type line and the words abilities capture before and after the fifth change.
  [Fix](https://github.com/thurn/vellum/commit/a309fcfa5ec7f56c9db7e6f774d9a4e3ead7fb68).

- **Considering a payment could overflow a full mana pool.** The solver narrowed
  mana left over from tapped sources and added it to a byte without checking the
  sum. It now caps both the remainder and the sum at the pool's byte limit. The
  cast lint and
  `offering_payments_with_a_full_pool_does_not_wrap_remaining_mana` cover the
  conversion and the full-pool case.

- **Layer dependencies past the 256th effect could apply the wrong effect.** The
  pending list stored each effect's position in a byte. It now uses full slice
  indices, and the loop check sizes its visited set to the segment.
  `large_layer_orders_dependencies_above_the_byte_limit` covers a dependency on
  an effect beyond that boundary.

- **A permanent with 200 +1/+1 counters could shrink.** Layer 7c read each
  unsigned counter total as a signed byte before computing the difference. It
  adds the full signed difference and clamps the resulting power and toughness
  to their representation. The cast lint blocks the unchecked cast, and
  `large_counter_totals_saturate_power_and_toughness_with_the_right_sign` checks
  both signs.

- **Paying a cost with cards in a large graveyard could revisit earlier cards.**
  The casting cursor was a byte and wrapped after the 255th card. Casting now
  checks the conversion and reads the position from the chosen set when the
  cached cursor is full. The cast lint catches unchecked narrowing, and
  `graveyard_cursor_reaches_above_the_byte_limit` covers the fallback.

- **A nontoken copying Jace, Telepath Unbound had mana value 2.**
  `State::mana_value` used token status to recognize copied back faces (CR
  712.6d). The query now checks whether the effective face comes from a copy
  effect or from the permanent's own top component.
  `a_card_copying_a_transformed_back_face_has_mana_value_zero` compares the
  original and the nontoken copy and checks that merging a card underneath
  either keeps its mana value.

- **A granted ability could define both power and toughness.** The card table
  refused granted abilities that define power alone, but accepted the variant
  that defines both values. The layer reader requires an ability from the card's
  own face for those amounts. The table now rejects both variants, and
  `a_granted_ability_cannot_define_power_and_toughness` checks that it rejects a
  card definition with that grant.

- **Querying zone membership for merged components panicked.** The zone query
  indexed the owner's zone table with `Zone::Merged`, which is an internal
  location for a component of a permanent. The query now returns an empty set.
  `merged_components_have_no_zone_membership` covers the query, and the
  exhaustive zone match requires new locations to choose how membership works.

- **A permanent cast for impending kept its creature types while it was an
  enchantment.** The layer code removed the Creature card type without checking
  which subtypes the remaining card types could have. Both layer paths now
  filter subtypes after removing a card type, as they do when setting the card
  types. `impending_counters_and_type_changes_apply_in_layer_four` checks that
  the creature subtype goes away and comes back, and that the enchantment
  subtype stays.

- **Worldgorger Dragon exiled its controller's permanents in slot order.**
  `linked::exile_instruction` emitted a zone change for each permanent. It
  visited the set by slot number, which changed which land the player saw leave
  first when the same position used different slot numbers. Linked exile now
  follows battlefield order. The three-numbering scenario
  `linked_exile_reports_permanents_in_battlefield_order` checks the actual
  events. Making `State::in_candidate_order` kernel-private also prevents a
  rules function from using this traversal for a batch of mutations.

- **Some batches inherited slot order at another visible step.** Spell removal
  reported stack positions in slot order, and top-or-bottom effects asked about
  cards in slot order. These paths now use stack order and game order. The same
  traversal guard applies to them.

- **Payment substitution could treat a restricted mana source as spare.** The
  payability check ruled out unrestricted mana sources before choosing which
  objects could pay generic mana in their place. A restricted-only source
  counted as spare even when it could make colored mana for that spell. Which
  candidates were excluded from the mana check then depended on slot order.
  `Funds::sources_for` now includes the sources whose restrictions accept the
  spell, and the substitute check needs only the number of spare objects. The
  restricted-mana fixture checks both an eligible spell and an unrestricted
  payment.

- **Mutating over a face-down creature left the merged permanent unknown to the
  opponent.** The nightly fuzz panicked with "a public card unknown": a player
  cast Gemrazer for its mutate cost over a creature that Abhorrent Oculus had
  manifested, and put Gemrazer on top. The merged permanent stays the object in
  the face-down card's slot (CR 731.2c), and a copy effect gives it Gemrazer's
  face-up values. Knowledge is tracked per slot, though, and only the controller
  knew that slot, so the face-up Gemrazer on the battlefield was hidden from its
  opponent. Revealing the slot alone would have been wrong in the other
  direction: the manifested card underneath stays a face-down component, known
  only to its controller, until it leaves the battlefield (CR 731.2e, CR 708.9).
  Fixed: `State::merge` records who knew the face-down card in a new memo,
  `Memo::FaceDownUnder`, and then reveals the slot to every player.
  `State::knows_card_really_is` answers who knows the card behind it, the AI's
  dealt worlds (`Observation::determinize`) deal that card at random for a
  player who doesn't know it, and the session's view draws it face down with no
  name for that player. A Gemrazer scenario over a manifested card and tests in
  `vellum_cards` (`knowledge.rs`) and `vellum_session` (`object_states.rs`) hold
  it. Prevention: a slot can now carry two identities with different audiences,
  the permanent and the card behind it. Any reader of the card behind a slot
  (`State::really`, `State::card_really_is`) on behalf of a player must ask
  `knows_card_really_is`, not `knows`. No type enforces this yet, but the
  invariant check and the determinization tests catch the first misuse in a
  scenario.

- **Delve could exile the cards an escape cost needed.** The nightly fuzz
  panicked with "enough cards to pay the cost" in `casting::parts::choices`:
  Gurmag Angler, cast with the escape that Underworld Breach grants, reached the
  step that asks for escape's "exile three other cards from your graveyard" with
  an empty graveyard. A spell's delve exiles its cards while the mana is paid,
  before the spell's other cost parts, and both the legality check
  (`casting::delve::delve_pays`) and the delve step (`pay_substitutes`) let
  delve take every card in the graveyard. `spell_payable` counted the same cards
  again for escape, so a spell was offered whose total cost could not be paid
  (CR 601.2h). Fixed: `delve_most` caps delve at the graveyard's cards less
  those the spell's other graveyard parts take, in both places. Two Underworld
  Breach scenarios hold it. Prevention: when two parts of one cost draw on the
  same pool, the legality check must count the pool once for both. The fuzz
  caught this class, and no type can express a shared pool cheaply.

- **An additional cost and escape could count the same graveyard cards.** After
  the delve fix above, the nightly fuzz still panicked with "enough cards to pay
  the cost" in `casting::parts::choices`: Abhorrent Oculus, whose additional
  cost exiles six cards from its caster's graveyard, was offered with the escape
  that Underworld Breach grants, which exiles three other cards, though the
  graveyard held fewer than nine. `casting::parts::spell_payable` asked
  `payable` about each part alone, so each saw enough cards. The delve fix had
  counted the pool once only for delve against the other parts, not for two
  counted parts against each other. Fixed: `parts_share_enough` checks every set
  of the parts that take a number of objects from one zone against the objects
  any of them accepts (Hall's condition, exact for any filters). Two Underworld
  Breach scenarios hold it. Prevention: the same as the delve entry; the
  shared-pool check now covers every counted part of a spell's cost, and the
  fuzz's shrink test (`fuzz_games_keep_the_invariants`) found the case.

- **A prompt's lookahead could misread a paused resolution's answers.** The
  nightly's session fuzz (`session_games_keep_the_script_checks`) panicked with
  "an answer among the objects" in `choices::pick_about` while the session
  played a prompt's answers ahead on a copy of the game, to see which answer
  leaves more cards castable (`prompt::ahead`). `ahead::forced` switches the
  copy to forced stops, under which every question is asked, even one with a
  single answer. A paused resolution resumes by running its body again with the
  answers so far recorded in order, and under smart stops a question with one
  answer is answered silently and never recorded. Asked on the copy, such a
  question took the next question's recorded answer, here an index out of its
  range. Fixed: `forced` leaves the stops alone while a resolution or a step's
  actions are paused. A session test
  (`a_paused_resolution_keeps_its_stops_on_a_forced_copy`) holds it. Prevention:
  the record's meaning depends on the stops it was made under, and no type ties
  the two together yet; the session fuzz catches a misreading.

- **A spell's life payment ignored "your life total can't change".** Under
  Teferi's Protection or Platinum Emperion, a player was offered Force of Will
  for its alternative cost, and casting it exiled the blue card and paid no
  life, though no life can be paid while a player's life total can't change (CR
  119.8). An activated ability's life cost was already refused. Whether a
  spell's cost could be paid was decided by `casting::parts::spell_payable`,
  which asked the kernel's `State::can_pay_life`. That function only compared
  the amount with the life total, but its comment said every rule asked it. The
  check that also reads the rule change is `vellum_rules::game::life::can_pay`.
  Found by an adversarial review of the keystone cards. Fixed: `spell_payable`
  asks `life::can_pay`, and the kernel function is renamed
  `State::has_life_to_pay`, with a comment saying that it is only half the
  question. A Platinum Emperion scenario holds Force of Will under it.
  Prevention: when the kernel can answer only part of a rules question, its
  function should be named for that part, so that a caller can't mistake it for
  the whole answer. No check can stop the next such pair. Here the rename makes
  the mistake visible at the call site.

- **Painter's Servant entering with another permanent at once panicked.** When
  Worldgorger Dragon left and returned Painter's Servant together with another
  permanent that has a static ability, the engine panicked with "the layers read
  the amounts of a part that has some". Before asking a player to order the
  timestamps of permanents that entered together (CR 613.7m),
  `layers::together::parts` lists each static ability's parts. It resolved them
  with `LayerChange::resolve`, which cannot read "the chosen color", and took
  every part it left unresolved for a power or toughness amount to be read as
  the layer applies. The layers themselves resolve parts with
  `layers::elsewhere::resolve`, which reads the chosen color from the permanent.
  `parts` now uses `elsewhere::resolve` too, and a Worldgorger Dragon scenario
  returns Painter's Servant and Glorious Anthem together. Found by `just fuzz`.
  Prevention: `LayerChange::resolve` now takes the chosen color as an input, so
  every caller (the layers, the order of permanents entering together, and the
  kernel's reach into other zones) turns a part into a change with the one
  function, and `None` means only an amount read as the layer applies.
  `layers::elsewhere::resolve` is gone.

- **A merged permanent lost the replacement abilities and object rule changes of
  the cards under it.** Gemrazer cast for its mutate cost over Hullbreacher made
  no Treasure when an opponent drew an extra card, and over Bloodghast the
  merged creature could still block, though a mutated permanent has every
  ability of each card that represents it (CR 702.140e). `replacement::statics`
  dropped every ability other than `ObjectAbility::Own`, the per-permanent "may
  replace" tests read only the top face's mask, and the object rule change
  readers in `continuous/rule_change.rs` read only the top face's rules
  (`Definition::rules`), because each kept an `AbilityIx` on the permanent's own
  face as an ability's identity. Fixed: a replacement's source
  (`Source::Ability`, `Key::Ability`, `DrawReplacement::index`, `Sink::applied`)
  and a rule change's maker (`maker_of`) are named by `ObjectAbility`,
  `replacement::may_replace` and `continuous::rule_change::object_rules` add the
  faces under a merged permanent (`State::merged_faces_now`), and
  `static_condition_holds` reads a merged ability's condition as its own card's.
  Prevention: an ability's identity is `ObjectAbility`, never an `AbilityIx`; a
  reader that narrows it to `Own` with a `let ... else` should say in a comment
  which other kinds the card table refuses.

- **A merged permanent lost the activated, mana and static abilities of the
  cards under it.** Gemrazer cast for its mutate cost over Drudge Skeletons
  could not regenerate, over Gold Myr could not tap for {W}, and over Lord of
  Atlantis gave other Merfolk nothing, though a mutated permanent has every
  ability of each card that represents it (CR 702.140e). Only keywords and
  triggered abilities were read from the cards under it: `State::abilities`, the
  layers and the mana solver each read the top face's abilities directly. Fixed:
  `State::abilities` yields `ObjectAbility::Merged(place, index)` for each
  ability of a card under the permanent, activation and the mana solver take
  them, and the layers list their static abilities, masks and player rule
  changes (`continuous/layers/merged.rs`). Static replacement abilities and
  object rule changes from under a merged permanent are still not read: those
  readers name an ability by its index on the permanent's own face. Prevention:
  every reader of an object's abilities goes through `State::abilities`; a
  reader that walks a face itself, or keeps an `AbilityIx` as an ability's
  identity, misses each new place abilities come from.

- **Phasing out a permanent that entered this turn could panic.** The tracker
  check looked for the permanent in the battlefield zone set, which omits
  phased-out permanents even though they stay in the same zone (CR 702.26d).
  Fixed: the check includes phased-out permanents, and a regression test
  verifies that both turn trackers survive phasing out and in. Prevention:
  validate object lifetime against zone membership that includes phased-out
  permanents. Use the gameplay zone set when a rule needs to ignore them.

- **Reading the hidden picks of a long resolution in the `Large` layout panicked
  with a shift overflow.** `Resolving::hidden_picks` tested bit `i` of the
  32-bit `hidden` mask for every entry `i` of the answer record, and
  `State::record_answer` set bit `record.len()` for a hidden pick. A `Small`
  record holds at most 32 answers, but a `Large` record grows, so a resolution
  past 32 answers (the promotion test's) overflowed the shift as soon as a
  session view read its hidden picks, with or without any hidden pick in it.
  Fixed in the change that first read them from every view: the read looks at
  the first 32 entries only, and a hidden pick past them is refused as a full
  record is (commit 83aaebfc added the mask). Prevention: a bit mask indexed by
  a list position must be sized by the list's capacity in every layout, or
  stored in the list itself (a flag beside each entry), so that a `Large` list
  cannot outgrow it.

- **A save with a copy replayed a different attack once its cards were in other
  slots.** A Phantasmal Image copying Grizzly Bears and a real Grizzly Bears,
  both able to attack, were named alike in a save: an answer names an object by
  its name by the rules, "Grizzly Bears" for both. Attackers are asked one
  creature at a time, in slot order, so under the "other slot numbers"
  perturbation the recorded attack went to the other creature, and replay
  rebuilt the game from the turn's start. Two such objects were interchangeable
  before copies existed: the same card in the same state. Fixed: since save
  version 13 an object names the card it really is (`Obj::card`) and its copy
  exceptions (`Obj::excepts`), a spell copy on the stack is named as a token,
  and alike candidates on the stack are told apart by their places on it.
  Prevention: two objects a save names alike must do alike in every rule; a new
  characteristic a copy can carry goes into `Obj` in the change that adds it,
  and a save test with that card replays with `Game::replay_exactly` under each
  perturbation, since `Game::from_replay` hides a divergence by rebuilding.

- **A copy lost the subtype its copy exception added once a text change changed
  a land type word on it.** A token copy that is "an Illusion in addition to its
  other types", whose "Forest" a text change made "Island", was an Island Dryad
  and no longer an Illusion. Layer 3's `layers::text::type_line` rebuilt the
  permanent's subtypes from the copied face read through its words, overwriting
  the layer 1 subtypes that held the exception's addition (CR 707.9b). No card
  of the pool reached it, since Phantasmal Image sacrifices itself when Mind
  Bend or Crystal Spray targets it; the group 4 Warden found it in review.
  Fixed: `Copiable::with_excepted_subtypes` adds the exceptions over the
  subtypes read through the words. Prevention: a later layer step changes the
  value an earlier step computed rather than recomputing it from a narrower
  source, or the two share one function, so a part one of them adds cannot be
  forgotten.

- An Aura stayed on the battlefield attached to an object its enchant ability no
  longer allowed, and an Aura that became a creature stayed attached. The
  state-based action for Auras (CR 704.5m) asked only whether the enchanted
  permanent had protection from the Aura, because the only Aura then in the pool
  enchanted "creature or Vehicle" and made its creature a Vehicle. An Aura put
  onto the battlefield other than as a resolving Aura spell entered attached to
  nothing and died, where CR 303.4f lets its controller choose what it enchants.
  Found and fixed while adding Animate Dead, whose enchant ability changes on
  the battlefield: `attach::may_enchant` asks every enchant ability the Aura has
  now (CR 702.5c) and CR 303.4d, the state-based action and the attach
  instruction both ask it, and `replacement::enchants` makes the CR 303.4f
  choice. Prevention: a rule with a general condition ("an illegal object") is
  written in general and not narrowed to the cards of the day; a doc comment
  that says "the one implemented card does X, so" marks code to revisit when a
  second card arrives.

- **Storm copied nothing once its spell was countered.** With Brain Freeze or
  Tendrils of Agony on the stack, countering the spell in response to its storm
  trigger left the trigger with nothing to copy, though the rules copy it from
  its last known information (CR 113.7a, 608.2h). `actions::copy::instruction`
  copied only spells still on the stack, because the stack entry holds the
  targets, X and costs paid a copy takes, and `State::take_off_stack` dropped
  the entry. Fixed: `take_off_stack` keeps the entry and copiable values of a
  spell that an ability of its own still names (`State::departed_spell`), in
  games whose cards copy their own spells, and the copy reads it. Prevention: an
  effect that reads its source names, in its vocabulary entry, what it does when
  the source has left its zone, and each such entry gets a scenario that removes
  the source first.

- **A delve spell that needed restricted mana could not be cast.** With a Cavern
  of Souls that chose Zombie as the only land and six cards in the graveyard,
  Gurmag Angler was not offered: the six cards pay {6} and only the Cavern's
  colored mana can pay {B}. The legality check tries restricted mana and delve
  as two separate fallbacks (`casting::legal::pays_otherwise`), and the delve
  fallback (`casting::delve::delve_pays`) asked for a payment for no spell
  (`mana::Paying::NOTHING`), which restricted mana never pays. The casting
  machine itself passed the spell (`Paying::entry`), so only the check was
  wrong. Nothing caught it because the reference payability check
  (`reference.rs`) only checked payments for no spell, and no scenario combined
  delve with restricted mana. Fixed: `delve_pays` takes the face and pays for
  the spell (`Paying::casting`), and the reference now also checks each card in
  hand as a spell, counting the restricted mana it accepts. Prevention: a
  function that answers "can this spell be paid for" takes the spell, never a
  default `Paying`; a check of a new kind of payment adds the reference's
  version of it in the same change.

- A copy of an instant or sorcery that had resolved stayed in the stack zone
  with no stack entry, and a copy of a creature spell never reached the
  battlefield. Copies of spells are objects in the shared token pool marked as
  tokens, and `event::move_batch` skipped every token outside the battlefield,
  which CR 111.8 says can't change zones. Found and fixed in the change that
  added copies (Fork, storm). A token on the stack is a copy of a spell, which
  moves as a spell does: `move_batch` now lets it leave the stack, and the
  state-based check ends it in any zone but the stack (CR 704.5e). Prevention: a
  rule written for one kind of object ("a token") names in a comment the zones
  it was written for, and a new kind of object that shares the representation
  gets a test of each zone change it makes (`tests/spell_copies.rs`).

- A landwalk keyword that a static ability grants ignored text changes of the
  permanent with the ability. Lord of Atlantis whose "Island" Mind Bend changed
  to "Swamp" still gave other Merfolk islandwalk instead of swampwalk.
  `LayerChange::resolve` read the color words and subtypes of a modification
  through the source's `Words`, but passed `Modification::AddKeywords` through
  unchanged: landwalk keywords are plain bits in `Keywords`, not a word type, so
  the compiler did not ask for a reading. The layers read a permanent's own
  landwalk through its words, which is why the gap went unseen. Found and fixed
  in the change that added Lord of Atlantis: `resolve` reads granted keywords
  through `Words::landwalk`. Prevention: hold a landwalk's land type as a
  private word type, as filters hold subtypes, so that reading it without the
  source's words does not compile.

- Tarmogoyf in a graveyard, hand or library read as 0/1, its printed values,
  where CR 604.3 says its characteristic-defining ability works in every zone;
  Adeline, Resplendent Cathar off the battlefield had power 0. `State::power`
  and `State::toughness` answered an object off the battlefield with its
  copiable values, because only the rules could evaluate the ability's amount
  and the kernel cannot call the rules. A filter such as "power 2 or less" over
  cards in a graveyard would have accepted a large Tarmogoyf. Fixed by
  evaluating, in the kernel (`vellum_kernel::defined`), the amounts the card
  table admits in a characteristic-defining ability, behind one test of
  `Capability::DefinesPt`. Prevention: a kernel query that answers "elsewhere"
  with a fallback names in its doc comment which rules the fallback ignores, so
  a reader sees the gap; a card whose ability defines a characteristic gets a
  scenario that reads it off the battlefield (`Assertion::PtIn`,
  `Assertion::Colors`).

- An ability activated before any text change was in force read its source's
  text as it was when the ability resolved, not as it was when the ability went
  on the stack. Circle of Protection: Red's ability, with Mind Bend changing
  "red" to "white" on the Circle in response, offered white sources. A stack
  entry noted its source's words only while some text change was in force, and
  the value an entry starts with meant "read the source's words now", which was
  right only for a mana ability that never goes on the stack. Found and fixed in
  the change that added text changes: an entry starts as printed, and the
  resolution of a mana ability says "read now" itself. Prevention: the default
  of a field that records what was true at a moment is what a game without the
  mechanism records (here "as printed"), never "look it up later".

- An instruction that deals damage counted the damage it proposed as dealt, so a
  follow-up that reads "the damage dealt this way" (`Amount::ThatMany`,
  `Condition::Did`) would have seen 3 damage when a prevention shield let only 1
  through. `damage::deal` applied the replacement and prevention effects but
  returned nothing, and `damage::instruction` added the amount it had asked for.
  No card of the pool reads the outcome of damage yet, so no game was affected.
  Fixed by having `deal` return the damage it dealt and summing that. Found in
  review (commit c00e2222 introduced the damage proposal). Prevention: a
  function that applies replacement effects to a proposal returns what actually
  happened, and its callers report that, never the proposal.

- Jace, Wielder of Mysteries' +1 aimed at its controller milled Life from the
  Loam, and the draw that followed in the same resolution was not offered dredge
  3\. `replacement::may_ask`, read as a resolution or a step's turn-based actions
  begin, held only while a dredge card already sat in a graveyard. A run that
  began with it false ran on the committed state, which cannot pause, so the
  dredge choice it met later took its first candidate, declining. Fixed by
  making `may_ask` hold in every game that has a dredge card
  (`Capability::Dredge`), wherever the card is. Prevention: whether a run can
  pause is decided from what the run could reach, not from the state as it
  begins; a cheap test of the start state is only sound when no step of the run
  can change its answer.

- A dredge offered for the draw step's draw was first asked over the upkeep: the
  end of the upkeep and the whole draw step ran on a copy, and a pause discarded
  the copy, so the committed state was still in the upkeep while the question,
  replayed for the viewer, showed the draw step. The app would have shown a
  decision in a step that had never been shown to begin. A session test that
  plays fuzz decks found it before it landed. Fixed by beginning the step on the
  state itself and running only its turn-based actions on the copy
  (`Pending::StepActions`). Prevention: a run that can pause starts at the
  latest point that is the same for every answer, so the committed state shows
  everything the question is asked after; the session tests' check that each
  step is seen as it begins holds any new pause to that.

- A card manifested while a "nontoken creatures that weren't cast are exiled
  instead" replacement applied went to exile, but the opponent was made to
  forget it, so a card in a public zone was hidden from them and the engine's
  knowledge invariant failed. `actions::manifest::manifest` moved the card and
  then always made the players who had not seen it forget it, assuming it was
  now a face-down permanent; a replacement can put it anywhere. A fuzz game with
  Containment Priest and Abhorrent Oculus found it. Prevention: code that runs
  after a move reads where the object ended up (its zone and face) rather than
  where it asked to send it, since every move goes through the replacement
  pipeline.

- The test of whether the order of permanents entering the battlefield together
  could change the layer results (CR 613.7m, `layers::order_may_matter`) read
  what a static ability's filter reads only for a set "each X", not "each other
  X", so Opalescence's effect read no card types there while the dependency test
  (CR 613.8) said it read them. No game with the implemented cards showed it,
  because a dependency orders such effects before timestamps do. Found in
  review: the two tests had each written out what finding a static ability's
  existence and set reads. Prevention: one function, `apply::existence_reads`,
  answers it for both; a fact two tests need is computed in one place.

- A replacement of an opponent's draws ("If an opponent would draw a card, you
  win the game instead") would have made the drawing player win. What happens
  instead of a draw names players such as "you", and `drawing::draw` read them
  for the player drawing, which was right only while a draw replacement could
  replace nothing but its own controller's draws. Widening `Replaced::Draw` to
  name whose draws it replaces broke that unstated assumption; a unit test for
  the new case found it before it landed. Prevention: `replacement::draw`
  returns the replacement's controller beside what happens instead, so the
  reader of those players has the right player in hand and no other to choose. A
  function that reads `Players` should take the player they are read for from
  the source of the ability, never from the event it is about.

- Five card definitions did less than their Oracle text said, and every check
  passed. Thieving Skydiver stole an Equipment without attaching it to itself
  ([CR 701.3a](https://yawgatog.com/resources/magic-rules/#R7013a)): its comment
  said "No Equipment is among the cards", though Kaldra Compleat was in a
  decklist. Damn's creatures could have regenerated
  ([CR 701.19c](https://yawgatog.com/resources/magic-rules/#R70119c)), which
  nothing showed because no card regenerates yet. Currency Converter would have
  exiled a discarded card that a replacement effect had already sent to exile,
  because its definition said "that card", not "that card from your graveyard".
  Elite Spellbinder said "cast" for "play", and Subtlety's text rendered
  differently; those two behaved correctly. The XMage and Forge oracles only
  compare the two engines inside the scenarios the card's author wrote, and an
  author who skipped a clause also wrote no scenario that reached it. Found by
  the Oracle text diff (`just card render`) the day it landed. Prevention: the
  `card-text` check fails CI on any difference between the words of a card's
  rendered text and of its Oracle text that `data/card-text-allowlist.json`
  doesn't pin as wording or as a partial escalation, so a left-out clause can't
  land quietly. The test `every_mutant_of_a_card_is_killed_by_its_scenarios`
  changes each part of a card's effect data to a neighbouring value and fails
  when none of the card's scenarios tells the change from the card, so a clause
  can't be written and left untested; generated scenarios start from witnesses,
  positions such as a creature with a regeneration shield, under which a field
  of an entry matters. When a scenario needs a card nobody has implemented,
  implement one, even one in no deck: Leonin Scimitar exists so that the
  Skydiver's attach is tested in all three engines.

- A continuous effect on a locked-in set was applied to only some of its
  members, or to none, once the set was large (CR 611.2c, 613.7). The layers
  listed one entry for each permanent an effect changed, in a list of 192, and
  threw away the push that did not fit: three +1/+1 effects on 120 creatures
  left them 3/3 and 4/4 where each should be 5/5, with no stall into `Large`.
  The comment beside the push argued the list could not fill, which was true
  until an effect could change more than one object. Found by the milestone 4
  audit (by-w8gv.8.1) before any card made such a set; fixed in by-w8gv.8.3,
  where an effect is one entry whatever it changes and a full list stalls the
  game. Prevention: never bind a fallible push to `_`. A list whose bound is
  argued takes `Queue::push_bounded`, which checks the argument in debug builds,
  so the scenarios and `just fuzz` trip on a wrong one; any other propagates
  `Full`. The `discarded-push` check keeps `let _ = ....push(` out of the
  kernel, the rules and the cards.

- A continuous effect on a permanent past the 256th on the battlefield changed
  another permanent instead (CR 613.1). The layers kept an effect's battlefield
  position in a `u8` and narrowed it with `as`, and `Large` holds more
  permanents than a byte numbers: +3/+3 on the permanent at position 300 went to
  the one at position 44. Triggers that count attackers or created tokens
  narrowed the count the same way, so 300 attackers read as 44. Found by the
  milestone 4 audit (by-w8gv.8.1); fixed in by-w8gv.8.3. Prevention: a position
  or a count that grows with the layout has the layout's index type
  (`L::Index`), never a byte, and is converted with `index` or `try_from`, which
  cannot narrow in silence. A count that must fit a byte saturates and says so.
  `as` is for an enum's discriminant or a number a constant bounds.

- Two objects of one card were offered as one candidate when they differed only
  in what another record of the state said of them: a permanent that exiled a
  card until it leaves and its twin that exiled none
  ([CR 610.3](https://yawgatog.com/resources/magic-rules/#R6103): "Some one-shot
  effects cause an object to change zones 'until' a specified event occurs"), a
  permanent with a card exiled with it (CR 607.2a), a creature wearing an
  attachment that changes none of its layer results, a creature that a triggered
  ability on the stack, waiting or delayed will act on without targeting it, and
  two spells of one card on the stack with different targets. So a player
  bouncing one of two Portable Holes could not choose which, though one returns
  a card and the other does not, and one countering either of two removal spells
  was not asked which creature to save. `State::signature` compares what the
  state holds about an object itself; what holds a reference to it was a list
  the engine kept by hand (`cast::referenced`, `combat::related`: stack targets,
  the sources of abilities, combat), which each new reference had to be added to
  and four were not. Two waiting triggers of twins were compared by signature
  alone, with no list at all. Found by the audit after milestone 4
  (by-w8gv.8.1), the spells while fixing it; as old as each reference. The
  kernel now answers `State::named` beside the fields it reads, each store says
  which slots its own entries name (`Store::names`), and the engine's lists are
  gone. Prevention: one query, in the crate that owns the fields, for "what
  refers to this object"; a store cannot be written without answering it, and
  the Memos store's invariant holds a new kind of memo that names a slot to it.
  A field outside the stores that names a slot is still held to it by the
  query's rustdoc alone; renaming two slots through the `Relayout` walk and
  comparing the states would hold every field without a list, and was not built
  (by-w8gv.8.2 says why).

- Two objects of one card were offered as one candidate while different
  continuous effects were on them, whenever the effects came to the same layer
  results today: a creature with +1/+1 until end of turn and its twin with +1/+1
  for good, or a member of an effect's locked-in set and a creature the same
  size without it. `State::signature` compared a permanent's layer results,
  which say what its effects make of it now and not for how long, so the player
  could not choose between two objects that lead to different games
  (architecture §7.2). The rules kept a separate list of the objects an effect
  that shows nowhere is on (a permission to cast, a spell's terms) to cover the
  rest. Found by the review of the stores (by-w8gv.7.11); as old as continuous
  effects. The signature now compares the effects on each object (`EffectsOn`),
  behind the bit test it already paid, and the list is gone. Prevention: what
  makes two objects interchangeable is everything the state holds about them, so
  a store answers "what do you hold about this object" once, for the signature,
  and a test of a new store shows two objects that differ only in it are told
  apart.

- The lands one effect untapped came untapped in slot order
  (`EffectCtx::untap_up_to_lands`, Teferi, Hero of Dominaria's +1 and Time
  Spiral, walked the chosen set in candidate order), so the order of the untap
  events, which the UI animates and a "becomes untapped" trigger would follow,
  depended on slot numbers. The effect untaps them together
  ([CR 701.26b](https://yawgatog.com/resources/magic-rules/#R70126b): "To untap
  a permanent, rotate it back to the upright position from a sideways
  position"), so they now go in battlefield order (`State::in_game_order`).
  Found by the audit of every walk of a set (by-w8gv.5.6); no scenario caught
  it, because the three slot numberings compare positions, which are the same
  whichever land untaps first, and the one scenario untapped two Plains.
  Prevention: a set whose members an effect acts on one by one goes through
  `in_game_order`; and a test of an order that only events show watches the
  events under every numbering (`vellum_scenario::watch_with`), with cards that
  differ.

- Three reads answered one rules question differently, depending on who asked: a
  filter's mana value left out a spell's X where the interpreter's counted it
  ([CR 202.3e](https://yawgatog.com/resources/magic-rules/#R2023e): "X is
  treated as the number chosen for it while the object is on the stack"); a
  token that was 1/1 by a copy's exception read as its card's size once it left
  the battlefield (CR 707.9b); and last-known information of a face-down
  permanent named its hidden card, which a copy made from it would have been (CR
  707.2, 708.2). No card of the pool reached any of them. Found moving the reads
  into `vellum_kernel::query`. Prevention: one query per rules question, named
  for its rule, with the definition index private to the kernel, so a second
  answer cannot be written beside the first.

- Declared attackers tapped in slot order (`combat::finish_attack` walked the
  attackers' `Bitboard`), so the order of the tap events, which the UI animates
  and a "becomes tapped" trigger would follow, depended on slot numbers. The
  taps are simultaneous under
  [CR 508.1f](https://yawgatog.com/resources/magic-rules/#R5081f): "The active
  player taps the chosen creatures." They now go in battlefield order. Found by
  running Teferi, Time Raveler's scenarios with the decks' slots renumbered.
  Prevention: every card's scenarios now run under three slot numberings
  (`every_card_has_scenarios_and_they_pass`) and must trace the same; never let
  a `Bitboard`'s iteration order reach an event.

- Casting Abhorrent Oculus exiled graveyard cards before activating the mana
  abilities used to pay for it. This violated
  [CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g): "Mana
  abilities must be activated before costs are paid." The freedom to order
  ordinary payments under
  [CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h) applies to
  spending mana and exiling cards, not to activating mana abilities. The
  casting-order fix activates mana abilities and spends the mana before opening
  the exile-cost choice. Prevention: model mana production separately from cost
  payment, and test event order across automatic and manual payment, including
  sacrificed mana sources and cancellation. A visually late mana animation can
  expose an engine sequencing violation, not just a UI defect.

- Moving mana payment before exile selection changed the order of saved cast
  decisions. A historical explicit exile choice followed by a mana plan could no
  longer replay. Version 7 reorders completed costs with their undo boundaries;
  an interrupted cast without a payment choice resumes at that choice with
  unfinished exile picks restored. Prevention: test historical complete and
  partial cost sequences, alongside migration idempotence and current-save
  reloads, when changing decision order. Exact replay also counts a resumed
  checkpoint only once when the new log repeats its opening board.

- Exile costs counted a Treasure sacrificed for mana as a graveyard card while
  the cast was still pending. Moving mana payment before the exile chooser
  exposed the extra candidate and could let a token pay a card cost. Tokens are
  not cards (CR 111.6), even before state-based actions remove them. Prevention:
  check card identity when listing candidates and building the
  `Cards<Graveyard>` passed to the payment function. Its compile-fail doctest
  rejects a token's slot set. The Oculus Treasure scenario covers the interval
  between payment and state-based actions.

- A slot could reuse its first incarnation after 65,536 zone moves, library
  rebinds or token removals, so a stale reference could name the current object.
  Each increment now checks for exhaustion and stalls the game at the capacity
  limit. A kernel test exercises the last valid incarnation and checks that the
  original reference stays stale.

- A paused resolution's runs disagreed on what was known: each pause kept in the
  committed state what its run had shown, and the next run started from that, so
  a card shown after one question was known before it. When Thirst for
  Discovery's first discard went to the graveyard, the opponent knew that
  Plains, and the next run merged it with the Plains they had already seen; the
  first discard then had other candidates, its recorded index named another
  Plains, and the second discard's index was out of range (a panic in a live
  game). Prevention: answers recorded by index are only as stable as the
  candidates they index, so every run of a paused body must start from the same
  state (`Resolving::knowledge` holds what was known as it began); a test that
  pauses over copies known to different players holds it. Rules knowledge and
  chance's "first time anyone learns it" then differ inside a run, so the sink
  carries what earlier runs revealed and chance counts each once; the frozen
  corpus caught the double reveals.

- More slot-order ties, found by replaying 68 saves under another seed: a
  floating effect named its source by slot, so once the source was shuffled into
  a library and its slot rebound, `State::off_board` (and the grant source the
  layers read) named whatever card the slot then held; combat damage left over
  after a division went to the chosen or remaining blockers in slot order;
  `collapse` merged a copy in hand the opponent had seen with one they hadn't,
  so which one was played, and what they still knew, followed slots; and a
  save's object description lacked the owner, so of two Mana Crypts one player
  controlled, a replay targeted the one in the lowest slot. Prevention: an
  effect keeps its source's card, not its slot (CR 113.7a); order by battlefield
  order, never by slot; a candidate signature and a save's description must
  cover everything that can make two choices lead to different games (owner, who
  knows it); the ignored sweep in `vellum_session_tests/tests/chance.rs` replays
  68 games under another seed.

- Choices the engine and session make for a player depended on slot numbers,
  which the deck deal and every shuffle choose at random: mana sources of one
  rank sorted by lowest slot (`mana::Sources::of`), a class's members tapped in
  slot order, the human's look-ahead met hand costs in slot order before its
  bounded search gave up, and an answer inside a paused resolution was described
  in the committed position, where `collapse`'s lowest-slot pick among
  interchangeable cards could be the copy just drawn (still in the library
  there) or the one already in hand. So the same game dealt by another seed
  tapped other lands, and a save replayed under another seed went elsewhere.
  Found by replaying saves under another seed. Prevention: never let a slot
  number, or a list built in slot order, break a tie: order by card, then by
  battlefield order; test every behavior that must not depend on randomness by
  replaying under another seed.

- Knowledge of hidden cards is kept per slot, so a card a player saw in the
  opponent's hand (fatesealed, then drawn) stayed known after the opponent
  brainstormed, though nothing shows which hand cards went back on the library
  (CR 400.2, 402.3); the UI kept showing it face up in their hand.
  `zone::move_to_place` now makes the other player forget the moved card and the
  whole hand when a card goes from a hand to a library. Prevention: treat every
  move between hidden zones as a question of what each viewer can still tell
  apart, in the one zone-move chokepoint, and test knowledge after each such
  move, not just after reveals.

- Decisions collapsed an activated ability's source with an interchangeable twin
  (`engine::collapse`, which keeps only the objects `cast::referenced` names
  apart), so with two Strip Mines the target decision offered one, and taking it
  aimed the ability at its own source, sacrificed as its cost, rather than the
  twin (CR 601.2c, 601.2h, 602.2b). Found by a generated oracle scenario, where
  XMage destroyed the twin. Prevention: derive "interchangeable" from everything
  a pending object refers to, the stack entries' sources as much as their
  targets, in one place both the stack and collapse read; generated scenarios
  check name-equal candidates against the oracles.

- The battlefield's cached trigger listeners (`State::listening`, found by the
  layer recompute) counted face-down permanents by their hidden card, so masking
  or determinizing that identity for a viewer left the cache describing cards no
  longer there while the layer results stayed clean. A face-down permanent has
  no abilities (CR 708.2a), so no trigger was lost, but the cache was wrong; its
  debug assertion caught it in the expert's combat simulation. Prevention: cache
  only what the layer results themselves depend on, so any change that leaves
  them clean leaves the cache right too, and check every cache against a fresh
  computation in debug builds.

- After a mulligan the engine asked for the cards to put on the bottom before
  the keep decision, so a player chose what to bottom from a hand they might
  then shuffle away, and "keep" described a bottom already done (CR 103.5).
  Prevention: derive the bottom count from the keep itself (`start::keep`), the
  one place a hand becomes the opening hand, so no other step can create it.

- The payment solver ignored Treasures, so under auto and greedy payment a
  spell, ability or "unless pays" cost payable only with one was not offered;
  the Treasure was instead offered as five standalone activations at every
  priority, to float mana first (CR 111.10a, 605.3a, 601.2g). Prevention: feed
  every mana ability into one source list the solver, the prefilter and manual
  payment all read, marking a source's cost (sacrifice, life) as an attribute of
  the plan rather than keeping a second, parallel path for the abilities that
  cost more than {T}.

- Taking back an unpaid cast (`vellum_session`'s `Game::cancel`) judged "still
  casting" by `Pending::Casting`, which the engine also uses to choose a
  triggered ability's targets once a cast is complete (CR 603.3d), so a cast
  trigger's target prompt would have offered to rewind a paid spell. Found in
  review. Prevention: give a trigger's targeting its own pending variant, or a
  query such as "a cast awaits payment", so no caller has to know the flag.

- A token copying a face-down permanent still held the original's hidden card,
  masked only by knowledge, so `Observation::determinize`, which redeals unknown
  deck slots alone, handed it to the searching agent unchanged, and every
  face-down rule needed a token exemption (CR 707.2, 708.2). Prevention: a copy
  is a token of its copiable values, never of a hidden card; the face-down copy
  is a token of the public synthetic card `FACE_DOWN_COPY`, so no hidden
  identity exists outside the deck slots that determinization redeals.

- Fractured Identity's copy of a face-down permanent kept the original's card
  and face down, so the copy's controller knew the hidden card, could turn the
  copy face up for that card's cost, and both players saw it as the copy left
  (CR 708.2, 701.40b, 708.9). Prevention: treat "the card behind a permanent" as
  its own query that tokens answer with none, rather than reading `card` and
  `face` directly wherever a face-down rule applies.

- A token copy of a transformed double-faced permanent (Fractured Identity on
  Jace, Telepath Unbound) took its front face's mana value, as the original
  does, where CR 712.6d makes a copy of a back face 0, so mana value filters
  such as Portable Hole's misjudged it. Found in review of b2d02dd. Prevention:
  derive a characteristic from one function of the object's copiable values
  (card, face up, token), not from the face alone, so each new way of creating
  an object meets every rule keyed on how it was made.

- A token copy of Currency Converter (from Fractured Identity) exiled cards
  "with" itself, then left the battlefield and ceased to exist.
  `zone::cease_to_exist` reset the slot without unlinking those cards, so they
  named an empty slot, which the next token to take it would have inherited (CR
  607.2a, 400.7). Prevention: route every change of a slot's object through one
  function that clears the links into it, rather than repeating the clean-up at
  each site; the fuzz invariant on links found it once a token could carry a
  linked ability.

- Winds of Abandon counted each exiled creature for its controller but, when a
  replacement kept one from exile, took the correction from its owner's count,
  so a stolen creature could cost the wrong player a basic. Prevention: split
  the objects by the player that matters once, before they move, and derive
  every count from that one split rather than recomputing who it was.

- Saves still depended on slot numbers and candidate order, found by the save
  format's perturbation tests: a batch of objects moved in slot order, so cards
  put into a graveyard together (a wrath, combat deaths, a mill) lay in an order
  the seed chose, and Abhorrent Oculus's exile cost, which counts from the
  bottom of the graveyard, offered other cards; mana sources of one class (an
  Island and Sink into Stupor's land face) sorted by the card in their lowest
  slot, so the payment tapped other lands; and an answer named a permanent too
  loosely to tell a token copy from its card, a summoning-sick creature from
  another, or an attacker of a planeswalker from one of the player, nor which of
  a permanent's two triggers it ordered. Prevention: no engine ordering may come
  from a `Bitboard`'s iteration where the order outlives the call; key it on
  something the rules see (battlefield order, library order, name). Run the
  perturbation tests over freshly frozen saves after any change to how answers
  are described.

- A triggered ability with no targets went on the stack (CR 603.3) without
  emitting the stack announcement. If it resolved before the next view, the UI
  could show its effect without animating the ability from its source.
  Prevention: finish putting abilities on the stack through a shared
  announcement path, regardless of whether they ask for targets.

- The effect interpreter counted a target twice when an instruction set out to
  move it and could not, as when "exile target ... until this leaves the
  battlefield" resolves after its source has left (CR 610.3b): the target was
  marked moved before the move, so a later "its power" or "its mana value" added
  the last known value to the one it still had. Prevention: do not keep a flag
  for what the state already says. Whether an object moved is whether its
  reference is still current, so the register now only says that its last known
  information was noted.

- "Their controllers", said of what an instruction had just moved
  (`ControllerOf(Objects::Those)`), named each card's owner: the interpreter
  read the controller of a card where it now was, a graveyard or exile, where a
  card has none (CR 108.4a), though it kept who controlled each as it left for
  counting them (CR 608.2h). A permanent controlled by another player than its
  owner charged the wrong player. No card said it yet. Beside it, "if it was a
  [filter]" of a target the effect had moved was held only by a debug assertion,
  so a release build answered no. Prevention: one rule for what a moved object
  was. Each expression that needs last known information either reads a register
  the interpreter keeps, or the definition check refuses it as the card compiles
  (`Malformed::LastKnown`); a comment promising a value is no guard, and neither
  is an assertion a release build drops.

- A counted cost's cards (Abhorrent Oculus exiling six from a graveyard) and the
  cards of a put-back (Brainstorm) each moved as its own event, one per pick,
  though CR 601.2h pays a cost whole and CR 401.4 puts the cards in the library
  at the same time. Scripts read simultaneity from the engine's groups, so they
  showed one beat per card. The move came where the pick was answered, and a
  group cannot stay open across a decision. Prevention: when the rules do one
  thing to cards chosen one at a time, keep the picks (`Casting::chosen`, or a
  set in the resolution as `dig` does) and move the cards in one batch after the
  last; never move a card where its pick is answered.

- A permanent that had lost all its abilities in a `Small` game was widened into
  `Large` with only its first sixteen abilities lost: "all lost" is every bit of
  the layout's mask (`AbilityMask::ALL`), and widening copied the bits, so a
  `u16` of ones became a `u64` with sixteen. The widened game differed from one
  played wide all along (`a_widened_game_plays_on_as_the_small_one`), and a face
  of more than sixteen abilities would have kept the rest. Found and fixed in
  the change that added the mask. Prevention: a value that means "everything" is
  relayouted as that meaning (`widen_mask` maps `ALL` to `ALL`), never as its
  bits; a flag or an enum for "all" would make the copy impossible to get wrong.

- A static ability whose permanent lost it to another effect of the same layer
  still applied. The recompute asked whether each permanent still had its
  ability at the head of the layer, before any of the layer's effects applied,
  so Urborg, Tomb of Yawgmoth entering after Blood Moon still made every land a
  Swamp, and a creature's own layer 6 ability still applied under a "creatures
  lose all abilities" with an earlier timestamp. CR 613.8a makes such an effect
  depend on the one that removes its ability, and CR 613.8b applies it after;
  with no dependencies the head-of-layer check was the closest approximation.
  Found and fixed in the change that added dependencies: the existence of a
  static ability is asked as its effect comes up, after the effects it depends
  on. Prevention: a fact that an effect of the same layer can change is read
  where the effect applies, never cached at the layer's head; each effect's
  declared reads and writes (`LayerChange::writes`, `dependency::reads`) say
  which facts those are.

- A static ability that reads whether a permanent is tapped went stale when the
  permanent tapped. Builder's Blessing ("untapped creatures you control get
  +0/+2") kept its bonus on a creature that had tapped to attack, because
  `State::set_tapped` never marked the layer results stale, and the layers read
  `Filter::Tapped`. The test of the filter marked the results stale by hand
  (`forget_derived`), so it passed. Found by the card's scenario, which the
  layer reference check failed ("layer results differ from a fresh recompute").
  Fixed in the change that added the card: `Inputs::TAPPED` says that a
  permanent on the battlefield asks, and `set_tapped` marks the results stale
  only then. Prevention: every field a filter or condition can read has an
  `Inputs` bit and a mutator that checks it, and a test of such a read changes
  the field through the mutator the rules use, never an arranger that marks the
  results stale itself.

- **Choosing a creature type as a permanent entered allocated on the heap.** The
  allocation test (`vellum_search/tests/allocations.rs`), which plays random
  games from fuzz decks, counted four allocations once Cavern of Souls joined
  the card pool: it was the first card to choose a creature type as it enters.
  Two places added for chosen values allocated: `ChosenValue::candidates` boxed
  the iterator of each kind (`Box<dyn Iterator>`), and `Sink::chosen`, the
  values a batch of entering permanents chose, was a `Vec`. No test reached
  either with a card that chooses a creature type, so the allocation-free hot
  path (§18) silently broke. Fixed: the candidates chain one iterator of each
  kind, all but one empty, and `Sink::chosen` is a fixed queue of four, `Full`
  past it. Prevention: a new kind of choice gets a card in the fuzz pool in the
  change that adds it, so the allocation test plays it; and lists on the event
  sink are fixed-capacity queues, as the kernel's other lists are.

- **A copy of a spell that resolved before the next view was never put on the
  stack in the script.** `vellum_cli script-check` failed every Fork and Brain
  Freeze moment: the copy's effects named it as their cause, but no step put it
  on the stack. The script builder takes the record of an object moving to a
  zone from the view, or from the table before it. A copy has no card, so once
  it has ceased to exist neither one has a record of it, and the builder left
  out its arrival on the stack and, with that, its departure. Fixed: the session
  records each copy's record and stack item from the engine's stack arrival
  (`Heard::copies`), and the builder uses it when no view has the copy.
  Prevention: any object that can come and go within one view (copies, tokens)
  needs a record from the event that makes it, not from the view after it; the
  script checks catch the gap only when a spec moment plays it, so a new kind of
  object gets a spec moment in the change that adds it.

- **Fork's copy stayed red when a text change made Fork's "red" read "blue".**
  Crystal Spray on Fork, changing "red" to "blue", should make Fork's copy blue,
  since "except that the copy is red" is a color word of Fork's text (CR 612.1,
  CR 707.9b). Vellum made it red: `CopyChange::Colors` held a plain `Colors`,
  and a copy's exceptions are read lazily from the card, so nothing read them
  through the copier's text changes. Fixed: `CopyChange::Colors` holds
  `ColorWords`, which can only be read through an object's `Words`, and the
  copiers make copies with `Copiable::with_addition_read`, which records the
  colors as the copier's words read them when they differ from the printed ones.
  Prevention: every value in the card vocabulary that a card's text names as a
  color word or subtype is a word type from `vellum_card::words`, so a reader
  that skips the text changes does not compile.

- **Thespian's Stage copying itself stalled the game after a few turns.** Each
  time Thespian's Stage became a copy of itself (or two Stages copied each
  other), its copiable values gained its copy exception, "except it has this
  ability", once more. The list of exceptions holds three in the `Small` layout
  and eight in `Large`, so a few activations moved the game to `Large` and the
  ninth ended it `Stalled(Capacity)`, on a line any rollout or fuzzer can play
  for {2} a turn. Fixed: `Copiable::with_addition_read` does not add an
  exception the values already carry when carrying it twice would change
  nothing. A repeated `Has` is collapsed only for an ability whose instances
  can't be told apart (activated and mana abilities, CR 113.2c), and a repeated
  value-setting exception only when it is the last one (CR 707.9b). Prevention:
  any list that grows each time a repeatable action resolves needs a test that
  repeats the action past the list's capacity; the fuzzer reaches such lines
  only by chance.

- **A static ability that changes a rule for players did nothing until its kind
  was listed twice.** Platinum Emperion's "Your life total can't change" let
  Lightning Bolt lower its controller's life, while the same change made by
  Teferi's Protection's resolved effect worked. The layers collect a static
  ability's rule change for players only when the card table's set of such
  changes holds it, and `RuleChanges::of_players` built that set from a
  hand-written list of three kinds, separate from `RuleKind::of_players`, which
  already named the new `RuleKind::Player`. Found by the card's scenarios and
  fixed in the change that added the kind: `RuleChanges::number` now adds each
  change whose kind `RuleKind::of_players` names to the set, so the two can't
  disagree. Prevention: derive a set from the one predicate that defines it,
  never from a second list of variants.

- **A turn-start checkpoint with a merged permanent claimed to be complete.** A
  checkpoint records each permanent by its own card, and `State::off_board` says
  what a rebuild from it would lose. A mutated permanent's other cards (CR
  731.2) sit in `Zone::Merged`, which no checkpoint lists, but `off_board` did
  not mention them, so the save offered a board that could not be rebuilt with
  Gemrazer's card under its creature: the rebuild lost the card or failed on the
  library's count. Fixed: `off_board` reports a battlefield permanent with a
  non-empty pile, as it already reported a phased-out one. Prevention: a new
  zone or a new store entry that outlasts a turn needs a line in `off_board` or
  in the checkpoint; a check that every scenario's turn-start checkpoint either
  rebuilds to the same board or says why not would find the next one.

- **Ignite's build repair cleared the binary that failed to link, not the
  damaged library it linked.** In a landing tree, the Vellum 3D product failed
  five times in twelve hours, and tip verification held `master` back for over
  two hours: the binary `record` failed to link for `.llvm.<n>` symbols that
  `libvellum_inspect-<hash>.rlib` referenced but no longer held, because that
  library held objects from two compiles. The build manager clears and rebuilds
  a crate whose failure looks like damage to the tree's build, but it read the
  crates only from Cargo's `could not compile` lines, which name the binary.
  Each repair rebuilt `record` and failed again in about a second. Fixed:
  `compile_failure` in `ignite_daemon`'s `build/repair.rs` also names each crate
  whose library the linker reports an object of, and the repair clears those
  too. Seeding a new tree from another tree's build did not cause the damage
  (only ticket trees are seeded, and this was a landing tree), but it copied the
  damaged library to the ticket tree it seeded. Prevention: the guard is the
  test `a_link_failure_in_a_dependency_clears_the_dependency`; a repair that
  reads a failure's output should be tested against a real output, not one
  written for the test.

- **The gate reused a pytest pass after the data file the test reads changed.**
  A landing that taught Vellum 3D's `Style` to draw box shadows also edited
  `data/vellum3d/match/supported.json`, which lists the style shapes Vellum 3D
  can express. Its gate took 19 seconds because every pytest check was a cache
  hit, and tip verification then failed four tests in `test_vellum3d_match.py`
  and `test_vellum3d_match_styles.py`, which held `master` back for over an
  hour. A pytest check's input hash covered the test's file, the modules it
  imports and its conftest files, but `vellum_tools.vellum3d.match.support`
  opens `supported.json` at run time, which no import names. Fixed:
  `data/pytest-reads.json` records the tracked files each module reads at run
  time, and the adapter adds a module's entries to the inputs of every test that
  imports it. Prevention: the guard is the pytest plugin
  `vellum_tools.ignite.pytest_reads`, which the adapter loads for every pytest
  check. Its audit hook sees every file a test's code opens and fails the test
  when the record does not list the file for the module that opened it. The same
  gap remains for check families whose run-time reads happen in a subprocess
  (node, a browser, a Rust binary), which a Python audit hook cannot see. The
  first run with the record found two more stale passes of the same kind:
  `test_ignite_rest.py` reads `ignite/checks/rest.toml` and `test_changes.py`
  reads `data/efficiency-changes.json`, and changes to those files had broken
  both tests without the gate noticing.

- **The UI checks could reuse a pass after a data file they read changed.** An
  audit of every check family's declared inputs, made after the gate reused a
  pytest pass whose data file had changed, found three UI families in
  `ignite/checks/ui.toml` with the same gap. `ui-types` runs `tsc -b`, which
  follows `src/stage/timing.ts` and `src/table/commands.ts` into
  `data/ui-conventions.json` and `data/table-commands.json`, but the family
  listed only `ui/` files. `ui-unit` gave each test's check the data paths named
  in the test's own source, so the 17 stage tests and four table tests that
  reach those JSON files through `src/` modules did not declare them.
  `ui-format` runs prettier, which honors the root `.editorconfig`, outside
  `ui/**`. Fixed: `ui-types` and `ui-format` list those files, and
  `ui/scripts/test-inputs.mjs` follows each unit test's relative imports
  transitively and lists every file it reaches outside `ui/`. Prevention: the
  import walk keeps `ui-unit` right as tests and modules change, and its test,
  `ui/scripts/test-inputs.test.mjs`, checks that a stage test declares
  `data/ui-conventions.json`. No guard sees what `tsc` or prettier read, since
  they run as subprocesses that a Python audit hook cannot watch, so their
  inputs stay a hand-kept list.

- **The search dealt any card into a face-down creature cast through Illusionary
  Mask.** An opponent's face-down permanent that Illusionary Mask cast must be a
  creature card, which every player knows, but the determinization the hidden
  search plays its worlds from (`Observation::determinize`) dealt it any card of
  the opponent's remaining deck, often a land or an instant. It also took the
  spell on the stack for a morph and looked for a card with a morph ability.
  Fixed: `observation.rs` reads what the way a card was cast face down shows of
  it (`FaceDownEvidence`): a card that remembers it turns face up as it is used
  is dealt from the creature cards, and a morph from the cards with morph.
  Prevention: `vellum_session_tests/tests/face_down.rs` deals the opponent's
  view of a Mask-cast creature on the stack and on the battlefield and holds
  every deal to a creature card. No type ties a face-down cast to its evidence,
  so a new way of casting face down must add its own case.

- **The greedy agent activated Illusionary Mask for X = 0 until the turn ran
  out.** With its lands tapped, the rollout policy scored the Mask's activation
  like any other, and with no mana for X the activation asks no question, so the
  agent activated it again at every priority and the game stalled on the
  per-turn decision limit. Fixed: the policy does not activate an ability with
  {X} in its cost while it has no untapped mana source to spare beyond the rest
  of the cost. Prevention: `vellum_search/tests/all/card_shapes.rs` plays the
  game that stalled, and every agent plays a game of each card-shape keystone
  family in `ignite check`.

- **Tarmogoyf counted only the left half of a split card in a graveyard.** A
  split card has each card type of either half in every zone but the stack (CR
  709.4c), so an instant // sorcery split card in a graveyard counts as two
  types. `State::card_types_in_graveyards` read the face that is up from the
  object's definition (`State::definition`), which for a split card is its left
  half alone, and so counted one. Fixed: in a game with a split card it reads
  the card's copiable values (`State::copiable`), which combine both halves off
  the stack. Prevention: `vellum_kernel/tests/queries.rs` holds the count of a
  split card with an instant half and a sorcery half to two. No type stops a
  reader from taking one face's characteristics directly; the review of the card
  shapes found this one by searching for readers of `definition(..).face(..)`.

- **Controller queries and `defined_pt` read `Seat::P0` for cards in a shared
  library or graveyard.** A card in a shared library or graveyard has no owner
  (`!State::has_owner(slot)`) and stores `Seat::P0` as a placeholder in `owner`
  and `base_controller`. `Players::ControllerOf`, `Run::remember`,
  `Scene::controller`, `Scene::known`, and `State::defined_pt` read
  `State::controller(slot)` without checking `State::has_owner(slot)`, so
  `Seat::P1` resolving an effect on a card in or moved from a shared zone saw
  `Seat::P0` as its controller, and a characteristic-defining ability counting
  "creatures you control" off the battlefield counted `Seat::P0`'s creatures.
  Also, `Run::you()` ignored `Registers::that_player` inside
  `Effect::ForEachPlayer`, so instructions taking cards from a shared zone
  credited the spell's controller instead of `that_player`. Fixed: `Scene` and
  `Run` check `State::has_owner(slot)` and fall back to `taker()`
  (`that_player`, else `you()`), instructions that take cards from a shared zone
  use `Run::taker()`, and `State::defined_pt` treats an ownerless card's "you"
  counts as zero. Prevention: `vellum_cards/tests/shared_zones.rs` covers
  `Players::ControllerOf` before and after a move from a shared zone,
  `Effect::ForEachPlayer` taking from a shared zone, and `State::defined_pt` in
  a shared graveyard and library. `Object::owner` now returns `Option<Seat>`,
  `None` for a card in a shared zone that no player has claimed, so every reader
  of an owner must say what "its owner" means for such a card.
  `State::base_controller_at` takes a battlefield position, where every object
  has a controller. Its compile-fail doctest rejects a library card's slot.
  `State::controller_or_owner` returns `None` for an unclaimed shared card,
  which the kernel's power query, effect resolution and off-battlefield triggers
  handle according to their rules. The trigger matcher constructs each
  off-battlefield ability with the player it is checking as its controller.
  `Observation::controller_or_owner` exposes the same query to the rollout
  policy. When scoring a target in a shared zone, the policy can treat the card
  as belonging to either side. `vellum_kernel/tests/queries.rs` checks that the
  observation reports `Seat::P1` after a claim and no player again on return to
  the shared graveyard. `State::controller` (and `Observation::controller`,
  which calls it) panics in debug builds when asked about an object off the
  battlefield with no owner, so a caller that can reach an unclaimed shared card
  must use `State::controller_or_owner` and say what it wants instead. Every
  shared-deck game in the debug test suite now checks this. Adding the assertion
  found one such caller: the save format's object description,
  `vellum_session::save::Obj::of`, which now records player 0 explicitly as it
  always had.

- **`without_floating` panicked on a source that can sacrifice itself for
  mana.** `vellum_session::game::playing::without_floating` asserts that every
  candidate after the first `Opt::Mana` is also an `Opt::Mana`. A source with
  both a `{T}` and a `{T}`-and-sacrifice mana ability (Svyelunite Temple) lists
  its sacrifice as an `Opt::Activate` after its `Opt::Mana`, so recording any
  spec moment of the Temple panicked with "mana activations come last". Fixed:
  the assertion accepts `Opt::Activate` there, and the function drops every
  candidate from the first `Opt::Mana` on. Prevention: the `svyelunite-temple`
  spec moments (`just client spec svyelunite-temple`) now play the Temple's
  scenarios through this function from both seats. No type states the list's
  order.

- **`State::words_by` panicked on a popped stack entry after `captured_words`
  cleared.** When an ability whose source had an active text change finished
  resolving and emptied the stack, `State::settle_captured_words` cleared
  `captured_words` while a text-changing effect remained active on the table.
  Building the resolving stack view in `vellum_session` then passed that popped
  `StackEntry` to `State::words_by`, which indexed `captured_words` out of
  bounds. Fixed: `State::words_by` uses `.get(...)` on `captured_words` and
  falls back to the source object's current changed words when the captured
  entry is no longer present. Prevention: `vellum_session`'s
  `undo::each_undo_in_a_shared_game_takes_back_one_answer_and_replays` builds
  resolving views after a text-changed Dandân trigger empties the stack.

- **An outlet's mana made a cost payable in payments that cannot activate an
  outlet.** An outlet is a mana ability whose cost sacrifices or taps another
  permanent the player chooses (Krark-Clan Ironworks). `Funds::pays_for` and
  `mana::payable` count what outlets could add, but only the casting steps and a
  cost paid during a resolution offer an outlet. Paying to attack under a cost
  such as Propaganda's, turning a face-down permanent face up, and paying an
  Azorius Signet's price at priority pay only from plans of plain sources, or by
  hand. So a second attacker, a face-up cost or a Signet whose cost only an
  outlet could pay was offered, and then its payment had no plan: a debug build
  panicked on "an attack offered is paid for", and a release build asked a
  decision with no options. Fixed: those three use `Funds::pays_without_outlets`
  and `mana::payable_without_outlets`, which skip the outlet search. Prevention:
  the engine test `an_outlet_does_not_pay_a_cost_to_attack`. No type ties a
  payability check to the payment that follows it, so a new kind of payment must
  still choose between the two checks.

- **Surveil, optional discard, and library search stalled when a dynamic amount
  reached 256.** Each instruction converted its `Amount` through
  `Scene::byte_amount`, which returns `Full` above 255 in both `Small` and
  `Large` before checking how many cards exist in the eligible zone. On a full
  256-card zone in `Large`, `Prompt` counters, `choices::pick_up_to`,
  `library::top`, `scry::order_on_top`, and `Event::Surveil`/`Event::Scry` were
  also narrowed to `u8`. Fixed: those instructions read the non-negative count
  through `Scene::count_amount` (`u32`) and bound it by the eligible zone,
  `Prompt::count` and `Prompt::most` widened to `u16` (keeping `Decision<Small>`
  at 312 bytes by storing `FilterIx` in `NonZeroU8`), and `Event::Surveil` and
  `Event::Scry` use `L::Count`. Prevention: `Large`-layout unit tests in
  `vellum_rules::tests::{surveil,discard,search}` resolve dynamic amounts of 256
  on both two-card zones and full 256-card zones and check the resulting events
  and subsequent instructions. The interpreter's direct static comparison also
  keeps the full zone count. The test
  `a_static_rule_does_not_treat_a_hand_of_256_cards_as_empty` checks the
  resulting loyalty permission. The class is also watched by the `crowded` tests
  in `vellum_search` (`tests/all/crowded.rs`), which play large-layout games
  that start with more than 255 permanents, so a fixed limit of the small layout
  that any of their cards reaches in the large layout stalls them.

- **One upkeep pass filed 811 regression tickets.** At 03:31 UTC on 2026-12-02,
  minutes after the hub took up a new upkeep step, `ignite-upkeep` filed one P1
  regression ticket for every switched-off regression check. Each ticket counted
  as holding `master` back, and the pool would have handed them all out. The hub
  already grouped regressions onto at most three open tickets, but only inside
  its regression filer (`upkeep::regressions::file`). The new step built its own
  creates and called `batch::apply_automatic_in` once per check, and its tests
  switched off only a few checks. The step was reverted in f4cfe646b.
  Prevention: the store refuses any automatic create labeled `regression` while
  three tickets hold open regressions, and any other automatic root ticket past
  20 in an hour (`ignite_store`'s `batch/automatic.rs`). While that hourly limit
  is reached, upkeep files one incident ticket for a person
  (`upkeep/filing_limit.rs`), added in 54cbf7315. The guard is the test
  `a_step_that_skips_the_regression_filer_gets_three_tickets_not_one_per_check`.

- **Living weapon under Doubling Season left no Equipment attached and two dead
  Germs.** A Batterskull scenario with Doubling Season on the battlefield showed
  no Germ left: the Equipment was not attached to either. Living weapon creates
  the Germs and then attaches to "those", and `actions::attach::instruction`
  attached only when the instruction named exactly one object to attach to, so
  with two Germs it did nothing and both died as 0/0 creatures. Batterskull's
  ruling says the Equipment becomes attached to one of them. Fixed: with several
  objects named, the attachment goes to the one in the lowest slot. Prevention:
  the Batterskull scenario "Batterskull under Doubling Season attaches to one of
  two Germs", which Forge also plays. No lint can state this class, since the
  instruction's object lists come from card data.

- **Ability- and player-targeting spells could not be cast while stacked tokens
  were on the battlefield.** With any stacked token (`multiplicity > 1`) on the
  battlefield, casting a spell like Stifle whose target requirement was already
  satisfied by stack abilities or players (`need == 0`) was refused. In
  `vellum_rules/src/casting/targets.rs::enough_candidates`, the `s.has_stacks()`
  branch looped over `objects` (empty for ability/player targets) and returned
  `false` instead of checking `need == 0` first. Fixed by returning `true`
  immediately when `need == 0` (original bug introduced in 82e47a26a).
  Prevention:
  `batched_triggers::stifling_one_copy_of_batched_trigger_leaves_count_minus_one`
  and
  `batched_triggers::one_million_prowess_monks_get_plus_one_once_and_stifle_splits_one`
  cast Stifle while stacked tokens are on the battlefield.

- **Scenario snapshots and assertions counted stacked tokens as one permanent.**
  In `State<Large>` scenarios (including generated oracle scenarios),
  `tokens::create` stacks identical tokens into one pool slot with
  `multiplicity > 1`, so `vellum_scenario`'s `snapshot.rs`, `assertion.rs`, and
  `Position.creatures` counted each slot as 1 instead of summing
  `s.multiplicity(slot)`. Fixed by summing `s.multiplicity(slot)` when counting
  permanents, tapped/attacking/face-down permanents, tapped mana sources, zone
  counts, creature counts, and `SnapshotRef` indices. Prevention:
  `snapshot::tests::stacked_tokens_count_by_multiplicity_in_snapshots_and_assertions`
  and `oracle:Generated/Generated+79/forge`.

- **A spell cap with any filter but "noncreature" capped the wrong spells.**
  `Governed::SpellCap { spells, limit }` reads as "at most `limit` `spells` each
  turn", but `prohibits_cast_at_x` in
  `vellum_rules/src/continuous/rule_change/cast_limit.rs` counted only all
  spells (`Filter::Any`) or, for every other filter, whether the player had cast
  a noncreature spell, and treated any limit above zero as one. A cap of one
  instant would have stopped an instant after a sorcery, and a cap of two
  noncreature spells would have stopped the second. Only Deafening Silence used
  the entry, and its shape is one the engine counts. Prevention: the card check
  refuses any other shape with `Malformed::SpellCap`
  (`check::tests::a_spell_cap_the_engine_cannot_count_is_refused`), so such a
  card fails to build and is escalated instead.

- **Saved games wrote number answers above 255 as 255.** `Act::number` in
  `vellum_save/src/save.rs` saturated every number answer except a counter
  payment to a byte, so a `Large` game's replicate count or X of 256 or more was
  saved as 255 and replayed only through the recorded index. It now writes the
  full number. No guard stops the class beyond review: a save names an answer
  through `Act`, and `Act::Number` already holds a `u64`.

- **Mana replacement outcomes remembered visited states in a `HashSet`.**
  `product_outcomes` in `vellum_rules/src/mana/changes.rs` used
  `std::collections::HashSet`, which the engine crates may not use because its
  hashing is randomly seeded. It now uses a list. The guard already exists:
  `banned::the_engine_crates_use_no_banned_types` failed on it.

- **Dungeon cards lost their generated scenarios.** `derive::walk` in
  `vellum_cards/src/derive/play.rs` kept a generated run only if one of the
  card's abilities was on the stack when a player was asked to act. A room
  ability that is alone on the stack resolves without giving anyone priority, so
  the walk of a venture never saw it, and Dungeon of the Mad Mage and Tomb of
  Annihilation (ventured into only by Acererak the Archlich) got no scenario.
  The walk now also counts a venture marker on one of the dungeon's rooms.
  Prevention: `exhaust::every_scenario` fails for any non-meld card with no
  generated scenario.

- **A stack of phased-out tokens failed the invariant check.** In a four-seat
  Commander game of greedy agents, a player cast Teferi's Protection while
  controlling stacked Human tokens, and the next `check_stacks` in
  `vellum_kernel/src/invariants.rs` panicked with "a stacked token is not on the
  battlefield". A permanent that phases out keeps its zone but is no longer "on"
  the battlefield, and the check required both. The check now accepts a
  phased-out stack. Prevention:
  `multiplayer::a_four_seat_tournament_reports_wins_per_agent` in
  `vellum_cli/tests/all/multiplayer.rs` plays that game, since a rules test of
  phasing out a token stack needs the stack-creation setup of
  `stack_creation.rs`.

- **A token made by a modal spell's mode escaped the card table's token check.**
  `CardDef::creates` in `vellum_card/src/walk.rs` read only an ability's own
  effect, but a modal spell (Kozilek's Command, Warping Wail) keeps each mode's
  effect in its `Modal`. A modal card that forgot to list a mode's token in
  `tokens` passed `GameTable`'s check and then panicked with "a token missing
  from its card's tokens" when the mode resolved; the mutation test hit this
  with Eldrazi Scion and Spawn token mutants, whose maker still created the
  original token. `creates` and `gives` now read every mode through
  `Ability::data_effects`, and the mutation code swaps a token inside modes.
  Prevention: `walk::tests::what_a_card_creates_includes_what_its_modes_create`.

- **A face that taps for different amounts was cached as one plain amount.**
  `ManaFace::of` in `vellum_kernel/src/table.rs` took the amount of a face's
  last plain mana ability, so "{T}: Add {U}" beside "{T}: Add {U}{U}" was a
  plain source of {U}{U}, while the solver's read of the face found {U}, and a
  debug assertion in `vellum_rules/src/mana/sources/production.rs` fired. Such a
  face is now read ability by ability. Prevention:
  `table::tests::a_face_whose_plain_abilities_make_different_amounts_is_read`.

- **A copy of Thespian's Stage offered the same ability twice.** A Stage that
  became a copy of another Stage was offered the copied "{2}, {T}" ability and
  the one its copy exception gives, so the card's prompt showed two buttons
  named "Thespian's Stage: {2}, {T}" (the client's duplicate check failed on
  autoplay seeds 21 and 85 with `legacy-lands`). The two instances are one
  ability ([CR 113.2c](https://yawgatog.com/resources/magic-rules/#R1132c)), so
  `extra_activation_options` in `vellum_rules/src/casting/legal/activation.rs`
  now skips a grant that `Ability::repeats` an activated ability of the face.
  Prevention:
  `ability_choices::two_alike_activations_of_a_copied_stage_are_one_way`.

- **A phased-out Saga panicked the view builder.** In an autoplay game
  (`client-autoplay:21/legacy-lands/0`) pressing "Decline" while a Saga was
  phased out crashed with "derived characteristics of a permanent". The view
  builder in `vellum_view/src/protocol/build.rs` asked for the Saga's chapters
  of every permanent whose zone is the battlefield, but a phased-out permanent
  has no layer results, and `saga_chapters` reads its subtypes from them. The
  view now asks only for permanents that are phased in. Prevention:
  `object_states::a_phased_out_saga_still_has_a_view`.

- **Power Artifact didn't reduce a mana ability's cost while paying.** With
  Power Artifact on Celestial Prism, the Prism's "{2}, {T}: Add one mana of any
  color." still cost {2} whenever the payment solver found the mana for a spell,
  because the solver (`mana/priority.rs`, `mana/rich/terms.rs`,
  `mana/lookahead.rs`) and the reference payment read the printed
  `a.cost().mana`, while only casting's activation path applied the reductions
  of `continuous/ability_cost.rs`. Those reads now go through
  `ability_cost::reduced_mana`. Prevention: the mutation neighbour that toggles
  `AbilityCost::mana_abilities`, which the rules library's scenario "Power
  Artifact makes the enchanted artifact's mana ability cost less" kills.

- **Stomp's Oracle text rendered with a "choose any target" lead-in.** The
  lead-in `choose_unmentioned_target` (`render/joins.rs`) fired whenever a later
  instruction named the ability's first target, so Bonecrusher Giant's Stomp
  ("Damage can't be prevented this turn. Stomp deals 2 damage to any target.")
  rendered as "choose any target. ... deals 2 damage to it" and the `card-text`
  check failed. Only a later fight says "that creature", so the lead-in now
  fires only for a fight. Prevention: the `card-text` check compares every
  card's rendered text with its Oracle text, and covers Stomp, Kraul Harpooner
  and Subtlety.

- **A scenario's setup never owed echo.** A scenario that began with Karmic
  Guide on the battlefield played on without asking for its echo cost at its
  controller's first upkeep, while XMage and Forge asked, so the generated
  scenarios of every echo card failed in both oracles. The setup in
  `vellum_scenario/src/setup.rs` put each permanent onto the battlefield without
  the `ObjectMarks::ECHO_DUE` mark that entering gives it (`keywords/echo.rs`).
  `place_permanent` now calls `echo::came_under_control` in a game with
  `Capability::Echo`. Prevention: the generated "play a land on the battlefield"
  scenario of Karmic Guide, which both oracles play, and the scenario "Karmic
  Guide stays when echo is paid, and asks only once".

- **A creature with exploit that left the battlefield some other way still
  triggered "when it exploits a creature".** With Sidisi, Undead Vizier's
  exploit ability on the stack, returning Sidisi to its owner's hand and then
  sacrificing another creature as exploit resolved still let Sidisi's player
  search their library. `exploited` in
  `vellum_rules/src/stack/trigger/exploits.rs` read the abilities of any exploit
  source that was no longer on the battlefield as the last-known abilities of a
  creature that sacrificed itself, which is right only for that one case (the
  ruling that Sidisi sacrificing itself still searches). It now does so only
  when the source is the creature sacrificed. Prevention: the scenario "Sidisi
  bounced in response to exploit does not tutor", which Vellum, XMage and Forge
  all play.

- **A six-seat Commander game stalled on a large but ordinary turn.** In
  `multiplayer::a_six_seat_game_ends` (seed 1), turn 107 had a Time Spiral with
  three Hullbreachers turning the draws into 35 Treasures, and three Kappa
  Cannoneers triggering on each: 105 triggers on the stack. Each resolving
  trigger costs every seated player one priority decision, and the limit of 500
  decisions per turn (`Limits::decisions_per_turn`) was written for two seats,
  so the game ended `Stalled(DecisionsPerTurn)` instead of continuing. The four
  places that check the limit now ask `State::decisions_spent`, which scales the
  limit by the seats dealt in (`Limits::decisions_for`); a game of two keeps
  500\. Prevention: the same six-seat test, which plays that game to its end.

- **A sacrificed double-faced permanent with its back face up counted as mana
  value 0 for "the sacrificed permanent's mana value".** With Broadside
  Bombardiers' boast ability, sacrificing a transformed Outland Liberator
  ({1}{G} front face) dealt 2 damage instead of 4. `known_mana_value` in
  `vellum_rules/src/interpret/scene/amounts.rs` read the mana cost of the face
  that was up, and a back face has none. The live-object path
  (`State::mana_value`) already used the front face (CR 712.6d); the last-known
  path now does too, through `Copiable::front_face`. Prevention: the scenario
  "Broadside Bombardiers counts the front face's mana value of a transformed
  permanent". No type or lint can tell the two paths apart, so the scenario is
  the guard.

- **A soulbond pair survived when both creatures changed control together.**
  After an effect such as "gain control of all creatures target player
  controls", both creatures of a pair stayed paired and the shared static
  ability (Wolfir Silverheart's +4/+4) kept applying for the new controller,
  although CR 702.95e says the pair ends when another player gains control of
  either creature. `State::paired_in` only checked that both creatures had the
  same controller as each other, and `Memo::PairedWith` stored no controller.
  Pairing now also records `Memo::PairedUnder` with the player who controlled
  both, and the pair holds only while that player still does. Prevention: the
  scenario `both_creatures_changing_control_together_unpair_them_for_good` in
  `vellum_rules_tests/tests/all/soulbond.rs`, which also checks the pair does
  not re-form when control returns.

- **A creature was exiled when its departed default controller left, though
  another player controlled it.** In a game of four, P1 controlled a creature of
  P3's that had entered under P1's control (as Bribery puts one onto the
  battlefield), and P2 had taken it with an Act of Treason effect. When P1
  conceded, the creature was exiled at once. `leave` in
  `vellum_rules/src/game/leave.rs` exiled every permanent whose default
  controller was the leaving player, whatever its controller after the layers.
  CR 800.4a exiles only the objects still controlled by that player. It now
  reads the controller after the layers, and `game::leave::exile_orphans`
  implements CR 800.4c: when the effect ends at cleanup or as a turn begins, a
  permanent whose controller would be a player who has left is exiled.
  Prevention: the test
  `a_creature_another_player_took_stays_until_the_control_change_ends` in
  `vellum_rules_tests/tests/all/multiplayer/leave.rs`. No type can tell a
  default controller from a controller after the layers, so the test is the
  guard.

- **A token created attacking one opponent was offered another opponent's
  planeswalker.** In a four-player game, Adeline, Resplendent Cathar's attack
  trigger made a token for each opponent "attacking that player or a
  planeswalker they control", but the token for one opponent was also offered a
  planeswalker that a different opponent controlled. `create_attacking` in
  `vellum_rules/src/zones/tokens.rs` removed the other players from the options
  but kept every planeswalker of every defending player. It now keeps only the
  planeswalkers that one of the named players controls. Prevention: the scenario
  `a_token_created_attacking_one_opponent_is_not_offered_another_opponents_planeswalker`
  in `vellum_rules_tests/tests/all/multiplayer/combat.rs`. No lint or type can
  tell which players an option belongs to, so the scenario is the guard.

- **Bonecrusher Giant's trigger rendered "it deals 2 damage".** The render rule
  that makes a "becomes the target" trigger call its object "it"
  (`render/abilities.rs`, added for "put a +1/+1 counter on it") also applied to
  a body that deals damage, so the card-text check saw "it deals" where Oracle
  text repeats the card's name. That rule now skips a body that is `DealDamage`.
  Prevention: the `card-text` check for Bonecrusher Giant compares the rendered
  text with Oracle text, and the one for Venerated Rotpriest covers the counter
  case.

- **A new build was marked bad when the player quit soon after it swapped in.**
  On the owner's Mac, two published builds swapped in on the start screen and
  drew, the player pressed Cmd+Q 5 and 10 seconds later, and on the next launch
  the launch guard marked each build bad, so the updater refused it and the app
  stayed on the old version. A swap writes the new build as `pending` in
  `update/current.json` and clears it only after ten seconds of drawing, and the
  guard (`vellum_desktop/src/guard.rs`) marks a version still `pending` at
  launch bad, as if it had crashed. The clean exit was recorded in `main` after
  the event loop returned, but on macOS Cmd+Q ends the process from
  `applicationWillTerminate:` without returning there, so the launch also stayed
  `ran: false` in `update/launches.json`. The window's `exiting` handler, which
  Cmd+Q does run, now calls `guard::clean_exit`, which clears `pending` for the
  version on trial and marks the launch as run, so the next launch tries the
  build on trial again. Prevention: the tests
  `a_clean_quit_under_ten_seconds_after_a_swap_does_not_mark_it_bad_next_launch`
  in `vellum_desktop/src/swap_tests.rs` and
  `a_clean_quit_during_a_swap_trial_does_not_mark_the_version_bad` in
  `guard_tests.rs`, with crash tests beside them, and case 1a of the
  `native-swap` check (`tools/src/vellum_tools/client/swap_trial.py`), in which
  a real host swaps, exits cleanly 5 seconds into the trial and is relaunched.
  Offscreen runs record their clean exit through the same `guard::clean_exit`.
  No test can run AppKit's terminate path headless, so the comment on `exiting`
  says why the record lives there. An install held back this way now sends an
  `update_refused` telemetry event on each run, where before only its local log
  said so.

- **An Aura spell with an as-enters choice never paused to ask its controller.**
  Casting Convincing Mirage and letting it resolve skipped the basic land type
  choice and silently picked the first candidate (Plains). In
  `vellum_rules/src/replacement/mod.rs`, `resolution_may_ask` checked
  `ability.is_none() && enters_choosing(s, t, entry)` for
  `Capability::ChoosesAsSpellResolves`, assuming every permanent spell has no
  spell ability. An Aura spell has `Ability::spell().target(...)`, so `ability`
  is `Some`, `resolution_may_ask` returned `false`, and `stack::resolve` ran
  outside `resolve_on_copy` with `open: false`, causing `replacement::answer` to
  take option 0 instead of pausing. `resolution_may_ask` now checks
  `(ability.is_none() || entry.spell().is_some()) && enters_choosing(...)`.
  Prevention: Convincing Mirage's hand-written and rules-library scenarios
  (`engine/cards/cards_2009/m10/convincing_mirage.rs`,
  `engine/crates/vellum_cards/src/library/chosen.rs`) explicitly script the
  `BasicLandType` choice after `Resolve` and are checked against Vellum, XMage
  and Forge.

- **The check for an object in the stack zone with no stack entry failed in a
  game that had just ended.** Listing the oracle checks panicked with "an object
  is in the stack zone without a stack entry" while generating scenarios for
  Jace, Wielder of Mysteries, so every `oracle` check, among them
  `Generated/Generated+69/xmage`, was reported as failing. In the generated
  game, a Thirst for Discovery resolving under Jace made its controller draw
  from an empty library, Jace's replacement won them the game in the middle of
  the resolution, and the spell stayed in the stack zone because the game ended
  before anything moved it. The check, added in `State::check_invariants` with
  the kernel edit primitives, did not skip a game with an outcome, as the
  neighbouring check for a player who has lost already does. It now skips a
  finished game (CR 104.1). Prevention: the generated scenarios of Jace run in
  every dump, and the dump fails if one of them breaks an invariant.

- **`Filter::Targets` still matched a targeted player who had left the game, and
  `check` allowed combining `Filter::Targets` with another X-using filter.** In
  `vellum_kernel/src/filter/combined.rs`, `targeted_is` ignored object targets
  that had changed zones (`s.is_current(object)`), but did not check
  `s.players().contains(player)` for player targets, violating CR 115.9b. In
  `vellum_card/src/check/targets_filter.rs`, `Scope::spell_filter` and
  `trigger_subject` did not check `filter.chosen_values() > 0`, and `what_read`
  did not refuse `filter.reads_chosen()`, allowing `Filter::Targets` and
  `Filter::Chosen` in the same filter where only one X is passed. Fixed both and
  added tests in `engine/crates/vellum_rules_tests/tests/all/targets_filter.rs`.

- **`Filter::Whose(&Players::Chosen)` / `Filter::Owned(&Players::Chosen)` and
  target specs with `Filter::Chosen` did not read the chosen value.**
  `vellum_kernel/src/filter.rs` rejected `Players::Chosen` in `reads_players_of`
  and panicked in `is_for`, `Players::Chosen::needs_a_resolution()` returned
  `true` (causing `CardDef::check()` to reject `Players::Chosen` in static
  abilities like Nyxathid), `layers/apply/filtering.rs` and `interpret/named.rs`
  did not evaluate `Players::Chosen` against the chosen player, and
  `casting/targets.rs` (`compared_with`) passed `x = 0` instead of
  `State::chosen_x` for target specs whose filter `reads_chosen()`. Wired
  `Players::Chosen` through `needs_a_resolution() -> false`, `is_for_x`,
  `reads_players_of`, layer filtering and resolution filtering, and passed
  `State::chosen_x` in `compared_with` behind `Capability::ReadsChosen`.
  Prevention: `chosen_player_filter_and_chosen_type_target_spec` in
  `engine/crates/vellum_rules_tests/tests/all/chosen_filters.rs`.
  `engine/crates/vellum_rules/tests/all/chosen_filters.rs`.

- **`tallies_read` marked rule-change static abilities as reading tallies in
  layers, and `note_left_battlefield` read derived controllers mid-batch.**
  `vellum_kernel/src/table/capability/facts.rs` checked
  `ability.kind() == AbilityKind::Static` instead of
  `ability.layer().is_some()`, so a rule-change static ability reading a tally
  (such as Damping Sphere's spell-count tax) turned on `Tallies::in_layers` and
  caused every tally write to mark `derived_dirty`. When multiple permanents
  left the battlefield in one batch,
  `vellum_rules/src/replacement/event/left.rs` (`note_left_battlefield`) called
  `s.flag_turn` after reading the first permanent's controller and panicked with
  `derived read while dirty` when reading the second permanent's controller.
  Fixed `tallies_read` to check `ability.layer().is_some()` and whether any
  tally was visited in the ability, and changed `note_left_battlefield` to
  collect controllers into a `PlayerSet` before flagging turns. Prevention:
  `vellum_kernel`'s `derived read while dirty` debug assertion catches any
  derived read after a tally write in the Lucca corpus and rules tests.

- **The payability prefilter and rich mana scan ignored non-`{T}`
  counter-removing mana abilities on tapped permanents.** In fuzz games where a
  player controlled Pentad Prism and Urza, Lord High Artificer, the payability
  prefilter and rich solver reported `{W/U}{W/U}` as unpayable even though Urza
  could tap Pentad Prism for `{U}` and Pentad Prism could still remove a charge
  counter for `{W}` or `{U}`. Two checks caused this: `Search::rest_pays` in
  `engine/crates/vellum_rules/src/mana/rich/outlets.rs` passed `gone | tapped`
  as `exclude` to `Sources::of`, hiding every permanent tapped by an outlet even
  if it had a `repeats` counter-removing extra without `{T}`, and
  `collect_extra` (`engine/crates/vellum_rules/src/mana/rich/terms.rs`) and
  `out_of_reach` (`engine/crates/vellum_rules/src/mana/rich/reach.rs`) skipped
  already-tapped permanents unless `Capability::SacrificeAlternative` was set
  rather than also allowing `Capability::PricedMana`. `rest_pays` now re-adds
  `repeats` extras for permanents that are tapped but not gone, `dfs` applies
  them before an outlet sacrifices the permanent, and `collect_extra` and
  `out_of_reach` allow `Capability::PricedMana` on tapped permanents.
  Prevention: `tap_artifact_outlet_keeps_counter_mana_of_tapped_artifact` in
  `engine/crates/vellum_rules/tests/all/outlet_payment.rs` and `check_outlets`
  in `engine/crates/vellum_rules/src/reference.rs`.

- **The outlet payability prefilter ignored live mana-changing effects on `{T}`
  outlets.** In fuzz games where a player controlled Springleaf Drum, an
  untapped creature, Mana Reflection and lands producing no white, the
  payability prefilter reported `{1}{W}{W}` as unpayable even though Mana
  Reflection doubled Springleaf Drum's mana to `{W}{W}`. In
  `engine/crates/vellum_rules/src/mana/rich/outlets.rs`, both `Search::most` and
  `Search::outlet_mana` read `o.printed.produces()` directly without consulting
  `changes::matching` when `o.taps_self` and `Capability::ManaChanges` were
  active. `pays_through_outlets` now computes each `{T}` outlet's mana-changed
  replacement outcomes and triggered additions once and uses them in both the
  upper bound (`Search::most`) and the search (`Search::dfs`). Prevention:
  `tap_outlet_applies_mana_changes` in
  `engine/crates/vellum_rules/tests/all/outlet_payment.rs` and `check_outlets`
  in `engine/crates/vellum_rules/src/reference.rs`.

- **`note_put_into_graveyards` and `event.rs` read derived types and controllers
  after tally writes marked `derived_dirty`, and `game::life::gain` converted
  life gain to `L::Count` even without a `LifeGained` tally place.** When
  `Tallies::in_layers` was true, `note_left_battlefield` marked `derived_dirty`
  before `note_put_into_graveyards` and `putters` read derived types and
  controllers, and `note_put_into_graveyards` itself called `s.count` mid-loop
  before reading the next permanent's types and controller, panicking with
  `derived read while dirty` on a multi-creature wipe. Separately,
  `game::life::gain_events` converted `amount` with `L::Count::try_from_i64`
  unconditionally, returning `Full` in `Small` for life gains over 255 even when
  no card counted `LifeGained`. Fixed `event.rs` to move revolt/graveyard notes
  after `putters` and read `left_battlefield` before writing tallies, changed
  `note_put_into_graveyards` to accumulate per-player counts before calling
  `s.count_by`, and gated the `LifeGained` conversion in `game/life.rs` behind
  `tally_place(Count::LifeGained, Span::ThisTurn).is_some()`. Prevention:
  `multi_creature_wipe_with_layer_tally_and_revolt_counts_every_death` and
  `large_life_gain_with_flag_only_does_not_overflow_small_count` in
  `engine/crates/vellum_rules_tests/tests/all/tallies.rs`.

- **Controlling more than 16 distinct extra mana sources stalled `Large` games
  with `Stalled(Capacity)`.** In
  `a_table_past_255_cards_is_refused_by_small_and_plays_in_large`, cloning every
  card copy under its own `CardDef` key prevented different copies of a mana
  permanent from merging in `Sources::extras`. Once a player controlled 17
  distinct non-basic or mana-changed permanents, `terms.rs` and `outlets.rs`
  returned `Full` at `CLASSES` (`16`) even in `Large`, while `rich::pays`
  assumed `Sources::of` only failed in `Small` and returned `true`, causing the
  payment to stall. `Sources::extras` now grows up to `L::Slot::COUNT` in
  `Large` (while staying bounded by `CLASSES` in `Small`), `Step::extra` and
  `Free::members` use `u16` indices, `rich::carry` sizes its extra counters by
  `sources.extras.len()`, and `rich` and `lookahead` store `extra_used` in
  `Taps<L>` instead of `[u8; CLASSES]`. Prevention:
  `twenty_distinct_extra_sources_pay_x_of_twenty_in_large` in
  `engine/crates/vellum_rules_tests/tests/all/mana_stacks.rs`.

- **A Brainstorm put-back prompt reopened after its first pick showed an empty
  hand and could not be answered.** In
  `client-autoplay:2/legacy-jeskai-control/1`, the first of the two cards put
  back had been picked, and the engine asked for the second. The session
  reopened the prompt and listed the hand with `take_while`, which stops at the
  first card the engine does not offer. The card already picked is still in the
  hand and comes first, so the list was empty, the first pile took exactly 0
  cards, and Done and every card press did nothing. `Split::open` in
  `engine/crates/vellum_view/src/prompt/split.rs` now lists every offered card
  of a hand with `filter`. The session test
  `a_put_back_goes_on_after_one_pick_was_made_for_the_player` makes the first
  pick outside the prompt, as "Choose for me" does, and checks that the reopened
  prompt lists the cards still offered and can be finished. The autoplay checks
  `client-autoplay:2/legacy-jeskai-control/1` and
  `client-autoplay:101/forgetful-fish/1` also reach this state.

- **Show and Tell crashed a debug build when an Aura that chose a color as it
  entered had nothing to enchant.** In `exhaust:pool/3183008246924032+256`, Show
  and Tell put Utopia Sprawl onto the battlefield while its controller had no
  Forest. The Aura stayed in hand, as the rules say, but the color it chose as
  it would have entered stayed in the batch's list of chosen values, and the
  batch then tried to remember that choice on a card that never left the hand,
  which fails the assertion `memo.held_in(self.object(slot).zone)` in
  `State::remember`. `prepare_move` in
  `engine/crates/vellum_rules/src/replacement/event/prepare.rs` now drops the
  chosen value of an Aura that cannot enter, as `declined` already did for an
  unpaid cost to enter. The scenario "Show and Tell: an Aura with no Forest to
  enchant stays in hand" in `engine/cards/cards_1998/usg/show_and_tell.rs`
  guards it, and the debug assertion in `remember` stays as the guard for the
  class.

- **Ninjutsu crashed a debug build when the creature it returns was the only
  source of a color it needed.** In `exhaust:pool/3183008246947328+256`, a
  player with four lands and an attacking Pili-Pala (whose mana ability makes
  one mana of any color) activated Kaito, Bane of Nightmares' ninjutsu,
  `{1}{U}{B}`. The ability was offered, because the payability check counted
  Pili-Pala as the source of black. The activation then returned Pili-Pala to
  hand before it paid mana, so no plan for the mana was left and the assertion
  `a spell offered is payable` in
  `engine/crates/vellum_rules/src/casting/steps.rs` failed. A chosen return to
  hand (`Cost::chosen_return`) now takes the path a chosen sacrifice takes: the
  mana is paid first (`parts::mana_before_parts`), and the payability check
  keeps the returned creature available as a source (`ChosenRemoval::Return` in
  `engine/crates/vellum_rules/src/casting/activation_payment.rs`). The scenario
  "ninjutsu is paid with the mana of the attacker it returns" in
  `engine/cards/cards_2024_h2/dsk/kaito_bane_of_nightmares.rs` guards it, and
  the assertion stays as the guard for the class. A permanent spell cast for its
  sneak cost also returns a creature as a cost, and no card with it was in the
  pool, so it is not covered.

- **Show and Tell asked for a color for an Aura that could not enter.** When
  Show and Tell put Utopia Sprawl onto the battlefield while its controller had
  no Forest, Vellum still asked "choose a color" for it before finding it had
  nothing to enchant and leaving it in hand. XMage and Forge ask nothing,
  because an Aura that stays where it is (CR 303.4g) never enters, so none of
  the choices made as it enters happen. The scenario "Show and Tell: an Aura
  with no Forest to enchant stays in hand" had been written with the extra color
  answer, and both oracle checks of it failed on release train 6. `prepare_move`
  in `engine/crates/vellum_rules/src/replacement/event/prepare.rs` now asks
  `has_nothing_to_enchant` before `replacement::moving` makes any choice as the
  permanent enters, and the scenario no longer answers a color. The oracle
  checks of that scenario are the guard: any further choice Vellum asks of an
  Aura that stays is an answer the oracles do not expect.

- **A put-back's second pick opened with empty piles and nothing to press.** In
  `client-autoplay-explore` seeds on `legacy-omni-aluren` and
  `legacy-jeskai-control`, Brainstorm's put-back asks for two cards as two
  picks, and the first was made outside the split prompt (the random policy's
  click on a candidate). The card taken stays in the hand until every pick is
  made, and `Split::open` collected the hand's cards with `take_while` over the
  offered cards, so it stopped at that card and the prompt showed `exactly 0`
  with an empty hand pile: no card could be moved and Done did not end the
  decision, a soft lock. A hand has no top to end the cards at, so `Split::open`
  now keeps every offered card of a hand. Prevention:
  `cards_are_put_back_after_one_pick_was_made_for_the_player` in
  `engine/crates/vellum_session_tests/tests/splits.rs`, which makes one pick
  outside the prompt and checks the second prompt, as the Arrange test beside it
  does for an order.

- **A convoke payment could be left with no enabled button.** Casting Venerated
  Loxodon, `{4}{W}`, with Grizzly Bears, Watchwolf, Ornithopter and two Plains,
  the "Pay" prompt (Tap creatures to Convoke) started with Auto Pay disabled.
  Tapping all three creatures left `{1}{W}` to pay and still no enabled button,
  so a player could not finish the cast without taking a pick back. The
  completion check `client-completion:completion/pay/convoke/0/3` found it as a
  soft lock. `outlook` in `engine/crates/vellum_view/src/prompt/pay/taps.rs`
  gave up when tapping more permanents could not cover the generic mana. It now
  plays the line with the picks made and lets the engine's mana plan pay the
  rest, as the engine does. The completion check of every card's first decision
  is the guard for the class: it fails when any prompt leaves nothing to press.

- **The AI's rollout panicked on a planeswalker with a very large loyalty.** In
  the four-seat Commander game of the `multiplayer` client tests, a search
  seat's `Policy::value` multiplied `PolicyWeights::loyalty` by the loyalty
  counters (clamped to `i32::MAX` when they did not fit) and overflowed, which
  panics in a debug build. The power term had the same form. Both products and
  their sums now saturate. Prevention: the test
  `memory_commander_with_two_agents` in
  `client/crates/vellum_client/tests/all/multiplayer.rs` plays that game. For
  the class, the AI's scores read every game quantity through `vellum_search`'s
  `bounded::quantity`, which clamps it to 2^20, and `Policy::value` keeps an
  object's worth within `bounded::WORTH` (2^23), so the plain sums and products
  built on them fit in an `i32`. Saturating at `i32::MAX`, as before, still let
  `1 + value` overflow. The `huge_numbers` tests in
  `engine/crates/vellum_search/tests/all/huge_numbers.rs` play games whose
  creatures and planeswalkers start with 2^40 counters; before the bound they
  panicked adding 1 to a value in `Policy::attack_score` and in the rollout's
  score for a lethal share of divided combat damage. Those tests reach only the
  scores a game happens to compute, and about 100 other reads in `vellum_search`
  still took the full value (`to_i64`, `to_i32_saturating`, `to_u64`) into `i64`
  sums and products, such as the dungeon policy's `4 * life lost`. Every read
  now goes through `bounded::Quantity`, and the `bounded-quantity` source check
  refuses a raw conversion anywhere in the crate outside `bounded.rs` and its
  tests.

- **A Commander game panicked when a zone set asked about the command zone.** In
  the Commander game of the `multiplayer` client tests, the engine's thread died
  with "attempt to shift left with overflow" in `ZoneSet::contains`. `ZoneSet`
  was a `u8` bitmask with one bit per zone, and the command zone is the ninth
  zone (index 8), so `1 << 8` overflowed. `ZoneSet` stays a byte (`Ability` is
  sized around it), and the command zone now takes the bit of `Merged`, which
  has none. Prevention: each zone's bit is now its position in `ZoneSet::HELD`,
  and a compile-time assertion checks that the list fits the byte.
  `a_set_of_the_command_zone_contains_it_and_no_other_zone` in
  `engine/crates/vellum_card/tests/zone_set.rs` and the Commander multiplayer
  tests also cover it. For the class, the masks that grow as cards are added
  (`EventKind`, `ReplacementKind`, `TurnFlag` and `Act`) are declared with
  `bit_kinds!` (`engine/crates/vellum_card/src/bit_kinds.rs`), which fails to
  compile once a variant's bit is past the end of its mask. `ZoneSet` keeps its
  own bits, because the command zone shares `Merged`'s.

- **After a live update, native crashes went unreported until the next launch.**
  The live swap builds the new library's client while the old one still runs,
  and the new client attached its crash handler as it was built. The crash
  handler is one per process (signal handlers, the Windows exception filter or
  the macOS exception ports), but each library links its own copy of the
  `crash-handler` crate, so both attached. When the old library retired, its
  handler put back the handlers it had found, which removed the new one's. The
  new client's uploader also ran over the same telemetry spool as the old one's
  until the old one retired, so an item waiting at that moment, such as a bug
  report, could be sent twice. A prepared library now starts its uploader held
  (`vellum_telemetry::Options::held`) and attaches its crash handler in
  `Hooks::retired`, which runs once the host has closed the old library, as the
  console endpoint already did. A comment in `surface_live_feed`
  (`client/crates/vellum_client/src/app/feeds.rs`) lists every resource that
  function opens and says why each one is either deferred or safe to share.
  Prevention: each function that opens something one process can hold only once
  (the crash monitor, the console endpoint, sending from the spool) takes a
  `ProcessClaim` (`client/crates/vellum_client/src/app/process.rs`). A staged
  library gets one only from the host's report that the old library retired, so
  opening such a resource early no longer compiles. Guards:
  `after_a_live_swap_the_new_client_saves_settings_and_answers_the_console` in
  `client/crates/vellum_client/tests/all/live_swap.rs` performs the swap in one
  process. `a_held_uploader_spools_but_sends_only_once_released` in
  `vellum_telemetry`'s `retry.rs` checks the held uploader. No test sees the
  crash handler, because both clients in one process share the crate's statics,
  which two loaded libraries do not.

- **After a live update every settings change showed "Could not save. Check disk
  space."** The journal said
  `settings.json.lock: another client has the settings open`. The live swap
  starts the new client while the old one still runs, so the new `Saver::open`
  could not take the lock and stored that error, and its writer thread reported
  it on every save, even after the old client retired and released the lock. The
  writer now tries to take the lock again at each save while it has none, runs
  the recovery that `load_in` does under the lock at that point, and reports a
  failure only if the lock is still held by another client. Guard:
  `a_saver_that_started_while_another_held_the_lock_saves_after_it_closes` in
  `client/crates/vellum_client/tests/all/write_failures.rs`. No lint can find a
  stored error that outlives its cause, so the test is the guard.

- A fuzz game with restricted mana (mana that can pay only part of a cost, such
  as remembered mana) panicked with
  `assertion failed: !remaining.generic.is_zero()` in `pay_unit`.
  `after_restricted` in `engine/crates/vellum_rules/src/mana/rich/walk.rs` paid
  every unit of remembered and restricted-class mana against the cost without
  asking whether the unit still paid anything, so a plan with more restricted
  mana than the cost left took generic mana from zero. The fix in `5ed0193dde`
  skipped surplus units. In `f520cfe011`, `pay_unit` gained `#[must_use]` and
  began returning false without changing the cost for surplus units. The guard
  in `mana::rich::walk` now uses `each_restricted` to count and spend the same
  sources in the same order. One loop applies `pay_unit` to every source and
  stops when the next unit of that kind pays nothing. The regression test
  `the_game_that_overpaid_a_cost_replays` in
  `engine/crates/vellum_session_tests/tests/fuzz.rs` replays the game.

- **A second opponent lost their sacrifice choice to Acererak the Archlich when
  two opponents each controlled Opalescence.** Each Opalescence animated the
  other into a creature, so both opponents should have been able to sacrifice
  theirs to prevent the attacking player from creating a Zombie token. Instead,
  `for_each_player` in `engine/crates/vellum_rules/src/interpret/run.rs`
  executed each player's `Effect::Unless` in turn, and `unless_sacrifices` in
  `engine/crates/vellum_rules/src/casting/payment/mod.rs` sacrificed the first
  opponent's permanent immediately. Removing the first Opalescence stopped the
  second from being a creature before the second opponent was prompted, so
  Vellum skipped the second choice and created a Zombie token. Under CR 101.4,
  all players must make their choices in turn order against the same battlefield
  before any sacrifice or consequence occurs. `for_each_player` now collects
  every player's sacrifice choice through `choose_unless_sacrifices` first, then
  sacrifices all chosen permanents together with `sacrifice::sacrifice_all` and
  runs the consequence for each player who did not pay. Guard:
  `"Both opponents can sacrifice Opalescence to Acererak"` in `OPPONENT_CHOICES`
  (`engine/crates/vellum_cards/src/library/multiplayer.rs`). No static lint can
  detect an effect interpreter mutating the battlefield between players' choices
  in a loop, so the scenario is the guard.

- **Attaching an Aura or Curse to seat 3 in four-player Commander panicked in
  `ObjectFlags::set_attached_player`.** `ObjectFlags` was a `u8` with two bits
  reserved for `attached_player` (storing `seat + 1`, with zero meaning none),
  which only held `Seat::P0` through `Seat::P2`. When a permanent attached to
  `Seat::P3`, `seat + 1 == 4` overflowed `0b11`. `ObjectFlags` is now a `u16`
  with three bits (`bits 8..=10`) for `attached_player`, and
  `MarkedDamage::deathtouch` moved into bit 12 (`ObjectFlags::DEATHTOUCH`) so
  `Object<Small>` stays 22 bytes. `Object::hash` keeps seats `P0..=P2` in bits
  5..=6 for unchanged hashes and puts `P3..=P5` in unused bits 14..=16. Guards:
  a compile-time assertion `Seat::MAX <= (PLAYER_MASK >> PLAYER_SHIFT)` in
  `engine/crates/vellum_kernel/src/object.rs` and
  `attached_player_round_trips_every_seat_without_clobbering_other_flags` in
  `engine/crates/vellum_kernel/src/object/tests.rs`.

- **Redeterminizing a game paused during a modal hidden pick panicked in
  `Observation::unseen_hidden_picks`.** For a modal spell such as Tooth and
  Nail, `Ability::body()` returns `Effect::Sequence(&[])` because its effects
  live in `Ability::modes()`, so `effect.hidden_pick()` returned `None` and
  tripped the debug assertion
  `"a hidden pick recorded by an ability that has none"`.
  `Observation::unseen_hidden_picks` now searches `ability.modes()` when
  `effect.hidden_pick()` is `None`. Guard: `modal_hidden_pick_finds_mode_filter`
  in `engine/crates/vellum_kernel/src/observation/tests.rs`.

- **Multi-target spells with target-based cost taxes panicked with an empty
  `Target` decision.** In
  `engine/crates/vellum_rules/src/casting/targets/costs.rs`,
  `costs::some_payable` checked only the first required target spec, and
  `costs::affordable` checked only the cost raise of the current single pick.
  When a spell such as Consume Strength required two distinct creatures and only
  one creature was free while the other was taxed beyond the caster's mana (for
  example by Icefall Regent), the spell was offered, the free creature was
  chosen for the first spec, and `costs::affordable` then removed the only
  remaining creature for the second spec, leaving an empty `Target` decision at
  `engine/crates/vellum_rules/src/engine.rs:275`. Both `some_payable` and
  `affordable` now check that a legal distinct assignment exists across all
  remaining required target picks whose cost satisfies the caster's mana
  (pruning early via `continuous::spell_cost::targets_only_raise` when no
  target-based rule lowers spell costs). Guards:
  `"Consume Strength cannot be cast when the only second creature is taxed past available mana"`
  and
  `"Consume Strength skips taxed creature when only two free creatures are affordable"`
  in `engine/cards/cards_2001/apc/consume_strength.rs`.

- **Layer 4 dependency ordering split a single static ability's modifications
  around a dependent effect.** When Blood Moon entered the battlefield before
  Life and Limb while a player controlled a Saproling token, the token kept
  subtype Forest alongside Mountain instead of losing Forest (CR 613.8a, CR
  613.8b, CR 305.7). In
  `engine/crates/vellum_rules/src/continuous/layers/dependency.rs`,
  `apply_ordered` and `depends` tracked each `Apply` entry individually rather
  than grouping all parts of one static ability in a layer, so Blood Moon waited
  for Life and Limb's `AddTypes(CREATURE | LAND)` part and then applied at its
  earlier timestamp before Life and Limb's `AddSubtype(Forest)` part.
  `apply_ordered`, `depends`, and `what_it_does` now group all parts of a static
  ability in a layer under one representative, trial all parts of an effect
  together, and apply all parts of a chosen effect together before reevaluating
  remaining dependencies. Guard:
  `blood_moon_before_life_and_limb_turns_saproling_into_mountain` in
  `engine/crates/vellum_cards/tests/land_types.rs`.

- **A two-player Shahrazad subgame or Karn Liberated restart from a three-player
  game did not skip the starting player's first draw step.** In
  `engine/crates/vellum_rules/src/turn/mod.rs`, `TurnStep::Draw` consulted
  `t.format().first_draw(t.seats())`, which uses the `GameTable`'s original seat
  count rather than the number of players who began the current subgame or
  restarted game (CR 100.1a, CR 103.8a, CR 728.1, CR 730.2);
  `begin_planned_turn` also removed `TurnStep::Draw` unconditionally without
  consulting `first_draw`, and `State::deal_subgame` did not copy seating for
  the remaining players. `LargeSeating` now records `began_with` (updated by
  `for_new_game` on `State::restart` and `State::deal_subgame` and exposed as
  `State::starting_player_count`), `State::counted_mulligans` uses it, and both
  `step_actions` and `begin_planned_turn` consult `first_draw` with it. Guards:
  `SHAHRAZAD_TWO_LEFT_SKIP_DRAW` and `KARN_TWO_LEFT` in
  `engine/crates/vellum_cards/src/library/multiplayer.rs`.

- **Cards moving face up from a hidden zone to the battlefield were not shown to
  all players before entry replacement effects ran.** When Show and Tell put
  Griselbrand and Pithing Needle onto the battlefield together from their
  owners' hands, Pithing Needle's controller had to name a card before seeing
  the opponent's Griselbrand (CR 400.6). In
  `engine/crates/vellum_rules/src/replacement/event.rs`, `move_ordered` ran
  `prepare_entries` and `prepare_move` before `State::move_object` updated
  player knowledge for the battlefield. `State::show_to_all` in
  `engine/crates/vellum_kernel/src/knowledge.rs` and `prepare::reveal_entering`
  in `engine/crates/vellum_rules/src/replacement/event/prepare.rs` now make
  every face-up, non-prohibited entering card from a hidden zone (or face down)
  known to every seated player before entry replacement effects run. Guards:
  `show_and_tell_reveals_griselbrand_before_pithing_needle_names_a_card` and
  `show_and_tell_reveals_nonactive_players_card_before_active_player_names_a_card`
  in `engine/crates/vellum_cards/tests/entering_visibility.rs`, plus
  `"Show and Tell reveals Griselbrand before Pithing Needle names a card"` in
  `engine/cards/cards_1998/usg/show_and_tell.rs`.

- **Mogg Flunkies could block alone beside another player's blocker.** With two
  players attacked, a creature that can't block alone was offered as the second
  defender's only blocker once the first defender had declared one. The blocker
  search counted every blocking creature, but see CR 802.4b: a player's blocks
  are checked without blockers other players control. `best_block` in
  `vellum_rules/src/combat/requirements/blocks/search.rs` now skips them. Guard:
  `"another player's blocker doesn't let Mogg Flunkies block"` in
  `vellum_cards/src/library/multiplayer.rs`; the reference check the Commander
  fuzzer runs found it.

- **Rest in Peace made thousands of Scute Swarm triggers resolve one at a
  time.** In a game with commanders a seeded four-seat fuzz game ended
  `Stalled(DecisionsPerTurn)` on turn 114. `resolve_linear` in
  `vellum_rules/src/stack/batch/mod.rs` gave up batching token creation whenever
  any replacement of a zone change was in force, though one of a graveyard
  replaces no permanent entering. It now asks for `ReplacementKind::Entry`.
  Guard: `a_graveyard_replacement_leaves_scute_swarm_triggers_batched` in
  `vellum_cards/tests/million_tokens.rs`.

- **Command Beacon would have put both of a player's two commanders into their
  hand.** Its ability named every commander its controller owns in the command
  zone, which was one card while a seat had only one commander. "If an effect
  causes you to perform an action on your commander and it could affect both,
  you choose which it refers to at the time the effect is applied" (CR
  702.124e). `PUT_YOUR_COMMANDER_INTO_YOUR_HAND` in
  `engine/crates/vellum_card/src/phrases.rs` now has the player choose one.
  Guard: "the owner of two commanders chooses which one Command Beacon takes" in
  `engine/cards/cards_2015/c15/command_beacon.rs`.

- **Probe cast without kicker still asked for a target player.** Its "If this
  spell was kicked, target player discards two cards" put the target on the
  whole spell and only the discard behind the kicker, because a target could not
  say that it needs a cost to be paid. "The spell's controller chooses those
  targets only if that spell was kicked" (CR 702.33g). `TargetSpec::if_paid` in
  `engine/crates/vellum_card/src/target.rs` now says it, the casting steps skip
  such a target when the cost was not paid, and the Phase draft ingester writes
  it. Guard: `a_target_named_only_if_a_cost_was_paid_is_chosen_only_then` in
  `engine/crates/vellum_cards/tests/paid_targets.rs` checks every card.

- **The game stopped when Phoenix Down was activated with nothing to return or
  exile.** The check of whether an ability can be activated, in
  `vellum_rules/src/casting/legal/activation.rs`, read only the targets an
  ability lists itself, and a modal ability lists them on its modes, so an
  ability whose every mode needs a target was offered with no legal mode and
  then asked for one of none. "If one of the modes would be illegal (due to an
  inability to choose legal targets, for example), that mode can't be chosen"
  (CR 700.2a). `modes_targetable` in `casting/legal/costed.rs` now asks whether
  enough modes are legal. Guard:
  `a_modal_ability_needs_a_mode_with_a_legal_target` in
  `vellum_rules_tests/tests/all/exile_this_costs.rs`.

- A modal spell cast with no mode, which only a budget of pawprints allows (CR
  700.2i), broke the invariant that no memo holds nothing: `choose_modes`
  recorded an empty set of modes for it. It now records none, and
  `a_budget_may_choose_no_mode` in
  `engine/crates/vellum_rules_tests/tests/all/mode_ranges.rs` casts one. The
  invariant check that caught it is the guard for every other memo.

- A "you may exile it" prompt about another player's card said "Exile that card
  from your graveyard?" (seen on `Koh, the Face Stealer`). The `Purpose::Move`
  wording picked its words from the card's zone alone, and its destinations said
  "your hand" or "your library" the same way. `Holes::others` now says when the
  card is another player's, and the words are "its owner's". Guard:
  `a_move_of_another_players_card_never_calls_it_yours` in
  `vellum_view/src/prompt/wording/tests.rs`.

- **Rent Is Due asked to tap "up to one untapped creature" when it wanted two
  creatures and/or Treasures.** The prompt names what may be tapped by looking
  up the cost's filter among the filters of the ability, and `Effect::operands`
  in `engine/crates/vellum_card/src/effect/operands.rs` listed only the player
  of an `Effect::MayPay`, not the filter of its cost. The lookup found nothing,
  so the prompt used the sentence written for harmonize. Guard:
  `Resolution::described_by` in `engine/crates/vellum_rules/src/resolution.rs`
  stops a debug build when a question's filter is not among the ability's
  filters, so any scenario that asks such a question fails.

- An activated ability whose cost a static ability raises, such as one of the
  card named for `Skyseer's Chariot`, was paid for and then did nothing: it
  never went on the stack. `is_standalone_activate` in
  `engine/crates/vellum_rules/src/mana/priority.rs` says which abilities
  priority activates as mana abilities, and it accepted every ability with a
  raised cost. It now asks `is_raised_mana`, which accepts mana abilities alone.
  Guard: `a_raised_cost_is_paid_and_the_ability_resolves` in
  `engine/crates/vellum_rules_tests/tests/all/exhaust_again.rs`, and the
  scenarios of `engine/crates/vellum_cards/src/library/exhaust.rs`.

- In the `Large` layout, a stack of several identical tokens that make activated
  abilities cost less took off the reduction of only one of them.
  `reductions_in_force` in
  `engine/crates/vellum_rules/src/continuous/ability_cost.rs` counted each stack
  as one permanent. It now multiplies by how many tokens the stack holds, less
  one where the stack is also the source and the ability speaks of "other"
  permanents. No check compares the two layouts on such a board, because no
  implemented card copies one of these permanents many times.

- A card in a graveyard that `Festival of Embers` lets its controller cast
  during their turn still showed "{U}{U}, 1 life" in the opponent's turn.
  `Drawing::reads_more_than_itself` in
  `engine/crates/vellum_view/src/protocol/build/drawn.rs` says which objects a
  view draws again although nothing about them changed, and it left out a
  graveyard card whose cost a rule raises. Guard: a debug build compares some
  games' kept views with views drawn in full (`Drawings::view` in
  `engine/crates/vellum_session/src/game/boards.rs`), and the generated moments
  of `Festival of Embers`, the first card with such a rule for a part of the
  turn, are played through it.

- An effect that deals two amounts of damage dealt them one after the other to a
  creature that both parts name, so an ability that triggers on damage triggered
  twice. `instruction` in
  `engine/crates/vellum_rules/src/combat/damage/split.rs` now adds up what each
  recipient is dealt first. Guard: "Wildfire Howl deals 3 damage at once to the
  creature it targets" in
  `engine/crates/vellum_cards/src/library/damage/split.rs`.

- A permanent taken "for as long as this creature remains on the battlefield"
  stayed taken when that creature phased out. The rules end such an effect then
  (CR 702.26f), but `State::phase_out` in
  `engine/crates/vellum_kernel/src/phasing.rs` ended none, because a phased-out
  permanent never leaves the battlefield. It now ends every effect that a
  phasing permanent holds. Guard:
  `an_effect_bound_to_a_permanent_ends_as_that_permanent_phases_out` in
  `engine/crates/vellum_rules_tests/tests/all/phasing.rs`.

- The Phase translator drafted Broodcaller Scourge's "mana value less than or
  equal to that damage" as a limit of the source's mana value, because Phase
  records that damage as the source's mana value. `mana_value_limit` in
  `tools/src/vellum_tools/phase_draft/bridge/b13_refs.py` now takes such a limit
  only when the words say "mana value". Guard:
  `test_an_amount_on_a_target_is_rejected` in
  `tools/tests/test_phase_bridge_b1_stat_filter.py`.

- The Phase translator stopped reading "If this spell was kicked, instead search
  ..." (Primal Growth) as one choice between two searches: the reader of a
  search followed by more instructions took the first search and left the second
  on its own. `search_prefix` in
  `tools/src/vellum_tools/phase_draft/bridge/b13_search.py` now leaves such a
  chain to the reader of kicked alternatives. Guard:
  `test_primal_growth_is_rejected_on_its_search_not_its_kicker` in
  `tools/tests/test_phase_bridge_b1_cost_slots.py`.

- A damage trigger did not fire when the source of the damage had left the
  battlefield: with Niv-Mizzet, Visionary, activating Mogg Fanatic at an
  opponent drew nothing. The trigger's "a source you control" matched only an
  object still where it was, and no last-known information was kept for a source
  with no damage keyword. Departed sources are now matched by what they last
  were. Guard: the rules-library scenario "Niv-Mizzet draws for the damage of a
  Mogg Fanatic sacrificed to deal it".

- A card with no mana cost, such as Ancestral Vision, could be cast for nothing
  from the graveyard once an effect gave it flashback for its mana cost
  (Snapcaster Mage). Such a card has no flashback cost, but the casting options
  read any flashback as an alternative cost that can be paid. `has_cost` in
  `engine/crates/vellum_rules/src/keywords/flashback.rs` now refuses the
  permission for a face with no mana cost. Guard:
  `a_card_with_no_mana_cost_is_cast_for_flashback_zero_only` in
  `engine/crates/vellum_rules_tests/tests/all/no_mana_cost.rs`.

- Many identical "you gain 1 life" triggers that resolved together counted as
  one life gain, so with a thousand Soul Warden triggers an ability that
  triggers whenever you gain life triggered once instead of a thousand times.
  The batch gained its whole total as one event. It now gains it as one event
  for each trigger (`gain_apart` in
  `engine/crates/vellum_rules/src/game/life.rs`). Guard:
  `every_trigger_of_a_batch_is_a_life_gain_event` in
  `engine/crates/vellum_rules_tests/tests/all/batched_triggers/events_apart.rs`.

- An activated ability could cost no mana although the reduction says "This
  effect can't reduce the mana in that cost to less than one mana." (Power
  Artifact, Agatha of the Vile Cauldron). The reduction was fixed as the
  activation started, from the printed cost, so a Phyrexian symbol later paid
  with life, or a power-up ability's lower cost in the turn its creature
  entered, was counted as mana that was left. The reduction is now found from
  the cost as announced so far, again after X and after the Phyrexian choice
  (`lock_reduction` in
  `engine/crates/vellum_rules/src/casting/costs/activations.rs`). Guard:
  `one_mana_is_left_beside_a_phyrexian_symbol_paid_with_life` and
  `one_mana_is_left_of_a_power_up_cost_in_the_turn_its_creature_entered` in
  `engine/crates/vellum_rules_tests/tests/all/reduced_costs.rs`.

- An instant or sorcery card exiled face down could be put onto the battlefield,
  because a face-down card in exile shows no card types to the test that keeps
  such cards out. Only The Creation of Avacyn, written in the same change, can
  meet one. `onto_battlefield` in `engine/crates/vellum_rules/src/zones/mod.rs`
  now asks the card itself (`hides_instant_or_sorcery`). Guard:
  `a_face_down_instant_stays_off_the_battlefield` in
  `engine/crates/vellum_cards/src/tests/face_down.rs`.

- A token that copied a bestowed Aura was an Aura too, though being bestowed is
  no copiable value (CR 702.103b, CR 707.2), so its controller chose a creature
  for it to enchant. The bestowed face is a face of the card's definition, and a
  token copy took whichever face was up. `as_copied` in
  `engine/crates/vellum_rules/src/zones/tokens.rs` now turns it to the creature.
  Guard: `a_copy_of_a_bestowed_aura_is_a_creature_attached_to_nothing` in
  `engine/crates/vellum_rules_tests/tests/all/together.rs`.

- In a game with three or more players, a creature that "can't attack unless
  defending player controls an Island" (Dandân, Sea Monster) could attack any
  opponent as soon as one of them controlled an Island. The restriction only
  asked whether some defending player could be attacked, and the list of targets
  then held all of them. `barred` in
  `engine/crates/vellum_rules/src/combat/attackable.rs` now reads it for each
  defending player, and drops the players without one, their planeswalkers and
  the battles they protect. Guard:
  `a_creature_needing_an_island_is_offered_only_the_players_with_one` and
  `a_creature_needing_an_island_joins_only_a_band_it_could_attack_with` in
  `engine/crates/vellum_rules_tests/tests/all/multiplayer/combat/barred.rs`.

- A game rebuilt from a save put a card that Deep-Cavern Bat had exiled from a
  hand onto the battlefield when the Bat left. The recorded board kept which
  permanent the card was exiled until, but not the mark
  (`ObjectMarks::RETURNS_TO_HAND`) that sends it back to the hand. The save now
  keeps it (`Exiled::to_hand` in `engine/crates/vellum_save/src/checkpoint.rs`).
  Guard:
  `a_card_exiled_from_a_hand_until_a_permanent_leaves_returns_there_after_recovery`
  in `engine/crates/vellum_session_tests/tests/checkpoints.rs`.

- A spell that lowers the cost of the spells its caster casts later in the turn
  took that discount off its own cost too, in a game where some other spell has
  a "This spell costs less to cast" ability. The readers of a spell's own cost
  changes accepted any ability that works on the stack, and the spell ability
  that starts such a rule change as it resolves is one. They now ask
  `Ability::is_static_on_the_stack`. Guard:
  `a_discount_that_a_mode_starts_is_for_later_spells_only` in
  `engine/crates/vellum_rules_tests/tests/all/reduced_costs.rs`.

- When a mode of an activated or triggered ability started two rule changes, the
  game numbered only the first, so the second had no number to be found by.
  `Ability::try_for_each_rule` now visits the instructions of every mode. The
  same test guards it.

- Sumala Sentry's "put a +1/+1 counter on it and a +1/+1 counter on this
  creature" put its two counters on one after the other. An ability that
  triggers when counters are put on "one or more" creatures triggered twice, and
  when Sumala Sentry was itself the permanent turned face up, Hardened Scales
  made its two counters four instead of three. The card was a sequence of two
  instructions, and the vocabulary had no single instruction for two objects.
  `Effect::AddCountersToBoth` now puts both counters on at once, and two on a
  permanent that both objects name. Guard: the scenarios of
  `engine/cards/cards_2024_h1/mkm/sumala_sentry.rs`.

- A spell with convoke or delve could be cast without the color it needs while
  its caster could spend mana of any type on it. With Vizier of the Menagerie,
  five green creatures cast Venerated Loxodon, which costs {4}{W}, and with
  delve an exiled card paid for a colored symbol. The permission is only about
  mana (CR 609.4b), but the engine turned the colored symbols into generic mana
  before the creatures and cards paid. `ForObjects` in
  `engine/crates/vellum_rules/src/casting/for_objects.rs` now keeps the cost's
  own symbols for them, and only mana pays the relaxed cost. Guard:
  `creatures_convoke_only_their_colors_though_any_mana_pays` and the three tests
  after it in `engine/crates/vellum_rules_tests/tests/all/any_type_mana.rs`, and
  a scenario of Venerated Loxodon that Forge plays too.

- A card that flips a coin could carry out both results of one flip: Puppet's
  Verdict, won with no creature of power 2 or less, went on to destroy the
  creatures with power 3 or greater. "If you win the flip" reads the outcome of
  the instruction before it, and Puppet's Verdict, Winter Sky, Frenetic Efreet
  and Viashino Sandswimmer asked "if you lose the flip" after the won result's
  instruction. Each now writes the two results as the two arms of one `if_else`.
  Guard: the definition check refuses a question about a flip after any other
  instruction (`Malformed::StaleFlip` in
  `engine/crates/vellum_card/src/check/coin_flips.rs`).

- The Myriad Pools, Barracks of the Thousand and Tecutlan did not trigger on a
  spell cast with their mana when the mana came from an ability another card
  gave the land, such as Chromatic Lantern's or Urborg, Tomb of Yawgmoth's Swamp
  type. Only the mana ability printed on the card named the trigger, and the
  mana kept the card that made it and not the permanent, so with two of one
  permanent the wrong one could trigger, or both for the mana of one. All mana
  of a permanent with such an ability is now marked with that permanent
  (`ASKED_ABOUT` in `engine/crates/vellum_kernel/src/mana_memory/marks.rs`), and
  spending it has that permanent trigger. Guard:
  `only_the_permanent_that_made_the_mana_triggers` in
  `engine/crates/vellum_rules_tests/tests/all/mana_riders.rs`, and the scenarios
  of Chromatic Lantern and Urborg in
  `engine/crates/vellum_cards/src/library/mana_riders.rs`.

- In a shared-library game, "that player" after "the owner of target creature
  shuffles it into their library" was the caster, because a card in a shared
  library has no owner and the engine then named the player who performs the
  instruction. What an effect remembers of a target it moved now includes the
  owner. The scenario "The owner of a creature shuffled into a shared library
  discovers" guards it.

- "Those" after an instruction that dealt damage named every permanent the
  instruction was aimed at, even one whose damage was all prevented, and never
  one that a replacement effect dealt the damage to instead. "If a permanent
  dealt damage this way would die this turn, exile it instead" would have exiled
  an unharmed creature. For the same reason, damage of several amounts that
  another effect moved from a player to a creature counted as dealt to the
  player. Both now read the recipient that was dealt the damage. Guard: the
  scenarios `EXILED_IF_DAMAGED` in
  `engine/crates/vellum_cards/src/library/damage/taken.rs`.

- With only Vedalken Engineer to tap, a player was offered an artifact spell
  that costs mana of two colors, such as {W}{U}, and could not pay for it. The
  Engineer's "Add two mana of any one color. Spend this mana only to ..." makes
  two mana that share a color, but the cached funds counted restricted mana as
  units with a color each. A random game with Somberwald Sage reported "the
  cached funds disagree with the reference for a spell". A convoke spell was
  also offered for the two mana of an Eldrazi Temple that a Damping Sphere cuts
  to one. The funds now leave both kinds of source out of the units (`usable` in
  `engine/crates/vellum_rules/src/mana/pool/usable.rs`), and the payment's own
  scan answers for them. Guard: `mana_of_one_color_never_pays_for_two_colors`
  and `a_convoke_spell_counts_restricted_mana_as_an_effect_changes_it` in
  `engine/crates/vellum_rules_tests/tests/all/restricted_product.rs`, and the
  reference check that random games run.

- A game stopped answering for minutes when a player with about twenty mana
  floating announced X for Illusionary Mask. The cost then had hundreds of
  payment plans, which differ in the floating mana they spend. To choose the
  plan that Auto Pay takes, and again to show what each plan taps, the session
  paid every plan on a copy of the game, and each of those payments searched for
  all the plans again, twice. `apply_each` in
  `engine/crates/vellum_rules/src/engine/each.rs` now pays all the plans of a
  cast from one search. Comparing the plans within a search is also cheaper
  (`drop_floating_for_nothing` in
  `engine/crates/vellum_rules/src/mana/solver/floating.rs`). Guard:
  `hundreds_of_plans_are_paid_from_one_search` in
  `engine/crates/vellum_session_tests/tests/preview.rs`, which counts the
  searches.

- **A payment could keep colorless mana floating and spend colored mana on the
  generic cost.** With Nephalia Drownyard, The Fair Basilica and Mana Flare,
  paying {2}{W} from two colorless and two white mana left {C}, where {W} could
  have paid for more. The sequencing solver (`mana/rich`), which plans payments
  that the plain classes cannot, took generic mana from the pool in WUBRGC
  order. It now takes colorless first. Guard:
  `colorless_mana_pays_generic_before_spare_colored_mana` in
  `vellum_rules_tests/tests/all/mana_sources.rs`.

- A player with several Pixie Guides who kept rolling again with Delina, Wild
  Mage ended the game after a few rolls. What a paused resolution remembers of
  its random events has 32 entries, and each die of a roll took one, the ignored
  dice included. `chance::roll` in `engine/crates/vellum_kernel/src/chance.rs`
  now records only the result that counts. Guard:
  `a_long_chain_of_rolls_with_advantage_stays_in_play` in
  `engine/crates/vellum_rules_tests/tests/all/dice.rs`.

- Colossal Rattlewurm lacked flash on the battlefield while its controller
  controlled a Desert, because its definition used `Face::flash_if` (casting
  permission only) instead of a static ability granting `Keywords::FLASH`, and
  casting timing (`flash_of_its_own` in
  `engine/crates/vellum_rules/src/casting/timing.rs`) did not check static
  abilities that grant flash to `Objects::This`. `flash_of_its_own` and
  `timing_capabilities` in
  `engine/crates/vellum_kernel/src/table/capability/face.rs` now recognize
  static abilities that grant `Keywords::FLASH` to `Objects::This`, and Colossal
  Rattlewurm uses a conditional static ability. Guard: the battlefield and
  instant-speed casting scenarios in
  `engine/cards/cards_2024_h1/otj/colossal_rattlewurm.rs`, verified against
  XMage and Forge.

- **A copy effect turned a face-down permanent face up without showing it.** A
  fuzz game panicked with "a public card unknown": a player activated Naga
  Fleshcrafter's renew, which makes each other creature they control a copy of
  one, while they controlled a manifested Sigarda's Imprisonment. The card came
  face up on the battlefield and its opponent still did not know it. A copy
  effect put the copied face up whenever it started or ended, but face-down
  status applies after copy effects (CR 613.2b). Fixed: copy effects leave a
  face-down permanent face down, one turned face up later shows the copied face,
  and turning it face up reads the card that represents it for whether it may
  and for its mana cost (`State::represented_def`, CR 701.40b). Regression test
  in `vellum_cards` (`knowledge.rs`). Prevention: a copy effect sets a face only
  through `State::show_copied_face`, and the knowledge invariant holds what it
  lets through. A creature that became a copy of a face-down one also took its
  hidden card, where CR 707.2 copies only the blank values; the copy instruction
  now takes `Copiable::recorded`, as token copies and entering copies do.

- A debug build stopped with "derived read while dirty" when one effect put
  +1/+1 counters on two permanents while a permanent whose static ability reads
  something counted this turn was in the game (Sigardian Paladin beside
  Fairgrounds Trumpeter), or when a creature entered with a counter while
  another ability watched for creatures entering together. Counting something
  that a static ability reads makes the layer results stale, and the code that
  counts counters read the next permanent's controller and card types after its
  first count. `note_put` in
  `engine/crates/vellum_rules/src/zones/counters/noted.rs` now takes every
  placement made at one time and reads them all before it counts any, and
  `replacement/event.rs` refreshes the layer results before it matches what
  entered. Guard: the scenarios in
  `engine/cards/cards_2021_h2/vow/sigardian_paladin.rs`, which the debug
  assertion in `State::derived` stops if either read comes back.

- `layout_contract` failed on staging, because a new turn count had been added
  in the middle of `Count` in
  `engine/crates/vellum_kernel/src/trackers/kinds.rs` and moved the number of
  every count after it. The count is now at the end, where a new one belongs.
  Guard: `layout_contract` in
  `engine/crates/vellum_kernel/src/table/tests/layout_contract.rs`, which now
  lists it.

- After Storyweave ("the next time one or more enchantment creatures you control
  enter this turn, each enters with two additional +1/+1 counters on it"), an
  enchantment creature that devoured another creature as it entered got its
  counters, but so did the next one that turn. The sacrifice is a batch of moves
  of its own, made while the creature's batch is being prepared, and it took the
  note that the effect had been used (`Sink::entered_once`). Paying a cost to
  enter did the same. Both now set that list aside with the others that belong
  to the outer batch. Guard:
  `a_creature_that_devours_as_it_enters_uses_the_effect_up` in
  `engine/crates/vellum_rules_tests/tests/all/next_enter.rs`. No type stops the
  class: a new list in `Sink` for one batch must be set aside in `apart`
  (`replacement/entry_choice.rs`) and `pay` (`replacement/paid_entry.rs`).

- The `card-scenarios` check of Greenhouse // Rickety Gazebo ("Lands you control
  have '{T}: Add one mana of any color.'") never finished, and the 80 cards
  checked beside it got no result either. To decide whether a cost could be
  paid, `search_pays` in `engine/crates/vellum_rules/src/mana/rich/mod.rs` built
  every combination of colors that all the lands together could make, and that
  number multiplied with each land. Commit `9e1eecfd4c` counts one mana of any
  color as one outcome that pays any of its colors, and stops at the first
  combination that pays. Guard: that card's own check, which did not finish in
  40 seconds before the fix and takes 2 seconds after it.

- The Masamune's granted ability ("If a creature dying causes a triggered
  ability of this creature or an emblem you own to trigger, that ability
  triggers an additional time") stopped doubling emblem triggers once emblems
  received command-zone objects (`State::emblem_object`), because
  `said_to_trigger_again` in
  `engine/crates/vellum_rules/src/stack/trigger/times.rs` returned `0` for any
  source in `Zone::Command`. Emblems in `Zone::Command` (`State::is_emblem`) are
  now routed to the emblem branch alongside sourceless abilities. Guard:
  `a creature dying triggers the ability of your emblem twice` in
  `engine/crates/vellum_cards/src/library/again.rs`.

- Evolving Door ("Count the colors of the sacrificed creature, then search your
  library for a creature card that's exactly that many colors plus one") found a
  creature card of one color whatever was sacrificed. `Amount::ColorsOf` of what
  a cost took (`Objects::Paid`) read only an object that was still where it had
  been, so a sacrificed creature had no colors. Its power, toughness and mana
  value were already read as they last were on the battlefield (CR 608.2h), and
  `engine/crates/vellum_rules/src/interpret/scene/amounts.rs` now reads its
  colors the same way. Guard: a debug assertion in `Scene::total` stops any
  other amount that counts an object a cost took after it has left, and
  `a_sacrificed_creatures_colors_are_counted_as_it_last_was` in
  `engine/crates/vellum_rules_tests/tests/all/paid.rs` covers colors.

- A token whose copy exception gives it "When this token leaves the battlefield"
  (Hofri Ghostforge) left without the ability triggering. A trigger that looks
  back in time is matched before the permanent moves, on a path that read the
  abilities of faces, those that continuous effects grant and those of merged
  cards, but not those that copy exceptions give. The card table accepted such a
  trigger, so nothing said that it never fired. `look_back_given` in
  `engine/crates/vellum_rules/src/stack/trigger/other_zones.rs` now matches
  them. Guard: `a_token_returns_the_card_exiled_for_it` in
  `engine/crates/vellum_rules_tests/tests/all/link_exiled.rs`.

- "Enchanted permanent's controller sacrifices a nonland permanent of their
  choice, then that player loses 1 life" (Strangling Grasp) did nothing when the
  enchanted permanent had left the battlefield before the ability resolved.
  `Players::ControllerOf(Objects::AttachedTo)` looked only for a permanent that
  was still there and so named nobody, although `Scene::departed_host` keeps
  what the permanent last was (CR 608.2h). `Scene::players` in
  `engine/crates/vellum_rules/src/interpret/scene/players.rs` now reads the last
  controller from it. An ability that moved the permanent itself could not name
  its controller afterwards either, because the resolving ability is off the
  stack and nothing kept the row: `keep_resolving_host` in
  `engine/crates/vellum_rules/src/stack/trigger/kept.rs` now does. Guard:
  `a_sacrificed_hosts_controller_is_known_to_the_next_instruction` in
  `engine/crates/vellum_rules_tests/tests/all/attach_then_read.rs`, and the
  scenarios of `engine/cards/cards_2021_h2/mid/vengeful_strangler.rs` with a
  token and with a creature that its controller does not own. No lint can find
  the class, because whether a name that finds nothing should look back depends
  on the card's words.

- "Destroy target land. If that land was nonbasic, ..." (Molten Rain) and "If
  that permanent's mana value was 3 or less, proliferate" (Carnivorous Canopy)
  did nothing more when the target was indestructible or regenerated. The Phase
  translator wrote `Condition::Is(those(), ..)`, and `those()` names only what
  the destroy moved. Carnivorous Canopy now reads the target's mana value, and
  `b15_destroyed_kind` in the translator reads any other test before the
  destroy. Guard: `tested_object` in `bridge/b7_conditions_objects.py` refuses
  to draft the `those()` form after a destroy, and both cards have an
  indestructible-target scenario. A hand-written card can still make the
  mistake, because `those()` is right for "destroyed this way".

- "Dina gets +X/+0 until end of turn, where X is the sacrificed creature's
  power" (Dina, Soul Steeper) gave her +0/+0. The engine records what an
  ability's cost took only when `Ability::names_paid` says that the effect reads
  it, and `Effect::names_paid` did not look at the amounts inside the
  modifications of an `Effect::Modify`, nor at the numbers of counters that a
  permanent enters with. It now reads both
  (`engine/crates/vellum_card/src/effect/operands/paid.rs`). Guard:
  `every_effect_that_reads_what_its_cost_took_says_so` in
  `engine/crates/vellum_cards/src/tests/names_paid.rs` compares the answer with
  a walk of the whole effect, for every card, and the scenario of
  `engine/cards/cards_2021_h1/stx/dina_soul_steeper.rs` covers Dina.

- Activating Astrolabe or Gemstone Mine's mana ability, or another that adds
  mana of a color its player chooses and then does something else, crashed the
  game with an index out of bounds when the ability was activated at priority
  with a price (mana, or a counter). The loop that adds several fixed kinds of
  mana before the later instructions also took a term with a choice of kinds.
  Before that loop existed, the later instructions never ran on this path, so
  Astrolabe drew no card. The later instructions now run, and then the player is
  asked for the color. Guard: the scenario of
  `engine/cards/cards_1996/all/astrolabe.rs` activates it, chooses a color and
  checks the draw, and one of `engine/cards/cards_1997/wth/gemstone_mine.rs`
  does so with the last mining counter, when the land is sacrificed before the
  color is chosen.

- The solver offered no payment for a {W}{W} spell from Fountain of Cho with two
  storage counters and Wild Growth on it, although the engine said the spell can
  be paid for. `beyond_need` in
  `engine/crates/vellum_rules/src/mana/rich/prune.rs` leaves out an activation
  that removes more counters than a cost needs, and it compared only how much
  mana one counter fewer makes: {W}{G} is as much as {W}{W}. `removes_too_many`
  likewise took a leftover {G} for mana that one counter fewer would not have
  made. Both now count only the mana that the counters themselves make. Guard:
  `an_enchanted_storage_land_removes_the_counters_its_color_needs` in
  `engine/crates/vellum_search/tests/all/payment_references.rs`. The fuzzers
  check the solver against a brute-force reference, which is what found it.

- The fuzz reported false payment disagreements beside Grand Abolisher and
  Myrel, Shield of Argive. Their "during your turn" is a condition on a static
  ability, and `mana_locked` in
  `engine/crates/vellum_rules/src/reference/payment.rs` read the ban without it,
  so the reference said that an opponent's artifacts and creatures make no mana
  on that opponent's own turn. The engine was right. It now reads the condition.
  Guard: `an_animated_land_taps_for_mana_on_its_controllers_own_turn` and
  `a_talisman_makes_mana_on_its_controllers_own_turn` in the same test file, one
  for each of the two references that call it.

- When an effect changed the targets of a spell with several targets, a
  permanent that one target already was triggered "becomes the target" again if
  another target was changed to it, so ward asked for its cost twice. CR 603.2e
  says that such an ability does not trigger if the state already exists.
  `instruction` in `engine/crates/vellum_rules/src/stack/retarget.rs` now leaves
  out what the spell or ability targeted before the change. Guard:
  `a_change_of_targets_does_not_trigger_it_for_a_player_who_was_a_target_already`
  in `engine/crates/vellum_rules_tests/tests/all/you_targeted.rs`. No lint can
  find the class, because the event is raised correctly and only the rule says
  that it is not new.

- Nobody shuffled when a token copy of Dread was destroyed and its "shuffle it
  into its owner's library" ability resolved. The token had ceased to exist, and
  `owners_to_shuffle` read the owner of the source from its slot. CR 701.24c
  says that the library is shuffled anyway. It now reads the owner from the
  last-known row, which is kept for a source whose ability asks its owner.
  Guard: the scenarios of `SHUFFLES_A_DEPARTED_SOURCE`, in which Cosi's
  Trickster watches the shuffle.

- Impending Doom, Creature Bond and Banewasp Affliction punished the owner of
  the dead enchanted creature, not its last controller, when a different player
  had controlled it. "That creature's controller" read the new card in the
  graveyard, which an Aura's dies trigger names so that "return that card" can
  move it, and a card there has only an owner.
  `Players::ControllerOf(Objects::TriggeredOn)` now reads the row kept as the
  permanent left (see CR 608.2h) first. Guard: the stolen-creature scenario in
  Impending Doom's card file.

- When the AI sampled a hidden library in a game for ante, a card that had
  changed owner lost its first owner to whatever card was dealt into its slot,
  and the slot told the AI where the real card was. `redeal` in
  `engine/crates/vellum_kernel/src/observation.rs` deals identities anew among
  slots, and first owners are kept by slot. It now deals the first owners with
  the cards. Guard: `the_first_owner_follows_the_card_through_shuffles` in
  `engine/crates/vellum_rules_tests/tests/all/ante_owners.rs`, which covers the
  shuffles, the arranging of a library and the sampling. No lint finds the
  class, because a slot's card is also written where its identity stays.

- Pyre Zombie, Gigapede, Ghastly Remains and Master of Death asked for their
  cost after the card had left the graveyard in response, so a player could pay
  and get nothing. `.in_graveyard()` only limits where an ability triggers, and
  no condition was checked again on resolution (CR 603.4). The renderer added
  "if this card is in your graveyard" from the zone alone, so the card text
  still matched. Guard: the words now come only from the condition, so the card
  text check fails on a definition without it.

- When a creature mutated, the player saw "whenever this creature mutates" go on
  the stack, and sometimes resolve, before the creature changed. The engine sent
  no event as the mutating spell merged with the permanent, so the client showed
  the merge only when it compared the table with the finished view.
  `vellum_rules::objects::mutate` now records the spell's move to the merged
  zone. Guard: `a_mutating_creature_merges_before_its_trigger_goes_on_the_stack`
  in `engine/crates/vellum_session_tests/tests/script_order.rs`. No lint can
  find the class, because some moves leave their event to their caller on
  purpose.

- While Divine Visitation was being written, a player who also had Jinnie Fay
  was never asked which of the two token replacements to apply first, so only
  one of the two orders was possible (CR 616.1). `choose_ordered` in
  `engine/crates/vellum_rules/src/replacement/tokens.rs` asked for an order only
  beside effects that add or multiply tokens. Guard: "Divine Visitation applied
  first leaves Jinnie Fay to make Cats" in
  `engine/crates/vellum_cards/src/library/things_instead.rs`.

- In the same work, one creature token created instead detached every other
  token created with it, so a copied Equipment entered unattached. "Made other
  tokens instead" was one flag for all kinds of token in an event, which was
  right while such an effect replaced every kind. The flag is now one for each
  kind. Guard: "Divine Visitation leaves a copied Equipment attached" in the
  same file.

- Tapping Nyx Lotus by hand while paying a cost never asked for the color: the
  payment took the first one that paid. The same was true of "two mana of
  different colors" when it was written. A question asked inside a payment
  pauses the game only for a card with the `ManaReplacementOrder` capability and
  an activation listed in `mana::reveal::asks`, and a term that chooses its
  color apart was in neither. Guard: `Term::asks_as_paid` is what both read, and
  `different_colors.rs` taps by hand during a payment and expects the question.

- Ajani's Last Stand, while it was being written, could be sacrificed by its
  former controller after an opponent had taken it in response to its death
  trigger, and they still got the Avatar. `sacrifice(this())` follows the source
  whoever controls it, and nothing checks the controller (CR 701.21a). The card
  now sacrifices it only if the trigger's controller still controls it. Guard:
  the Word of Seizing test in
  `engine/crates/vellum_cards/tests/source_that_stays.rs`. It is a Rust test
  because XMage and Forge both allow the sacrifice. Other cards that use
  `sacrifice(this())` are not covered.

- Fraying Omnipotence had each player discard half their hand one player at a
  time, so a later player chose after seeing what an earlier one had discarded
  (CR 101.4). `Effect::Discard` read one count for all its players, so a count
  of each player's own hand could only be written inside `for_each_player`.
  Tinybones Joins Up used `for_each_player` for a plain "each discard a card"
  and had the same fault. The count is now read for each player of a group.
  Guard: the card check refuses a `for_each_player` whose only instruction is a
  discard or sacrifice of the player's choice that could name the players itself
  (`check/one_at_a_time.rs` in `vellum_card`).

- Retribution of the Ancients ("Remove X +1/+1 counters from among creatures you
  control"), while it was being written, offered an X of 1 at most with one
  creature that had three counters. An X paid with exactly X objects was bounded
  by the number of objects, and where the cost takes counters it is the counters
  that pay. The same payment also let a mana ability sacrifice a creature whose
  counters the announced X still needed, because the check beside the mana took
  any X as payable. Choosing which creature gives the next counter also stopped
  the game with a panic, which Light Up the Night's flashback did as well,
  because `purpose` in `casting/parts/eligibility.rs` named no question for an X
  paid with counters. `parts::most_x` now gives the bound in every place, and
  the question has its purpose. Guard: "One creature gives as many of the X
  counters as it has" and "A creature sacrificed for the mana gives none of the
  X counters" in `engine/crates/vellum_cards/src/library/counter_costs.rs`.

- In the shared-deck format, "each opponent who didn't discard a nonland card
  this way loses 3 life" (Kroxa, Titan of Death's Hunger) took the life from an
  opponent who had discarded a nonland card. `Players::DidntDiscard` asked who
  owned each discarded card, and a card in a shared graveyard has no owner. An
  instruction to discard now notes whose hand each card left, and
  `Players::DidntDiscard` and `Objects::DiscardedBy` both read that note. Guard:
  `discarded_by.rs` in `engine/crates/vellum_rules_tests/tests/all/` plays both
  in a game with one graveyard. No lint covers other readers that ask for the
  owner of a card in a graveyard.

- "You may pay {1}{R} and discard a card" was offered to a player with one
  Mountain and only Simian Spirit Guide in hand. The Guide was discarded, and
  the player then could not pay the rest. `may_pay_with_cards` counted the Guide
  both as the card to discard and as a source of the mana. It now offers a card
  only if the mana can still be paid without it. Guard: the two scenarios with
  the Guide in `engine/crates/vellum_cards/src/library/discarded_by.rs`.

- A stack of seven identical 2/2 Wolf tokens told to deal damage equal to their
  power to one creature dealt 2 damage, not 14, and gained life for one token.
  The loop over the damaging permanents read each stack as one creature. It now
  has every token deal its damage (`dealt_by_stack` in `interpret/fight.rs`).
  Guard: `stack_sources.rs` in `engine/crates/vellum_rules_tests/tests/all/`. No
  lint covers other loops over sources that could miss a stack.

- In a game of three or more players, storm made too few copies, and "the second
  spell cast this turn" named the wrong spell, once a player who had cast a
  spell that turn had left the game. `cast_before` and the `CastNumber::InTurn`
  matcher added up the casts of `State::players`, which leaves out those who
  have left. Both now add up `State::seated`. Guard: "the second spell is still
  the second after the first's caster leaves the game" in
  `engine/crates/vellum_cards/src/library/nth_cast.rs`. No lint covers other
  sums over the turn's history.

- While the cost of "This creature can't attack or block unless you pay {2}" was
  being written, a player with {2} and a stack of tokens that each owe it was
  offered a block of an attacker with menace, and then had no attacker to choose
  and no way back. The stack was priced as one creature and counted as two
  blockers. Each token that blocks is now paid for by itself
  (`requirements/blocks/paid.rs` in `vellum_rules`). Guard: `stacks/owing.rs` in
  `engine/crates/vellum_rules_tests/tests/all/combat/`. The enumerating
  reference has no stacks, so no seeded board covers this.

- With Oppressive Rays on a blocker and a second creature that some attacker
  required to block ("must be blocked if able" or Lure), a player could choose
  their blockers in an order that left the free creature out of the block it had
  to make, and finish. After each pick the most requirements that could still be
  obeyed was counted again from the blocks already made, so a pick that gave one
  up also lowered the bar. The count now starts from no blocks at all
  (`requirements/blocks/paid.rs` in `vellum_rules`). Guard: the 400 seeded
  boards of `attack_cost/own.rs` in
  `engine/crates/vellum_rules_tests/tests/all/combat/`, which follow every order
  of picks against the enumerating reference. The fault came with 41354347f8.

- A creature card with {X} in its mana cost that gained embalm for "its mana
  cost" asked its player to choose X, and they could pay mana for it. X is 0
  there (see CR 107.3g). `own_mana_cost::found` read the mana cost without
  setting X. It now goes through `of_card`, as the cost of Back from the Brink
  does. Guard: "A creature card with X in its mana cost is scavenged for X of 0"
  in `engine/cards/cards_2013/dgm/varolz_the_scar_striped.rs`.

- A scavenged card whose power counts the creature cards in a graveyard would
  have given one counter too few, because scavenge read its power in exile,
  where it no longer counts itself. It would have given none if the card had
  left exile. The kernel now keeps what the card was as the scavenge cost exiles
  it. Guard: the scenario with Boneyard Wurm in the same file.

- Several alike training tokens in one stack that trained together made
  "whenever this creature trains" trigger once, not once for each token, and all
  of them got their counters before any of those triggers resolved. Each token
  now resolves its own training or evolve ability (`grows_apart` in
  `stack/batch/members.rs`). Guard:
  `each_token_that_evolves_triggers_for_itself` in
  `engine/crates/vellum_rules_tests/tests/all/batched_triggers/each_token.rs`.
  No lint covers other triggers that are queued without a count of tokens.

- A search of the graveyard, hand and/or library (Boonweaver Giant, Runed Crown)
  by a player who can't search libraries (Ashiok, Dream Render) shuffled their
  library when they chose to search everywhere, though the text shuffles only a
  library searched this way. The shuffle looked at the zones chosen, not at
  whether the library was searched (`actions/search/zones_searched.rs` in
  `vellum_rules`). Guard: a scenario in `linked_search_and_attached.rs` in
  `vellum_cards` that reads the library's order after such a search.

- With `Tamiyo, Collector of Tales` on the battlefield, an opponent's ability
  that let several players each sacrifice a permanent to stop it ("unless that
  player sacrifices a creature") still asked Tamiyo's controller, and so did an
  opponent's optional sacrifice or forage. The rule was checked where one player
  was asked and not on these paths. The check is now where the sacrifice is
  chosen. Guard: the two `Acererak the Archlich` scenarios in
  `engine/cards/cards_2012/avr/sigarda_host_of_herons.rs`. No lint covers a new
  path that offers a sacrifice without asking the rule.

- An Aura that said "that player sacrifices it" about the enchanted permanent,
  as `sacrifice(Objects::AttachedTo)`, sacrificed nothing when an opponent
  controlled that permanent: the reference names only a permanent that the
  ability's controller controls. `Soul Tithe` now names it through `matching`,
  under a condition that "that player" still controls it. Guard: its scenario on
  an opponent's creature. The fault was found before it landed.

- `Phyrexian Rebirth` made a 2/2 Horror after destroying one mutated creature,
  because its definition sized the token with `Amount::ThatMany`, the destroy
  instruction's outcome, which counts each card of a merged or melded permanent.
  It now reads `Amount::DestroyedThisWay`, which counts permanents. Guard: its
  scenario that destroys a mutated creature. The fault was found before it
  landed.

- `Sphinx Ambassador` put onto the battlefield a creature card whose name the
  opponent had chosen: the test for the chosen name read only cards in public
  zones, and the card a search had found was still in the library. That card is
  now read there. Guard: the card's two scenarios, one naming the found
  creature. The fault was found before it landed.

- "Each creature tapped this way deals damage equal to its power" dealt one
  token's damage for a whole stack of identical tokens, because only sources
  named by a filter counted every token. Creatures tapped this way now count
  them too. Guard: `Master of the Wild Hunt`'s scenario with two Wolf tokens.
  The fault was found before it landed.

- `Paraselene`, `Fumigate`, `Culling Ritual`, `Death Begets Life` and
  `Decree of Pain` gave 2 life, mana or cards for one destroyed mutated or
  melded creature, because each read `Amount::ThatMany`, which counts cards.
  They now read `Amount::DestroyedThisWay`, and the Phase drafting tool writes
  it after a destroy. Guard: the text renderer writes "for each ... destroyed
  this way" only for `DestroyedThisWay`, so `card-text` fails a card that reads
  `ThatMany` there. Each of the five also has a mutated-creature scenario.

- A token made by embalm or eternalize counted toward devotion with the mana
  symbols printed on the card it copied, though the copy has no mana cost. A
  reader of a mana cost had to ask separately whether the copy's exceptions took
  it away, and devotion did not. `Copiable::mana_cost` in `vellum_kernel` now
  answers that a copy has no mana cost itself, so no reader can forget to ask.
  Guard: `an_embalmed_token_has_no_symbols` in `mana_symbols.rs` in
  `vellum_rules_tests`.

- `reference::outlets::is_outlet` treated any mana ability with
  `CostPart::Chosen` as an outlet, including reveal-mana abilities
  (`reveal_mana`), which the payment solver plans as ordinary mana abilities.
  When an unrestricted reveal-mana ability was on the battlefield, the reference
  skipped it as an outlet while the solver planned it, causing a false
  payment-solver disagreement. `is_outlet` now excludes `reveal_mana` abilities.
  Guard: `Sacellum Godspeaker`'s scenario with a power-5 creature card in hand.

- `Circle of Affliction`'s "Whenever a source of the chosen color deals damage
  to you" never triggered, and neither did `Bloodline Pretender` for a creature
  of the chosen type that entered or `Species Specialist` for one that died.
  Only the matcher of a cast passed a trigger's subject the value its source had
  chosen, and every other one compared the object with no value, which nothing
  has. `MatchSubject::matches` in `vellum_rules` now reads a chosen color, type
  or player for them all. A chosen card name is still read only of a cast, and
  the load check refuses it elsewhere. Guard:
  `a_trigger_is_about_the_creatures_of_the_chosen_type` in `chosen_filters.rs`
  in `vellum_rules_tests`, and `Circle of Affliction`'s scenarios, one with a
  source that was sacrificed before it dealt the damage.

- A spell with improvise (such as `Kappa Cannoneer`) could be offered as
  castable by tapping a stack of alike artifact tokens, then panic in
  `casting::steps::pay_mana` with `a spell offered is payable`.
  `Funds::with_free_substitutes` and `Funds::pays_with_objects` counted every
  token in a stack via `slot_units`, whereas `object_options` excluded the
  entire stack slot (`Bitboard::single(slot)`) and `after_free_substitutes`
  counted each stack as one object (`free.count()`), leaving no artifact tap
  options and no mana plan. `after_free_substitutes` and the no-mana branch now
  use `State::count_objects`, and `object_options` simulates splitting one token
  off a stack with multiplicity above one so the remaining tokens stay available
  for the rest of the cost. Guard:
  `the_champion_keeps_to_its_work_in_a_four_seat_game` in `multiplayer.rs` in
  `vellum_cli` exercises this case.

- The script listing crashed on `The Millennium Calendar`, whose moments reach
  500 time counters: a recorded condition held a number of counters in a byte,
  so it could not be read back. The condition now holds the type of the count in
  the player's view. Guard: `conditions_parse` in `vellum_cli` reads 1,000
  counters.

- A prompt purpose added in the middle of the list gave 58 later purposes new
  numbers, which changed the hash of every game state with such a question
  pending. It is now last. Guard: `purposes_keep_their_numbers` in
  `vellum_card`, which already existed and found it on the release train.

- The special action that stops a delayed trigger, and "artifacts" as a chosen
  value, were each added in the middle of an enum that a game state hashes by
  position, so existing games changed hash. They are now last, and the comments
  on `ChosenValue` and `ManaActionStart` say to add there, as those on `Opt` and
  `Pending` did. Guard: `corpus_never_changes` in `vellum_bench`, which found it
  and passes with its old pins.

- `New Way Forward`'s prevention shield panicked in
  `replacement::damage::shields::with_rider` with "the card check asks for the
  one ability that gains or deals" (introduced by `4e51c73d4b`).
  `prevent_instruction` created `ShieldFilter::SourceDealsToPlayer` whenever a
  spell prevented the next time a chosen source would deal damage to its
  controller and had any `then` ability, without checking whether that `then`
  ability was an `IF_PREVENTED` rider (`gains_prevented` or `deals_prevented`)
  rather than a reflexive trigger (`Trigger::REFLEXIVE`). As a result,
  `New Way Forward` skipped `wait_for_prevention` and entered `with_rider` with
  neither rider ability. `prevent_instruction` now checks
  `is_inline_player_rider` before creating `ShieldFilter::SourceDealsToPlayer`.
  Guard:
  `rust:vellum_cards::cards::dump::scoped_dump_preserves_witnesses_and_generated_seeds_in_order`
  runs all hand-written card scenarios including `New Way Forward`.

- **Emerge sacrificed every token of a stack.** In a game in the `Large` layout,
  which keeps like tokens in one slot, choosing one token of a stack for a
  spell's emerge cost remembered the whole slot, and paying the cost sacrificed
  them all. Harmonize takes the same step, so it tapped them all.
  `casting::reduced::choose` now splits one token off the stack, as the choice
  of any number of objects already did. Guard:
  `one_token_of_a_stack_is_sacrificed` in
  `vellum_rules_tests/tests/all/reducing_costs/offering.rs`, for emerge and
  offering.

- A creature put onto the battlefield blocking one member of an attacking band,
  as `Flash Foliage`'s Saproling is, blocked that member alone, and the rest of
  the band dealt its combat damage to the player (CR 702.22h). Only a declared
  block spread to the band. A creature moved to block another attacker had the
  same fault. Both now go through `combat::block_undeclared`, which spreads the
  block. Guard: the scenario "a token created blocking one member blocks the
  whole band" of `Benalish Hero`.

- With `Swirl the Mists` on the battlefield and white chosen, `Jet Medallion`
  still made black spells cheaper and not white ones, "your devotion to black"
  still counted black mana symbols, and a creature's own "When this creature
  dies, destroy target nonblack creature" read "nonblack" although it was
  "nonwhite" as the creature died. `Glamerdye` and `Mind Bend` on the one
  permanent had the same faults. The filter of a rule change in force was read
  as printed, because the rule is known by a number that every permanent with
  the same text shares; a devotion took the printed colors; and only a granted
  ability kept its words as its permanent left. A filter is now read through the
  words of each permanent that makes the rule (`rule_change::any_accepts`), a
  resolved effect keeps the words it began with (`Payload::RuleWords`), a
  devotion goes through `Words::colors_of`, and every ability that looks back in
  time captures its words while a text change is in force. Guard: the tests in
  `vellum_rules_tests/tests/all/land_types/words_of_all.rs`, one for each
  reader. No type stops the next reader from passing `Words::NONE`, since that
  is right for an emblem and for a color that a player chose.

- `Kindle the Carnage`'s "You may repeat this process" was still offered with an
  empty hand, where another pass does nothing, so a player that always accepts
  never ended the spell. `interpret::repeat` stops a repeat whose first
  instruction has nothing to act on, but a discard at random names no objects,
  so it counted as always possible. A discard at random from an empty hand now
  ends a repeat whose other instructions are all "if you do". Guard:
  `the_loop_ends_without_a_question_when_the_hand_runs_out`.

- A card exiled by one instruction could not then deal damage:
  `Selfless Exorcist`'s "that card deals damage equal to its power" dealt none,
  because a damage source that is no permanent was only found when it had left
  the battlefield or was a spell. `Scene::source_elsewhere` now finds the exiled
  card. Guard: `Selfless Exorcist`'s generated scenarios, which XMage and Forge
  also play.

- While writing `Charmed Pendant` and `Shifty Doppelganger`, review found that
  the Pendant counted a milled card that had shuffled itself back into the
  library, chose among several milled cards by slot, and read whatever a moved
  card had become, and that a stolen Doppelganger returned to its owner. Guards:
  `a_milled_card_that_returns_to_the_library_adds_no_mana` in
  `vellum_cards/tests/milled_cards.rs`, and the scenario "A stolen Shifty
  Doppelganger returns under the activator's control". The other two cases have
  no guard: no card in the pool makes its controller mill more than the cost
  says.

- With "Goblin" changed to "Elf" by `Artificial Evolution`, `Dragon Fodder`
  still made Goblins, and with "red" changed to "blue" by `Mind Bend`,
  `Krenko, Mob Boss` still made red ones. `Séance`'s copy was still a Spirit
  after "Spirit" was changed, and `Repel the Abominable` still spared Humans
  after "Human" was. A token was built from its own definition, whose words
  nothing read through its creator's text changes, and an effect that outlasts
  its spell had room for the color words of the text alone. What a token's color
  and subtype words read as is now part of its copiable values
  (`Copiable::read_through`), a copy exception keeps what its creature type
  reads as (`Copiable::with_addition_read`), and a lasting effect names a whole
  captured set of words by its index (`Resolution::kept_words`). Guard: the
  scenarios in `vellum_cards/src/tests/text.rs`, one for each reader.
  `ColorChanges` and `LandChanges`, which kept a part of a text's words, are
  gone, so an effect can no longer keep some of the words and drop the others.

- While writing `Cryptic Gateway`, whose cost taps two creatures and whose
  effect reads both, the ability forgot the types of one of them if it had left
  the battlefield, but only when that creature had the higher slot number. The
  rows of last-known information for a carried group are kept only in a game
  with `Capability::CarriesEntrants`, which its card did not set. An ability
  that reads each permanent its cost tapped now sets it. Guard: the scenario
  "Cryptic Gateway reads a tapped creature that has left as it last was", which
  the card check plays with the slots dealt and reversed.

- While writing `Wolverine, Fierce Fighter`, whose damage heals the damage
  already marked on him, review found that excess damage was measured against
  the toughness that the healed damage had left, so 4 damage from two creatures
  counted as excess on a 3/5 that had 2 damage marked. What is lethal was read
  before the damage was replaced. `Lasts::before_all` now leaves out marked
  damage that will be healed. Guard: `healed_damage_makes_no_damage_excess`,
  which deals such damage in combat and outside it.

- `Way of the Mind Sculptor` never drew a card for a loyalty ability that
  removed two or more counters. A trigger on an activation keeps the activated
  ability's place on the stack in the field that holds an event's number, so the
  number of counters removed was overwritten before the intervening "if" read
  it. An ability with that "if" now keeps the number
  (`stack::trigger::acts::counting_removed`), and the definition check allows
  the condition nowhere else. Guard:
  `an_ability_that_asks_for_removed_counters_triggers_only_on_enough_of_them`.

- The AI counted a planeswalker that stays with no loyalty, as `Sanctum Lurker`
  allows, as one that any attack kills, so it sent attackers at it and spent
  removal to save its own. `vellum_search` now skips such a planeswalker
  wherever it compares power with loyalty. No guard: an attack that gains
  nothing breaks no rule, so no check can tell it from a poor choice.

- The creature that a Warrior of `Sosuke, Son of Seshiro` damaged survived the
  end of combat, and so did a creature that `Stone-Tongue Basilisk` damaged. The
  delayed ability read `that_card()`, the object an ability triggered on, but an
  ability that waits for a step triggers on no object, so it destroyed nothing.
  The damage trigger now carries the creature to the delayed ability
  (`delay_with`), which destroys `carried_object()`. Guard: card validation
  refuses a delayed step ability that reads the object it triggered on
  (`Malformed::TriggeredOn`), with a test in `vellum_card`'s `check/tests.rs`,
  and both cards have a scenario in which the damaged creature survives the
  damage.

- `Moonlit Meditation` on a flipped creature, such as a flipped
  `Akki Lavarunner`, offered tokens that were flipped too. Whether a permanent
  is flipped is its status, which a copy does not take, but the replacement read
  the creature's copiable values without clearing it, as every other instruction
  that creates copies does. Both places that make such tokens now call
  `as_copied`. Guard: `copies_of_a_flipped_creature_are_not_flipped`.

- While writing `The Black Gate`, a creature that "can't be blocked by creatures
  that player controls" could still be blocked by the chosen player's creatures.
  The effect did not keep which player its resolution chose, so the blockers
  were compared with nobody. The effect now keeps the player's seat, as
  "creatures of that color" already keeps a color, and each such effect reads
  only its own number. Guard: the card table refuses the filter for a group of
  attackers and the definition check refuses it in a static ability
  (`BlockedBy::remembers_a_choice`), since neither keeps a choice, and the
  card's scenario has the chosen player's creature unable to block.

- `Key to the Side-Door`'s second ability could never be activated. A cost's
  filter is read outside any resolution, where `Filter::SameNameAs` of
  permanents matches nothing, so no card in hand qualified. Every check passed,
  because no generated scenario pays that cost. Cost eligibility now compares
  the names with the battlefield itself. Guard: the card's scenarios pay the
  cost, and are refused it for an opponent's legend and for another name. No
  check finds a cost that nothing can ever pay.

- `Clown Car` cast with a large X failed as its ability resolved, in any game
  whose resolutions may pause, because each die took one of the 32 random
  entries of the pause record. The record now holds how many dice show each
  face. Guard: `vellum_rules_tests` rolls 40 dice in such a game.

- With `Brazen Dwarf` out, `Clown Car`'s three dice triggered it three times:
  "one or more dice" triggered on every die's event. `Event::DieRolled` now says
  which die leads its roll. Guard: a scenario on `Clown Car` with
  `Brazen Dwarf`.

- A game panicked when a forecast ability was activated from a hand, because the
  record that an ability had been used this turn was only allowed on a
  permanent. It may now sit on an object in any zone. Guard: the scenario
  "forecast taps a creature once each upkeep" of `Piercing Rays`.

- In a game with ninjutsu, `Slab Hammer`'s trigger panicked when its land was
  returned: the payment looked for a spell being cast, to remember what the
  returned permanent was attacking. Only the cost of casting or activating does
  that now. Guard: the scenario "a land returned as it attacks gives +2/+2 in a
  game with ninjutsu".

- A game panicked with "a body asked a question without declaring that it
  pauses" when a draw replaced by `Words of Waste` or `Words of Wind` had a
  player choose. `Effect::ReplaceNextDraw` now asks whenever what replaces the
  draw does. Guard: the debug assertion, which the fuzzers reach; no type ties
  an instruction that carries other instructions to what they ask.

- A state-based destruction in a game with umbra armor read a permanent's
  abilities while the continuous effects were out of date, after an earlier
  permanent of the same event was saved. The layers are refreshed before each
  permanent. Guard: the debug assertion on reads of stale layers, which the
  fuzzers reach.

- Fuzz games reported that the engine disagreed with its enumerating references
  where the references were wrong. The attack reference paid `Norn's Annex`'s
  {W/P} with mana only, and the block and convoke references counted a stack of
  like tokens as one creature. Both are fixed; the references are themselves the
  guard, and the fuzzers compare them on every decision.

- When a creature died to state-based actions from `-1/-1` counters before a
  trigger checking
  `Condition::Is(Objects::TriggeredOn, Filter::Whose(&Players::You))` resolved,
  `reads_characteristics` in `vellum_kernel::last_known` omitted
  `Filter::Whose`, so the condition missed the last-known controller snapshot
  and took the else branch. `reads_characteristics` now includes non-chosen
  `Filter::Whose` filters. Guard: the `Auntie Ool, Cursewretch` scenario
  "Putting -1/-1 counters on a creature you control draws a card with Auntie
  Ool".

- `create_copy_except` of a targeted card in exile (`Objects::Target(_)`)
  created zero tokens because `vellum_rules::zones::tokens::copies` omitted
  `Objects::Target(_)` from the non-battlefield copy set, so
  `Espers to Magicite` resolved its reflexive trigger without creating the
  artifact copy. `copies.rs` now includes `Objects::Target(_)` when the target
  is in exile. Guard: the `Espers to Magicite` scenario "Espers to Magicite
  exiles opponent graveyard and creates a noncreature artifact copy".

- `Effect::Delay` carrying an optional target (`Objects::Target(_)`) created a
  delayed triggered ability even when zero targets were chosen, so
  `Depthshaker Titan` put an empty sacrifice trigger on the stack at the next
  end step when its enters ability resolved with zero targets.
  `vellum_rules::stack::delayed_triggers::instruction` now skips creating the
  delayed trigger when `object` is `Objects::Target(_)`, `objects` and targeted
  players are empty, and the target spec is optional. Guard: `Depthshaker Titan`
  generated scenario 114 ("change types with every permanent an enchantment from
  hand") against XMage and Forge.

- A creature returned to its owner when a control-changing effect with a
  mid-turn duration (`WhileSource`, `WhileAttachedToIt`, `WhileAffectedHas`, or
  `WhileAffectedMatches`) ended during its owner's turn could attack right away,
  violating CR 302.6. `duration_capabilities` gave those durations only
  `Capability::BoundDurations` without `Capability::StaticControl`, so
  `control_changes::note` never ran, and `before_state_actions` in
  `vellum_rules::sba` called `control_changes::note` before ending bound
  durations. `affected_durations::noted` now sets `Capability::StaticControl`
  when one of those durations modifies control, and `before_state_actions` notes
  control changes after bound durations end. Guard: `source_durations` in
  `vellum_rules_tests` checks that a returned creature is summoning sick for
  each of those four durations.

- Two paths read `derived` while `derived_dirty` was set during fuzz games:
  `tap_attackers` in `vellum_rules::combat::finish` checked vigilance after
  recording attackers or tapping an earlier attacker could mark layer results
  dirty, and `move_ordered` in `vellum_rules::replacement::event` matched
  triggers after preparing arrivals, noting graveyard piles, or choosing a
  battle protector could mark layer results dirty. Both paths now refresh stale
  layers before reading. Guard: the debug assertion on reads of stale layers,
  which the fuzzers reach.

- A debug build stopped with "derived read while dirty" when `Surge to Victory`
  resolved while `Phyrexian Ingester` was on the battlefield. Exiling the target
  card changes what the Ingester's static ability reads, which makes the layer
  results stale, and the next instruction of the same spell chose "creatures you
  control" from them. `Run::carry_out` now refreshes stale layers before every
  instruction, so no instruction reads what the one before it left behind.
  Guard: the scenario in `engine/cards/cards_2021_h1/c21/surge_to_victory.rs`,
  which the debug assertion on stale reads stops without the refresh.

- With a stack of alike tokens in a `Large` game, an ability of one token that
  dealt 4 damage counted as 2 damage for "whenever this deals N or more damage",
  because `match_dealt_total` in `vellum_rules::stack::trigger::damage` divided
  the damage by the size of the whole stack even when one token dealt it.
  `SourceTotal` now says how many tokens deal the damage, and the trigger is
  counted for that many. Guard: `batched_triggers::exact_damage` in
  `vellum_rules_tests`.

- The damage that a prevention shield's spell deals ("If damage is prevented
  this way, Deflecting Palm deals that much damage to that source's controller")
  was never offered to the triggers on all the damage a source deals at one
  time, because `spell_deals` in
  `vellum_rules::replacement::damage::prevented::follow_ups` dealt it without
  calling `dealt_in_all`. It now does. Guard: the scenario "damage dealt by a
  prevention shield triggers Matoc" in the file of `Matoc, Lavamancer`.

- A player who controlled `Yarok, the Desecrated` and played `Petrified Hamlet`
  named two lands, but only the second name applied. A doubled or copied enter
  trigger resolves twice, and `State::link_chosen` replaced the first card name
  with the second. A permanent now keeps every card name it chose, and the
  readers of "the chosen name" ask about each with `State::has_chosen_name` or
  `State::card_names_chosen`. Guard: the two Yarok scenarios in
  `engine/cards/cards_2026_q2/sos/petrified_hamlet.rs`.

- With a stack of alike tokens in a `Large` game, one token that dealt damage by
  its own ability triggered "whenever a source you control deals exactly 1
  damage to you" (`Sahir, Visitor in Darkness`) once for every token of the
  stack. Where a shield prevented 1 of the combat damage of three 2/2 tokens,
  the rules read 5 / 3 = 1 damage for each, although two of them dealt exactly
  2, so `Matoc, Lavamancer` missed its trigger. `Event::Damage` did not say
  which tokens dealt the damage, and each trigger worked it out from the size of
  the stack. The event now carries `Dealers`: how many tokens dealt the damage,
  how much each did, and what was left for the last one. Prevention,
  multiplication and redirection of damage keep it up to date. Guard:
  `batched_triggers::uneven_damage` in `vellum_rules_tests` and the unit tests
  of `vellum_rules::replacement::damage::divided`.

- When an opponent picked some of the cards in their hand and the controller was
  asked something afterwards, a state dealt for the controller could replay the
  pick onto other cards. Each pick was recorded as a place among the candidates,
  and identical cards count as one candidate, which depends on cards the
  controller can't see. Another player's picks from their hand now record the
  card taken. Guard:
  `an_opponents_pick_from_hand_survives_a_deal_for_the_caster` in
  `vellum_rules_tests`.

- "You may attach it to a creature you control" could not be declined:
  `Armored Skyhunter` always attached the Equipment it put onto the battlefield.
  `about_instruction` in `vellum_rules::interpret::choose` ignored the
  `optional` flag of a choice that is about an object, as the host of an
  Equipment is, and asked for a creature with no way to stop. It now asks a
  choice that may end. Guard: the scenarios for `Armored Skyhunter` and
  `Inventory Management` in `vellum_cards::library::former_attachments`, which
  decline.

- `Forbidding Spirit`'s "until your next turn, creatures can't attack you or
  planeswalkers you control unless their controller pays {2} for each of those
  creatures" charged nothing: every creature attacked for free. The sum of the
  costs to attack (`cost_of_makers` in `vellum_rules::continuous::combat_rules`)
  read only the permanents whose static abilities make such a cost, and the cost
  of a resolved effect belongs to no permanent. `combat_rules::attack_prices`
  now adds the effects that are in force for the player attacked, and the card
  table refuses a counted cost (`Governed::AttackCostWithPlaneswalkersBy`) from
  an effect, which would have no permanent to count for. Guard: the scenario
  "Forbidding Spirit's enters trigger makes each attacker cost {2} until its
  controller's turn" in
  `engine/crates/vellum_cards/src/library/attack_in_life.rs`.

- An attacker whose planeswalker or battle had left combat could not be blocked:
  `can_block` returned false for `AttackTarget::Removed` and
  `AttackTarget::RemovedPlaneswalker`, although CR 506.4c says it "may be
  blocked". `defenders::attacks` and the landwalk check in `evasion` did the
  same. They now name the player who controlled the planeswalker, or the one
  defending player, through `defenders::removed_defender`. Guard: the scenarios
  `an_attacker_whose_planeswalker_left_can_be_blocked` in
  `vellum_rules_tests::combat`.

- In a game with a card that returns creatures face down as basic lands, such as
  Yedora, Grave Gardener, a player who was asked to choose a card name was
  offered an empty name. The game's table holds a nameless definition for what
  such a permanent is, and the catalog of names skipped only the three older
  definitions of this kind that it listed one by one. It now skips every
  definition without a name. Guard:
  `typed_face_down::a_face_down_definition_adds_no_name_to_choose` in
  `vellum_rules_tests`.

- A creature that Yedora, Grave Gardener returned face down as a Forest land was
  a land without the Forest type, so nothing that counts or finds Forests saw
  it. The game's table answered that every face-down permanent has no subtypes,
  which is true of a plain 2/2 and not of one whose effect lists a subtype. It
  now reads the subtypes of the face-down face. Guard: the Yedora scenario in
  `vellum_cards::library::face_down_lands_and_turns` asserts the Forest type,
  and those of `typed_face_down` assert the Cyberman type.

- A card in exile that its player could play for its cost for as long as it
  stayed there, and also cast without paying its mana cost as "a spell from
  among" some cards, was offered for its cost alone. The rules read one
  permission for each card and passed over the one that allows only so many
  casts, to save it, so the monarch never got the free cast of
  `Court of Locthwain`. The free cast is now offered beside the other
  (`casting::start::limited_free`), and only that cast uses the permission up.
  Guard: the scenario "the monarch casts one spell exiled with Court of
  Locthwain for nothing" in `vellum_cards::library::linked_windows`.

- "When this creature dies, if it was enchanted" and "if an Aura you controlled
  was attached to it" did nothing: the ability triggered as the creature died,
  and was then removed as it resolved. An intervening "if" is asked again at
  that point (CR 603.4), when the Aura is no longer attached to anything.
  `Condition::asks_what_was_attached` in `vellum_card` marks the questions whose
  answer a departure settles, and it listed only "enchanted" and "equipped"
  asked of `Objects::TriggeredOn`. It now also covers `Filter::EnchantedByYou`,
  `Filter::EquippedWith` and `Filter::Modified`, and `Objects::This` for an
  ability that triggers only on its own source. Guard: the scenarios of
  `Gunner Conscript` and `Dawn Evangel`, and
  `a_departure_settles_what_was_attached` in `vellum_card`.

- Ian the Reckless, destroyed with its attack trigger on the stack, dealt no
  damage and offered no "may". "If it's modified" is asked again at resolution,
  and only a sacrificed cost recorded whether a departed permanent was modified.
  Every permanent that leaves in a game that asks now records it
  (`keep_modified`), and the departed-source condition reads it. Guard:
  `a_modified_creature_that_left_still_deals_its_last_power` in `vellum_cards`'
  `departed_modified` tests.

- A card name that an ability chose while its source was phased out, as when its
  controller casts Teferi's Protection in response, was forgotten, so the
  source's later abilities did not know it. `interpret::named::link_chosen` kept
  a name only for a permanent on the battlefield that is phased in, though a
  phased-out permanent is still the same object. It now asks whether the source
  is the same object. Guard: the scenario "Day of the Moon remembers a name
  chosen while it is phased out" in
  `vellum_cards::library::guesses_and_x_modes`.

- An effect that lasts until a player casts a spell hashed the same as one that
  lasts until its source leaves, so the search could take two different
  positions for one. Two changes that landed apart each gave their new
  `Duration` variant the number 22 by hand, and a later renumbering disagreed
  with the list in `layout_contract`, which failed. The hash now writes the
  variant's discriminant. Guard: the compiler, which gives each variant its own
  discriminant. `Duration` variant the number 22 in `Duration::variant`. Each
  variant has its own number again. Guard: Clippy's `match_same_arms` lint,
  which refuses two arms with one number.

- Rapid Augmenter got its +1/+1 counter for a creature spell that its controller
  had taken from the player who cast it. "If it wasn't cast" was written as "you
  didn't cast it", and a permanent remembered only whether its controller cast
  it. The permanent now remembers another caster too, and
  `Condition::EnteredUncast` asks about any player. Guard: the scenarios of
  `uncast_entries` in the rules library, which take a spell with Invert
  Polarity.

- An artifact that entered as a copy of a planeswalker, with an exception that
  took the planeswalker type away, entered with loyalty counters. The entry read
  the loyalty printed on the copied face and never the copy's card types. Guard:
  the scenario of Machine God's Effigy that copies Gideon Blackblade.

- Pirated Copy's "whenever this creature or another creature with the same name"
  triggered only for itself. The matcher of a trigger's subject answered no to
  `Filter::SameNameAs` of the ability's source, although no check refused such a
  trigger. It now compares the two names as the event happens. Guard: the
  scenarios of Pirated Copy, in one of which an opponent's creature draws a
  card. `Duration` variant the number 22 in `Duration::variant`. Each variant
  has its own number again. Guard: Clippy's `match_same_arms` lint, which
  refuses two arms with one number.

- A spell with "Replicate—Tap an untapped Dalek you control" offered one payment
  too many when a Dalek also had to be tapped for the spell's mana. A cast
  checks what a mana payment leaves for the other costs, but skipped payments
  that only tap their sources, because no cost paid any number of times tapped
  permanents before. `parts::squad::taps` in `vellum_rules` now has every
  payment of such a spell checked. Guard:
  `a_permanent_is_not_tapped_for_mana_and_for_replicate` in
  `vellum_rules_tests`. card.

- A creature that attacked with Conjurer's Mantle or Shared Animosity and died
  before the trigger resolved had no creature types to compare, so no card
  shared one with it. `SharesCreatureTypeWithObjects` of the triggering creature
  did not keep its last-known information, as `SharesOneOf` of it does. Guard:
  the scenario of Conjurer's Mantle whose attacker is destroyed first.
  `vellum_rules_tests`.

- The Caves of Androzani's chapter put no counter on a token picked from a stack
  of identical tokens. The pick splits one token into its own slot, and the
  instruction then read only the slots it had offered. It now acts on the slots
  the picks return. Guard:
  `some_tokens_of_a_stack_get_another_counter_each_and_the_rest_do_not` in
  `vellum_rules_tests`.

- Idris, Soul of the TARDIS exiled Azor's Gateway, used its borrowed "{1}, {T}:
  Draw a card, then exile a card from your hand", and got the exiled card's mana
  value and abilities as well as the Gateway's. The memo of an exiled card named
  the permanent that exiled it, but not the card whose ability did so, so every
  ability of the permanent referred to every card it had exiled. In a game where
  a permanent can have another card's abilities, an exiled card now remembers
  that card (`Memo::ExiledByAbilityOf`), and `State::referred_to` returns only
  the cards that the asking card's own abilities exiled. Guard: the scenario of
  a borrowed Azor's Gateway in
  `engine/crates/vellum_cards/src/library/chosen_as_attached.rs`, and
  `a_borrowed_ability_does_not_count_the_card_that_lends_it` in `vellum_cards`.

- The First Doctor got no counter when a spell had cascade from Quandrix,
  Zhulodok, Bloodbraid Marauder's delirium or a "your next spell has cascade"
  effect such as TARDIS's. `Filter::HasCascade` read only the printed face and
  the grants on the card. A spell given cascade any other way is now marked as
  it becomes cast. Guard: the scenarios of The First Doctor with Quandrix,
  Bloodbraid Marauder and TARDIS in `vellum_cards`' rules library.

- Countering an activated or triggered ability with "its controller loses life"
  or "its controller draws a card" did nothing to anyone, as with Ertai
  Resurrected. An ability on the stack is no object, so
  `controller_of(target())` found no player. Each resolution now records the
  controller of every legal ability target as it begins. Guard:
  `the_controller_of_a_countered_ability_loses_the_life` in
  `vellum_rules_tests`.

- The card load check accepted "you may pay {2} or {2}", a choice between two
  equal payments of mana, so its unit test failed on staging.
  `Cost::mana_choice` now refuses equal ways. Guard:
  `other_choices_of_costs_are_refused` in `vellum_card`.

- In a shared-deck game, a player whose cards went to the top or bottom of the
  library (Aetherspouts) was asked where each went but never to order them. A
  card in a shared library has no owner, and the cards to order were picked by
  its owner after the move, so they all counted as the caster's. The player who
  was asked about a card now orders it. Guard:
  `a_player_orders_the_creatures_aetherspouts_put_into_the_shared_library` in
  `vellum_cards`.

- With three identical Blasted Landscapes in the graveyard, Herald of the
  Forgotten could ask which of the two others to return after one had been
  chosen, depending on which internal slot each copy had. The one candidate
  offered for identical cards was the lowest slot, which could be the middle
  copy of the three, and choosing it left two copies that were no longer
  adjacent. The first copy in graveyard order is now offered. Guard: the
  generated scenarios of Herald of the Forgotten in `vellum_cards`, which are
  replayed under every slot order.

- A creature given a type that no card of the game names (choose "Another
  creature type" with Unnatural Selection) shared no creature type with a
  changeling, so Secret Tunnel would not pair them and Coat of Arms counted
  neither for the other. The comparisons of two sets of creature types looked
  only at the types the game numbers and at the "every creature type" bit, not
  at the bit for an unnamed type. Guard: scenarios for Secret Tunnel, Coat of
  Arms and White Lotus Tile in `vellum_cards`, one for each kind of comparison.

- A second waiting trigger that says "Do this only once each turn" offered its
  action again when the permanent had left the battlefield after the first was
  taken, as with two dice for Priority Boarding and a Disenchant in response.
  The use was a memo of the permanent, which ends as it leaves. When another
  trigger of the same ability is waiting, or the permanent has already left, the
  use is now also a `TurnFact::ActionTaken`, which names the object and outlasts
  it. Guard: `two_triggers_of_a_permanent_that_left_are_taken_once` in
  `vellum_rules_tests`, and the scenarios of a destroyed Priority Boarding in
  `engine/crates/vellum_cards/src/library/revealed_by_dice.rs`.

- "Each player chooses an artifact, a creature, and a land" (Grenzo's Rebuttal)
  read the permanents once and collapsed identical ones together, so an artifact
  creature token from a stack could not be chosen twice, and the twin of a
  chosen card was never offered. It now reads them for each type and keeps
  chosen ones apart, as "choose one of each" does. Guard: the Grenzo's Rebuttal
  twin scenario in `vellum_cards`' `around_the_table` library.

- Auto-pay tapped Gold Myr or Llanowar Elves for a generic cost and left an
  untapped land, so the creature could no longer attack or block. A mana
  creature had the same rank as a basic land, and the tie went to whichever card
  name came first. A source that is a creature now ranks after one that is not.
  Guard: `automatic_payment_taps_lands_before_mana_creatures_in_either_seat`.

- A spell or ability that targets "an Aura attached to a creature" (Devout
  Harpist, Piety Charm, Seedling Charm) was never offered. Target filtering
  answered `Filter::AttachedTo` only for "attached to a permanent" and said no
  to every other host filter. It now tests the host against that filter. Guard:
  the Devout Harpist scenario in its card file.

- The prompt that asks for left or right (Mystic Barrier) was added in the
  middle of the list of prompt purposes, so every later purpose had a new number
  and each game state with such a question pending had a new hash. The prompts
  for skipping a step and for spending mana of any type were then added before
  it, which renumbered it again. All three now follow the purposes that had
  numbers before them. Guard: `purposes_keep_their_numbers` in `vellum_card`,
  which already existed and found it on the release train.

- Activating Caller of the Untamed, while it was being added, crashed whatever
  described its prompt. `objects_being_chosen` assumed that a cost which chooses
  an object asks as its parts are paid, but this card is chosen earlier, as X is
  announced. It now answers nothing at that step. Guard: the card's own
  scenarios, which describe every position they reach.

- The cumulative upkeep of Aboroth and Psychic Vortex, whose cost is an action,
  asked a question titled with the card's name, so the player could not tell
  what they would do or how many times. The optional-effect wording only read
  `May` effects, and fell back to the asker's name. The view now words it from
  the action and the number of age counters. Guard:
  `an_upkeep_action_says_what_and_how_often`.

- With identical tokens sharing one slot, a counter gather onto one of them gave
  its total to every token of the stack, and a stack of attackers that each may
  choose where their damage goes chose once for all, and could not choose the
  twin of a creature already chosen. The slot was read as one permanent. The
  token that receives is now split off, each attacker is asked for itself, and a
  chosen creature is offered apart from its twins. Guard: the `stacked_choosers`
  tests in `vellum_rules_tests`.

- A creature that had mutated, exiled by Tawnos's Coffin and returned, came back
  without the counters it had, while the card was being added. The counters are
  noted on one of its cards, and the return looked for them only when it moved
  exactly one card. Each card of what was a merged permanent now returns with
  what was noted. Guard:
  `each_card_of_a_merged_permanent_returns_with_the_counters_noted` in
  `vellum_rules_tests`.

- **A copied ability believed what happened before the copy was made.** With a
  Ferris Wheel ability on the stack, its controller rolled a 2 to visit, so that
  ability did nothing (see CR 610.4c). A copy of it made afterwards did nothing
  either, because it kept the original's note that the roll had happened. A copy
  now starts without the note. Guard: the scenario "a copy of a Ferris Wheel
  ability made after the roll still starts a ride" in the rules library.

- In a game whose only card that adds phases was Swinging Ship, its extra
  combat, while it was being added, was put into the turn's plan but never
  played. A game follows that plan only if a card in it can change the turn's
  structure, and the list of instructions that do so did not have the new one.
  Guard: `phases_after_the_first_combat_follow_it_until_it_has_ended`, whose
  game has no other card that changes a turn.

- A debug build of a four-player Commander game stopped with "the payability
  prefilter disagrees with the outlet reference": the exhaustive reference said
  Urza's controller could not pay a cost that the engine said they could.
  Something had stopped artifacts' activated abilities, and the reference left
  such an artifact off its board, so Urza's ability could not tap it either. A
  stopped artifact now stays on that board with no abilities of its own. Guard:
  `an_outlet_taps_an_artifact_whose_own_mana_ability_is_stopped` in
  `vellum_rules_tests`.
  [Fix](https://github.com/thurn/vellum/commit/b0414985fdd9c62054969f33b3ce43bc32e8b7b3).

- With all damage to creatures dealt to one creature instead, a stack of three
  tokens and a 6/16 creature were each dealt 1 damage by each of the four, and
  the 6/16 creature survived. Noncombat damage to a stack is replaced as what
  one token is dealt, and only the redirection a player chooses for each
  permanent multiplied it by the tokens when it moved the damage elsewhere. The
  replacement loop now does so for every redirection. Guard: one place in that
  loop sees each change of recipient, and
  `all_the_damage_of_a_stack_is_dealt_to_the_creature_it_is_redirected_to` in
  `vellum_rules_tests`.
