### Prompt wording for the arranging, paying, declaring, choosing and dividing purposes.
###
### The rules at the top of prompts.ftl hold here. Each message is one purpose, with an attribute
### for each string it shows. `$source`, `$cost`, `$what` and `$count` are text or numbers the
### session fills in; `$picked` is the number picked, which the client adds when it formats.

# Arena: WCknTZNbraE 1:25:28.5, krskVfn2v5Q 20:20.5 ("Assign Damage", over "Drag creatures to
# pre-assign damage.").
prompt-combat-damage =
    .title = Assign Damage

# Arena: UrGalw_f35w 56:30.5, iRr-GeSF0lI 1:01:01.0, rjPyWNcNT_Y 17:34.0 ("Order Triggers", over
# "Drag triggers to choose resolution order").
prompt-trigger-order =
    .title = Order Triggers
    .subtitle = Drag triggers to choose resolution order

# Composed: from `prompt-trigger-order`. The recordings show no copies put in an order.
prompt-copy-target-order =
    .title = Order Copies
    .subtitle = Drag copies to choose resolution order

# Arena: IHPV6yRaFlk 19:58.0, E5Hzcz9AWLk 9:03.0 and 27:23.5 ("Scry", over "Drag cards to put them
# on the top or bottom of your library."), a library sorting screen.
prompt-scry =
    .title = Scry
    .subtitle = Drag cards to put them on the top or bottom of your library.

# Arena: 3SEgIYXJgdQ 7:04.7, 2VW6ZzmS8U4 12:47.0 (Undercity Sewers and Raucous Theater),
# iRr-GeSF0lI 1:01:36.5 and jD7VqaT8VC8 16:49.0 (Consider).
prompt-surveil =
    .title = Surveil
    .subtitle = Drag cards to put them on the top of your library or into your graveyard.

# Composed: from "Drag cards to order them on top of your library." (yvNZVakbnrQ 22:50.5,
# 32:32.0): only an opponent's is in the recordings (pE4XSNi-nZc 27:18.0).
prompt-put-back =
    .bottom = Put cards on the bottom.
    .top =
        { $most ->
            [0] Put a card on top.
            [1] Put a card on top.
           *[other] Put { prompt-number-word } cards on top.
        }

# Composed: no recording shows an optional repeat. Built as an optional question is, with the
# answers named for what they do.
prompt-repeat =
    .title = Repeat?
    .yes = Repeat
    .no = Stop
# Composed: the stakes of the next flip of a doubling coin flip.
prompt-repeat-stakes = Next flip: { $count } life

# Composed: putting a card from hand on top of the library as a cost, using the discard-as-cost
# prompt with its own words.
prompt-put-on-top =
    .title = Put a card on top of your library

# Composed: a fateseal is not in the recordings but as an opponent's (pE4XSNi-nZc 34:55.0). Its
# answers are a scry's piles.
prompt-fateseal =
    .title = Top of Library

# Composed: `prompt-scry` for several cards of another player's library. Arena has no such card.
prompt-fateseal-many =
    .title = Fateseal
    .subtitle = Drag cards to put them on the top or bottom of their library.

# Arena: IHPV6yRaFlk 19:58.0, jD7VqaT8VC8 29:41.5 ("TOP"), a scry's pile.
prompt-answer-top = TOP

# Arena: IHPV6yRaFlk 19:58.0, jD7VqaT8VC8 29:41.5 ("BOTTOM"), a scry's pile.
prompt-answer-bottom = BOTTOM

# Composed: the yes of Lost Days' "second from the top or on the bottom", as `prompt-answer-top`.
prompt-answer-from-top =
    { $n ->
        [2] SECOND FROM TOP
       *[other] { $n } FROM TOP
    }

# Composed: a scry's browser under the asker's name, with its piles ("Subtlety"); `.unnamed`
# where no name is known.
prompt-top-or-bottom =
    .title = { $source }
    .unnamed = Top or Bottom?

# Composed: no recording shows a player mutating their own creature. Built as the top-or-bottom
# choice is, but asking the question, because the two cards show beside it.
prompt-mutate =
    .title = Over or Under?
    .yes = OVER
    .no = UNDER

# Composed: no recording shows unleash. A yes or no worded as the other optional
# questions are, over Take Action and Decline. `$kind` is the counter kind's name, as "+1/+1".
prompt-entry-counter =
    .title = Put a { $kind } counter?

# Composed: no recording shows graft. A yes or no worded as the other optional questions are,
# over Take Action and Decline. `$kind` is the counter kind's name, as "+1/+1".
prompt-graft =
    .title = Move a { $kind } counter?

# Composed: no recording shows tribute. Asked of the opponent chosen, titled with the keyword and
# its number as fabricate's choice is, over paying and Decline. `$count` is N.
prompt-tribute =
    .title = Tribute { $count }
    .yes = Pay Tribute

# Arena: HZqIS7wFshc 9:03.5 ("Fabricate 1" over two ability faces, "Put a +1/+1 counter on
# Marionette Apprentice" and "Create a 1/1 colorless Servo artifact creature token"). No recording
# shows a larger N, so those sentences are composed. `$most` is N, and `$name` is the permanent
# that would get the counters.
prompt-fabricate =
    .title = Fabricate { $most }
    .counters =
        { $most ->
            [1] Put a +1/+1 counter on { $name }.
           *[other] Put { $most } +1/+1 counters on { $name }.
        }
    .tokens =
        { $most ->
            [1] Create a 1/1 colorless Servo artifact creature token.
           *[other] Create { $most } 1/1 colorless Servo artifact creature tokens.
        }

# Arena: nvFECVD1Sfg 21:05.5 ("Endure 1" over "Put 1 +1/+1 counters on Descendant of Storms" and
# "Create a 1/1 white Spirit creature token"), 4_5h98ZoL50 25:26.5 (the same for 4). One counter is
# singular here. `$most` is N, and `$name` is the permanent that endures.
prompt-endure =
    .title = Endure { $most }
    .counters =
        { $most ->
            [1] Put 1 +1/+1 counter on { $name }.
           *[other] Put { $most } +1/+1 counters on { $name }.
        }
    .token = Create a { $most }/{ $most } white Spirit creature token.

# Composed: no recording shows riot. Titled with the keyword over two ability faces, as fabricate's
# choice is. `$name` is the creature that enters.
prompt-riot =
    .title = Riot
    .counter = Put a +1/+1 counter on { $name }.
    .haste = { $name } gains haste.

# Composed: no recording shows a counter put or removed as one choice. The two faces of a chooser
# of one ability face, under "Choose One". `$kind` is the counter kind's name, as "lore".
prompt-put-or-remove-counter =
    .put = Put a { $kind } counter
    .remove = Remove a { $kind } counter

# Composed: no recording shows a player guessing about a card. The controller's two buttons name
# the kinds, and the guesser's title names the one chosen.
prompt-choose-land-or-nonland =
    .title = Choose land or nonland
    .land = Land
    .nonland = Nonland

# Composed: no recording shows a player skipping a step they would begin. `$count` is the life that
# skipping it gains.
prompt-skip-step =
    .title = Skip your draw step?
    .skip = Skip (Gain { $count } life)
    .keep = Draw

# Composed: no recording shows an effect that lets one spell be paid with mana of any type. The
# buttons say whether this spell uses the effect up.
prompt-spend-any-type =
    .title = Spend mana of any type?
    .use = Use on this spell
    .keep = Save for later

# Composed: no recording shows a player choosing which of the coins they flipped to ignore. The two
# buttons name the results: of a flip that is won or lost, or of one where only the face matters.
prompt-keep-flip =
    .title = Keep one flip
    .won = Won
    .lost = Lost
    .heads = Heads
    .tails = Tails

# Composed: Unfinity is not in Arena, and no recording shows a player choosing among dice. The dice
# are the options of the chooser that asks for one of two instructions, each by its number, and an
# optional change has the chooser's Decline below them.
prompt-ignore-die =
    .yours = Choose one of your rolls to ignore.
    .opponent = Choose one of your opponent's rolls to ignore.
    .player = Choose one of the rolls to ignore, made by { $player }.
prompt-die-modifier = Change a roll?
# Composed: the permanents that let the player play a card from a graveyard, or cast it from
# the top of their library, are picked on the battlefield, and the button uses what lets them play it without any of those.
prompt-play-permission =
    .title = Play it with which permanent?
    .other = Another Effect
prompt-adjust-die =
    .life = Pay { $count } life to change which roll?
    .counter = Remove a { $counter } counter to change which roll?
prompt-die-result = { $result }
prompt-die-direction =
    .subtitle = Increase or decrease the roll.
    .increase = Increase to { $result }
    .decrease = Decrease to { $result }
# Composed: as above. The stored dice are the options, each toggled by a press, with the ordinary
# Decline below them that becomes Done once one is chosen.
prompt-reroll-stored = Reroll which results?
prompt-stored-die = d{ $sides }: { $result }
prompt-exchange-die =
    .which-roll = Exchange which roll with base power or toughness?
    .which-stat = Exchange the roll with which?
    .power = Base power: { $stat }
    .toughness = Base toughness: { $stat }

prompt-guess-top-card =
    .land-title = Is the top card of their library a land?
    .nonland-title = Is the top card of their library a nonland card?
    .yes = Yes
    .no = No

# Composed: no recording shows a guess about a hand. `.unnamed` stands until the card is named.
prompt-guess-card-in-hand =
    .title = Is { $name } in their hand?
    .unnamed = Is the named card in their hand?

# Composed: `.draw-title` follows a wrong guess, when revealing draws a card.
prompt-may-reveal-hand =
    .title = Reveal your hand?
    .draw-title = Reveal your hand and draw a card?

# Composed: after each flip won, of a spell that may stop there.
prompt-flip-again =
    .title = Flip another coin?

# Composed: no recording shows a mana value guess. The two options name the two sides of the
# threshold `$over` ("Greater than 4" and "4 or less").
prompt-guess-mana-value =
    .title = Guess Mana Value
    .over = Greater than { $over }
    .at-most = { $over } or less

# Composed: the color chooser (LegP5lqmrmY 26:03.0, lWgUE2pJg7o 14:14.0) names the choice
# under Choose One. Only assignment names the creature receiving a sector.
prompt-sector =
    .subtitle = Choose a sector.
    .assign = Choose a sector for { $card }.
    .alpha = Alpha
    .beta = Beta
    .gamma = Gamma

# Arena: RwKoGGUmw2k 23:00.5, gIhJjyoJ0_M 27:44.0 ("Explore", over "Drag the card to put it on
# top of your library or into your graveyard.", its piles "Library" and "Graveyard").
prompt-explore =
    .title = Explore
    .subtitle = Drag the card to put it on top of your library or into your graveyard.
    .yes = Graveyard
    .no = Library

# Arena: G-0349Izc0U 12:04.5 ("Pay {1}.") and 0VsYGs88NXA 56:48.5, 3sEoP_s4DQE 25:15.0,
# SswBO8aOOgc 23:48.5 ("Pay {2}{U}."). Decline and Auto Pay are shown in both cases.
# Composed: `.yes`, and `.unnamed`, the title of a cost with no mana.
# Arena: Z7v8MeRXmR0 5:40.5, 6:40.0, 7:25.5 (a waterbend cost, "Pay {3}.", with Cancel and Auto
# Pay, which names what is left as permanents are picked).
# Arena: r7GGmxMFc50 8:02.5 (Leaf-Crowned Visionary, "Pay {G}.", with Decline and Auto Pay).
# Composed: `.and-life`, mana and life paid together so that an effect does not happen, as
# "Ward—{2}, Pay 2 life." asks.
prompt-pay-cost =
    .title = Pay { $cost }.
    .and-life = Pay { $cost } and { $count } life?
    .unnamed = Pay { "{0}" }.
    .optional = Pay { $cost }.
    .yes = Pay { $cost }

# Arena: Tg8DchnuSjE 22:57.0 (Hexgold Slith, "Pay {E}{E}?"), 29:30.0 and 35:23.5 (Electrozoa,
# "Pay {E}?"), with "Decline" over "Take Action". Composed: `$cost` is one symbol for each
# counter up to four, and the number and one symbol for none or for more than four
# ("Pay 6 {E}?").
prompt-pay-counters =
    .title = Pay { $cost }?

# Composed: no recording shows poison counters taken as a cost. The words follow the card's own
# ("Ward—Get five poison counters.").
prompt-get-counters =
    .title = Get { $cost }?

# Composed: no recording shows a counter removed as a cost while an ability resolves. The
# words follow the card's own ("you may remove two oil counters from it").
prompt-remove-counters =
    .title = Remove { $cost }?

# Arena: WCknTZNbraE 27:25.5, XYkigNjhINU 1:02:46.0 ("Pay 2 life?", over "Select whether to pay 2
# life or to enter the battlefield tapped."; "Pay 2 Life", "Enters Tapped").
prompt-pay-life =
    .title = Pay { $count } life?
    .yes = Pay { $count } Life
    .no = Enters Tapped

# Composed: life paid so that an effect does not happen, as cumulative upkeep or Sylvan Library
# asks: the land's question with Decline for its no, since nothing enters tapped. Where the no
# puts the card asked about on an end of its library, as Sylvan Library's does, the no says so
# as the land's "Enters Tapped" says what its no does (`.top`, `.bottom`).
prompt-unless-pays-life =
    .title = Pay { $count } life?
    .yes = Pay { $count } Life
    .top = Put on Top
    .bottom = Put on Bottom

# Arena: 0VsYGs88NXA 55:32.0, 3sEoP_s4DQE 25:01.0 ("Select a value for X.", its button "Pay" over
# the value). Mockingbird: _IBqPx0gcag 20:07.0.
prompt-x =
    .title = Select a value for X.
    .confirm = Pay

# Arena: Ho50lkx10Zc 14:48.0, 40:49.5 ("Choose amount of {E} to pay.", "Pay 0", "Pay 1",
# "Pay 2"). `$cost` is one counter of the kind paid. Composed: `.unnamed` omits the kind.
prompt-pay-any-counters =
    .title = Choose amount of { $cost } to pay.
    .unnamed = Choose amount to pay.
    .confirm = Pay { $count }

# Composed: the recordings show no payment of any amount of life, so it is worded and drawn as
# the payment of any amount of {E} above.
prompt-pay-any-life =
    .title = Choose amount of life to pay.
    .confirm = Pay { $count }

# Composed: the recordings show no bounded optional repeated mana payment, so it is worded and
# drawn as the payment of any amount of {E} above. `$cost` is one payment's mana cost.
# `.mana` is for payments of {1}, as Minds Aglow's "each player may pay any amount of mana" is asked.
# `.total` is what all players have paid so far, below that title and in a pill for every player.
prompt-pay-up-to =
    .title = Choose times to pay { $cost }.
    .mana = Pay any amount of mana.
    .total = X is { $total }
    .unnamed = Choose times to pay.
    .confirm = Pay { $count }

# Composed: Arena has no card with assist. It is asked on the other players' avatars, as a chosen
# player is, and its button Decline chooses nobody.
prompt-assist-helper = Choose a player to help pay.

# Composed: what the player chosen for assist is asked. It is drawn as the payment of any amount of
# {E} above. Once it is answered, every player reads `.paid` on the spell, as the count of a squad
# payment is read there.
prompt-assist-pay =
    .title = Pay how much?
    .confirm = Pay { $count }
    .paid = Assist { $count }

# Composed: the recordings show no choice of how many counters to put, as Esper Terra's "Put up
# to three lore counters on it" asks. Its words are the card's own, and its button says the
# number, as Arena's "Submit 0" does (IHPV6yRaFlk 35:30.0). `$counter` is the counter's name
# ("lore") and `$name` the permanent's. `.unnamed` is for a permanent the view can't name.
prompt-put-counters =
    .title = Put { $counter } counters on { $name }.
    .unnamed = Put { $counter } counters.
    .confirm = Submit { $count }

# Arena: g_Oit-lEcs4 10:46.0 ("Select Cost", over "Φ represents a cost of 2 life.", with "Done"
# and "Cancel": Dismember cast).
prompt-phyrexian-cost =
    .title = Select Cost
    .subtitle = Φ represents a cost of 2 life.

# Arena: yvNZVakbnrQ 54:31.0, sMpAJ0HKDdg 30:21.0, and WCknTZNbraE 46:39.5
# ("Choose options.", "Replicate 0").
prompt-replicate =
    .title = Choose options.
    .confirm = Replicate { $count }

# Composed: modelled on replicate's prompt above, for additional mana paid for counters on an
# entering permanent.
prompt-pay-more-for-counters =
    .title = Choose options.
    .confirm = Pay { $count }

# Composed: modelled on replicate's prompt above, for an additional cost with no keyword that may be
# paid any number of times. A spell can ask about two such costs, so the subtitle says which.
prompt-repeated-cost =
    .title = Choose options.
    .subtitle = Pay { $cost } any number of times.
    .confirm = Pay × { $count }

# Composed: modelled on replicate's prompt above, because no recording shows a multikicker
# spell cast.
prompt-multikicker =
    .title = Choose options.
    .confirm = Multikicker { $count }

# Composed: modelled on replicate's prompt above, because no recording shows a squad spell
# cast.
prompt-squad =
    .title = Choose options.
    .confirm = Squad { $count }

# Composed: modelled on replicate's prompt above, because no recording shows a spell that costs
# less for each counter removed as it is cast.
prompt-remove-counters-for-reduction =
    .title = Choose options.
    .confirm = Remove { $count }

# Composed: the recordings' games begin with the choice made ("You Go First", 0VsYGs88NXA
# 16:58.0).
prompt-play-or-draw =
    .title = Play or draw?

# Composed: Arena asks nothing, "Mulligan" and "Keep 7" stand under who goes first (0VsYGs88NXA
# 16:58.0, UrGalw_f35w 16:04.5). The buttons are the decision's candidates.
prompt-mulligan =
    .title = Keep or mulligan?

# Arena: jD7VqaT8VC8 49:52.0, 50:00.5 ("Cast that card?", under "Select Card to Cast"; "Cast that
# card without paying its mana cost?", XYkigNjhINU 19:07.5, I3Te0m1bBFw 26:15.0). The subtitle is
# the asking card's "you may cast" sentence as a question where its text has one
# (_R14oAqrau4 30:05.0, TbrYIs2juCw 54:45.5). Composed: `.confirm`, as Arena casts by a click
# on the card.
prompt-cast-offer =
    .title = Select Card to Cast
    .subtitle = Cast that card?
    .confirm = Cast

# Arena: _R14oAqrau4 30:05.0, TbrYIs2juCw 54:45.5. The cast offer's subtitle when the asking
# card's text has a "you may cast" sentence: that sentence as a question, from the card's text.
prompt-cast-offer-question = { $question }

# Composed: no recording shows cipher. Modelled on exploit's "Sacrifice a creature?" over the
# creatures the card may be encoded on, answered by one of them or by Decline. `$card` is the
# name of the resolving spell.
prompt-encode-creature =
    .title = Encode { $card } on a creature you control?
    .unnamed = Encode on a creature you control?

# Composed: no recording shows cipher. The cast offer's subtitle for a copy of the encoded card,
# asked as Arena asks "Cast that card without paying its mana cost?" (XYkigNjhINU 19:07.5).
# `$card` is the card's name.
prompt-cast-encoded-copy =
    .named = Cast a copy of { $card } without paying its mana cost?
    .unnamed = Cast a copy without paying its mana cost?

# Arena: rg0z2C27a5s 19:15.0, 22:02.0 and 2tqQUXqz5xs 33:05.0.
prompt-cast-offer-madness = Cast for madness cost or put into graveyard.

# Composed: the subtitle of a defeated Siege's offer to cast its back face, under the cast offer's
# title. No recording shows a battle defeated: this is the Siege's sentence (CR 310.12b) asked as
# Arena asks "Cast the exiled card without paying its mana cost?" (_R14oAqrau4 7:26.0,
# xYJSoAit4X8 9:37.5).
prompt-cast-offer-transformed = Cast it transformed without paying its mana cost?

# Arena: 92KeSu_ByBg 23:32.5 ("(Hidden Volcano) Cast that card without paying its mana cost?",
# under "Select Card to Cast", with "Hand"): the offer to cast the card a player discovers, which
# goes to their hand when they do not cast it. The name is left out (UI Conventions 14).
prompt-discover-offer =
    .subtitle = Cast that card without paying its mana cost?
    .decline = Hand

# Arena: SN9QFe2kM4Y 28:26.0, jD7VqaT8VC8 41:50.0 ("Select Card to Cast" over "Play the exiled
# card without paying its mana cost?", with Decline): the offer to play the card hideaway
# exiled.
prompt-play-offer =
    .title = Select Card to Cast
    .subtitle = Play the exiled card without paying its mana cost?

# Arena: 0VsYGs88NXA 18:50.0, 3sEoP_s4DQE 17:48.0, TbrYIs2juCw 55:26.45 ("Choose One", over
# "Click an option below to select it.").
prompt-act =
    .title = Choose One
    .subtitle = Click an option below to select it.

# Composed: the resolving card's instruction that uses the chosen die result.
prompt-dice-assignment = { $instruction }

# Arena: UrGalw_f35w 45:18.5 ("Choose Color", under "Choose One"). Arena takes a color at a
# click.
prompt-color =
    .title = Choose Color

# Composed: on "Choose Color"; no recording shows colorless offered beside the colors.
prompt-color-or-colorless =
    .title = Choose colorless or a color

# Composed: on "Choose colorless or a color"; no recording shows artifacts offered beside the
# colors.
prompt-artifact-or-color =
    .title = Choose artifacts or a color

# Composed: the wheel has no words or submit button (tovCPHl-gOM 44:03.17, IHPV6yRaFlk 23:04.40);
# The creature type heading follows "Choose Color".
prompt-creature-type =
    .title = Choose Creature Type

# Composed: on "Choose Creature Type"; no recording shows a planeswalker type chosen.
prompt-planeswalker-type =
    .title = Choose Planeswalker Type

# Arena: woCWwYZ7hcs 45:43.5 (Coldsteel Heart as it enters).
# The named form is composed for a commander that chooses its color before the game.
prompt-color-entry =
    .title = Choose One
    .unnamed = Choose a color.
    .named = Choose a color for { $card }.

# Arena: jD7VqaT8VC8 16:32.5, RwKoGGUmw2k 32:17.5 (True-Name Nemesis).
# The instruction stands alone, with no heading.
prompt-choose-player =
    .unnamed = Choose a player.

# Composed: the same avatar choice when only opponents are eligible.
prompt-choose-opponent =
    .unnamed = Choose an opponent.

# Composed: on "Choose Color"; no recording shows a basic land type chosen.
prompt-basic-land-type =
    .title = Choose Basic Land Type
    .unnamed = Choose a basic land type.

# Composed: on "Choose Basic Land Type"; no recording shows a nonbasic land type chosen.
prompt-nonbasic-land-type =
    .title = Choose Nonbasic Land Type
    .unnamed = Choose a nonbasic land type.

# Composed: on "Choose Color"; no recording shows a land type chosen.
prompt-land-type =
    .title = Choose Land Type
    .unnamed = Choose a land type.

# Composed: on "Choose Color"; no recording shows a card type chosen.
prompt-card-type =
    .title = Choose Card Type
    .unnamed = Choose a card type.
# Composed: on "Choose Color"; no recording shows odd or even chosen.
prompt-parity =
    .title = Choose Odd or Even
    .unnamed = Choose odd or even.
# Composed: on "Choose Color"; no recording shows left or right chosen.
prompt-direction =
    .title = Choose Left or Right
    .unnamed = Choose left or right.
# Composed: as the question above. `$parity` is "Odd" or "Even"; `$yours` and `$theirs` count creatures.
prompt-parity-option = { $parity }: { $yours } of yours, { $theirs } of theirs

# Arena: xc8o0M3H124 8:47.0 (Pithing Needle), 4NAmeM3Eoj4 17:27.0 (Disruptor Flute). A
# name of a kind ("a nonland card name") has the same heading.
prompt-card-name =
    .title = Choose a card name.

# Composed: no recording shows a wish's choice from outside the game.
prompt-wish =
    .title = Choose a Card

# Composed: Arena reveals a companion before the game without asking.
prompt-companion =
    .title = Choose Companion

# Arena: FHDdnadkX70 4:51.5, Jid9FrYiQSs 23:25.0 ("Opening Hand Actions", "Submit"). Every action
# is picked as the prompt opens, and "Submit" alone answers with those still picked, none or all.
prompt-opening-hand =
    .title = Opening Hand Actions
    .subtitle = You will take all available opening hand actions unless you deselect them.
    .submit = Submit

# Composed: on "Choose Color".
prompt-replace-word =
    .title = Choose Word to Replace

# Composed: on "Choose Color".
prompt-new-word =
    .title = Choose New Word

# Composed: on "Choose Creature Type".
prompt-replace-creature-type =
    .title = Choose Type to Replace

# Composed: on "Choose Creature Type".
prompt-new-creature-type =
    .title = Choose New Type

# Arena: 3sEoP_s4DQE 28:32.5, bJQDi6NIrZA 21:42.5 ("Distribute damage among any number of target
# creatures.", rjPyWNcNT_Y 17:40.0 "...and/or planeswalkers."). Composed: `.unnamed`.
prompt-divide-damage =
    .title = Distribute damage among { $what }.
    .unnamed = Distribute damage.

# Composed: as `prompt-divide-damage`.
prompt-distribute-counters =
    .title = Distribute counters among { $what }.
    .unnamed = Distribute counters.

# Arena: 3sEoP_s4DQE 28:32.5, bJQDi6NIrZA 21:42.5 ("Submit", with no count): the button that
# confirms a division.
prompt-submit-alone = Submit

# Composed: no recording shows a bid. It is drawn as the payment of any amount of life above,
# with "Pass" on the button while the number set does not top the high bid. `$count` is the high
# bid, and `.opening` is the first bid, which has none to top.
prompt-bid-life =
    .opening = Choose your opening bid of life.
    .title = Top the bid of { $count } life?
    .confirm = Bid { $count }
    .pass = Pass

# Composed: no recording shows a redistribution of life totals. `$player` is `hud-shortcut-seat`.
prompt-redistribute-life =
    .you = Choose whose life total you get.
    .opponent = Choose whose life total your opponent gets.
    .player = Choose whose life total { $player } gets.

# Composed: no recording shows a number choice; "Submit" is `prompt-submit-alone`.
# `.guess-title` asks an opponent for the number chosen in secret, in as few words.
prompt-choose-number =
    .title = Choose a number.
    .guess-title = Guess the number.

# Composed: the recordings show Sagas with read ahead only from the opponent's seat, so none shows
# the choice.
prompt-read-ahead =
    .title = Read Ahead
    .subtitle = Choose a starting chapter.

# Arena: UrGalw_f35w 57:11.5, RwKoGGUmw2k 23:07.5 ("Tap any number of other creatures you control
# with total power 3 or more.", with Cancel and Submit; Submit counts the selected creatures'
# total power, RwKoGGUmw2k 23:09.0). Auto Pay follows UI Conventions, "Paying with permanents".
prompt-crew =
    .title = Tap any number of other creatures you control with total power { $count } or more.
# Composed: no recording shows a teamwork payment. The words are those of its reminder text, which
# has no "other" since the spell is no creature.
prompt-teamwork =
    .title = Tap any number of creatures you control with total power { $count } or more.

# Arena: 3sEoP_s4DQE 54:04.0, 54:08.0 ("Saddle 3": the saddle activation's title, over the crew
# payment's selecting creatures and Submit).
prompt-saddle =
    .title = Saddle { $count }

# Composed: no recording shows an attach choice. The words are the instruction's.
prompt-attach-which =
    .title = Attach { $what }.
# Composed: as `prompt-attach-which`, where the filter is unknown.
prompt-attach-which-unnamed = Attach an Equipment.
# Composed: as `prompt-attach-which`, asked next, of what the Equipment goes on.
prompt-attach-to =
    .title = Attach { $name } to { $what }.
# Composed: as `prompt-attach-to`, where the Equipment or the filter is unknown.
prompt-attach-to-unnamed = Choose what to attach it to.
# A choice from the hand or graveyard for a permanent the effect has already named.
prompt-choose-attachment = Choose a card to attach.
prompt-choose-attachment-to = Choose a card to attach to { $name }.

# Composed: the instruction of an effect that does something "for each color", asked once for
# each. `$what` is "a white Dragon", or "a Cleric" for each creature of a party to keep.
prompt-choose-of-color = Choose { $what }.

# Composed: the instruction of an effect that puts a counter of each kind on a permanent its player
# chooses, asked once for each kind. `$counter` is "a shield counter" and `$what` is "a Fish".
prompt-put-counter-on =
    .title = Put { $counter } on { $what }.
    .unnamed = Put { $counter } on one of them.

# Arena: lD1ugQMKlDo 1:04:15.0, 1:06:08.0. One pick pays, with no Submit.
prompt-station =
    .title = Tap a creature to add charge counters equal to its power.
# Composed: as `prompt-station`, where a creature that can be tapped stations with another number than its power.
prompt-station-unnumbered = Tap a creature to add charge counters.

# Composed: no recording shows harmonize. The pick of up to one creature to tap for its cost,
# in the words of its rule (CR 702.180a), with Decline to tap none.
# Composed: each player in turn may tap creatures, as Raiding Party asks.
prompt-tap-any-number =
    .title = Tap any number of { $what }.

prompt-tap-cost =
    .title = Tap up to one untapped creature you control.

# Arena: g_Oit-lEcs4 3:50.5, 8:40.0 ("Tap two untapped creatures you control.", with Submit 0 /
# Submit 2), used for conspire's cost, which has no decline.
prompt-tap-two =
    .title = Tap two untapped creatures you control.

# Composed: the same sentence for the permanents an effect offers to tap as it resolves, with
# Decline to tap none. $what is card text: "two untapped creatures and/or Treasures you control".
prompt-tap-named =
    .title = Tap { $what }.

# Composed: the pick of the permanents a cost untaps, as Arena words the pick of those a cost
# sacrifices. $what is card text: "two tapped creatures you control".
prompt-untap-named =
    .title = Untap { $what }.

# Composed: ward's "Discard a card at random." asked of the player who targeted, in the words of
# the other costs they may decline.
prompt-unless-mills =
    .title = Mill { $count ->
        [one] a card
       *[other] { $count } cards
    }?
    .yes = Mill { $count ->
        [one] a Card
       *[other] { $count } Cards
    }
prompt-unless-discards-at-random =
    .title = Discard { $count ->
        [one] a card
       *[other] { $count } cards
    } at random?
    .yes = Discard

# Arena: 0VsYGs88NXA 20:46.0, SswBO8aOOgc 23:48.5 ("Auto Pay", under a cost being paid).
prompt-auto-pay = Auto Pay
# Arena: ZHtP28qXqKs 39:49.0 ("Pay With {S}", under the cost of a spell that asks whether {S} was
# spent on it), ZHtP28qXqKs 31:06.5 ("Pay With {S}{S}{S}{S}{S}"). $mana is the symbols.
prompt-pay-with-mana = Pay With { $mana }

# Composed: the recordings show no convoke or improvise payment (UI Conventions, "Paying with
# permanents").
prompt-convoke =
    .title = Tap creatures to Convoke

# Composed: as `prompt-convoke`.
prompt-improvise =
    .title = Tap artifacts to Improvise

# Arena: 5UHzpVvUkfI 47:31.0, y1U1ASq94mY 17:45.0 ("Delve", over "Each card you exile from your
# graveyard pays for {1}", with "Submit 0" and "Cancel").
prompt-delve =
    .title = Delve
    .subtitle = Each card you exile from your graveyard pays for { "{1}" }

# Arena: 0VsYGs88NXA 27:29.0, 3sEoP_s4DQE 23:41.5 ("Choose attackers.", with "No Attacks" and "All
# Attack"); 0VsYGs88NXA 27:29.5, 37:14.0, IEXcjBn3BXk 38:13.0 ("1 Attacker", "2 Attackers").
# Arena aims an attacker with an arrow and no words (SswBO8aOOgc 33:30.5).
# The target headings are composed. `$card` is the creature awaiting a defender.
# client: picked
prompt-attack =
    .title = Choose attackers.
    .aim = Choose attack target
    .aim-for = Choose attack target for { $card }
    .picked =
        { $picked ->
            [1] 1 Attacker
           *[other] { $picked } Attackers
        }
    .decline = No Attacks
    .auto = All Attack

# Arena: 0VsYGs88NXA 18:12.0, 5UHzpVvUkfI 1:01:22.0 ("Choose blockers.", with "No Blocks");
# 0VsYGs88NXA 18:13.0, 53:45.0, IEXcjBn3BXk 24:05.0 ("1 Blocker", "2 Blockers"). `.aim` is
# composed.
# client: picked
prompt-block =
    .title = Choose blockers.
    .aim = Choose what to block
    .picked =
        { $picked ->
            [1] 1 Blocker
           *[other] { $picked } Blockers
        }
    .decline = No Blocks

# Arena: 0VsYGs88NXA 20:46.0, 3sEoP_s4DQE 39:01.5 ("Cancel", under what a cast asks and under a
# browser of ways to use a card; 0VsYGs88NXA 18:50.0).
prompt-cancel = Cancel

# Arena: 0VsYGs88NXA 27:29.5, 3sEoP_s4DQE 26:21.0 ("Cancel Attacks", once a creature is
# declared).
prompt-cancel-attacks = Cancel Attacks

# Arena: 0VsYGs88NXA 18:13.0, 5UHzpVvUkfI 22:53.5 ("Cancel Blocks", once a creature is declared).
prompt-cancel-blocks = Cancel Blocks

# Arena: 0VsYGs88NXA 25:33.5 ("Target a creature."); I3Te0m1bBFw 32:12.0, IEXcjBn3BXk 38:17.5
# ("Choose any target.", of a mode that names none). Composed: the `.numbered` forms, which say
# which of the targets it is where the spell asks more than one; iRr-GeSF0lI 1:04:37.5 shows
# "(1 of 2)".
prompt-modal-target =
    .title = Target { $what }.
    .any = Choose any target.
    .numbered = Target { $what }. ({ $pick } of { $total })
    .any-numbered = Choose any target. ({ $pick } of { $total })

# Arena: TbrYIs2juCw 55:26.45 ("Level 2", printed on each option of the Class chooser).
prompt-class-level = Level { $level }

# Arena: QPaMM489gGE 1:02:40 ("Divide Cards Into Piles", over "Drag cards to move them between
# piles. The top pile will be face-down.", with "Done").
# `.revealed` is composed, for two piles that both lie face up.
prompt-separate =
    .title = Divide Cards Into Piles
    .subtitle = Drag cards to move them between piles. The top pile will be face-down.
    .revealed = Drag cards to move them between piles.

# Composed from Arena 2VW6ZzmS8U4 5:38. The ability can limit which permanents are offered.
prompt-separate-permanents = Separate the marked permanents into two piles.

# Composed, as nothing in Arena assigns blockers at random. Asked once for each pile.
prompt-blocker-pile = Choose a pile of creatures to block one attacker at random.

# Arena: QPaMM489gGE 1:01:24 ("Select a pile", over "Choose a pile.", with "Pile 1" and "Pile 2"
# under the two piles and a "Choose" button under each). The first is the face-down pile,
# where one lies face down.
# `.attacker` is composed, for the label of an attacker that only one pile may block.
# `.face-up` is composed, for picking which of two face-down piles to turn face up.
# `.exile` is composed, for two piles of cards that both lie face down.
# Composed for public permanents after 0HK_-CBY1Ko 13:55.5, which names the
# consequence of choosing a pile of cards below the title. $player identifies
# whose permanents were separated when a different player chooses.
prompt-choose-pile =
    .title = Select a pile
    .theirs = Select a pile for { $player }
    .subtitle = Choose a pile.
    .sacrifice = Choose a pile to sacrifice.
    .destroy = Choose a pile to destroy.
    .exile = Choose a pile to exile.
    .attack = Choose which creatures can attack this turn.
    .block = Choose which creatures can block this turn.
    .face-up = Choose a pile to turn face up.
    .attacker = Choose left or right for { $card }.
    .first = Pile 1
    .second = Pile 2
    .confirm = Choose

# Composed from the asking card and the source its instruction names (CR 609.7a).
prompt-source-title = { $card }
prompt-damage-source = Choose a source of damage.
prompt-restricted-source = Choose { $what }.

# Composed: Arena has no sticker sheets or rerolls of chosen dice.
prompt-choose-sheets = Choose up to three sticker sheets.
prompt-reroll-dice = Choose dice to reroll.
prompt-sticker-object = Choose an object to sticker.
prompt-choose-sticker = Choose a sticker.
# The stickers offered: a word for a name, a picture by its place on its sheet, rules text, and a
# power and toughness. The last two say their ticket cost.
prompt-sticker-option =
    .name = “{ $words }”
    .art = Art { $place }
    .ability = { $text } ({ $tickets } { $tickets ->
        [one] ticket
       *[other] tickets
    })
    .size = { $size } ({ $tickets } { $tickets ->
        [one] ticket
       *[other] tickets
    })
# How many tickets the player has, under the question which sticker, and what a sticker may cost where
# it is put on without paying.
prompt-sticker-cap =
    .tickets = You have { $tickets } { $tickets ->
        [one] ticket.
       *[other] tickets.
    }
    .free = Ticket cost { $tickets } or less.
# Goes back from which sticker to which object gets it.
prompt-sticker-back = Back
# On a sticker that is on an object already, after what it says.
prompt-sticker-used = { $sticker } · Used
prompt-name-position = Choose a name.
prompt-keep-stickers = Choose which card keeps the stickers.
# Composed: several permanents each let one spell a turn be cast for another cost, as two copies of
# One with the Multiverse do, and the spell uses up the offer of the one chosen.
prompt-offer-to-use = Choose which permanent to use.
prompt-choose-letter = Choose a letter.
# One letter of the alphabet, A to Z.
prompt-letter-option = { $letter }
