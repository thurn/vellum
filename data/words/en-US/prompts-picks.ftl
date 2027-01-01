### Prompt wording for the picks, looks, discards, "may" questions and the shared fragments.
###
### The rules at the top of prompts.ftl hold here. Each message is one purpose, with an attribute
### for each string it shows: `.title`, `.subtitle`, and where the purpose needs one, `.unnamed`,
### the title or subtitle used when no card filter or name is known to fill `$what` or `$name`.

# Composed: a number as rules text writes it, "one" to "ten", and digits above. Nested by the
# messages that name how many cards a prompt takes.
prompt-number-word =
    { $most ->
        [0] zero
        [1] one
        [2] two
        [3] three
        [4] four
        [5] five
        [6] six
        [7] seven
        [8] eight
        [9] nine
        [10] ten
       *[other] { $most }
    }

# Composed: the card a question is about. `prompt-from-*` says where it lies.
prompt-card = that card
# Composed: a card asked about in a library is its top card, which the player may not have seen,
# so "that card" would refer to nothing they know. These words name the zone, so no
# `prompt-from-*` follows them.
prompt-card-library = the top card of your library
# Composed: as `prompt-card-library`, for a card another player owns.
prompt-card-owners-library = the top card of its owner's library

# Composed: where the card a question is about lies, said of a card not on the battlefield.
# The words begin with a space, which the quoted text keeps. A card on the battlefield has no
# such words, and the caller passes an empty text.
prompt-from-graveyard = { " from your graveyard" }
# Composed: as `prompt-from-graveyard`.
prompt-from-hand = { " from your hand" }
# Composed: as `prompt-from-graveyard`.
prompt-from-exile = { " from your exile" }
# Composed: as `prompt-from-graveyard`.
prompt-from-stack = { " from your stack" }
# Composed: as `prompt-from-graveyard`, for a card another player owns.
prompt-from-owners-graveyard = { " from its owner's graveyard" }
# Composed: as `prompt-from-owners-graveyard`.
prompt-from-owners-hand = { " from its owner's hand" }
# Composed: as `prompt-from-owners-graveyard`. Exile and the stack are shared by all players.
prompt-from-shared-exile = { " from exile" }
# Composed: as `prompt-from-shared-exile`.
prompt-from-shared-stack = { " from the stack" }

# Composed: whose hand, graveyard or library a card is put into: the reader's own card, or
# one another player owns.
prompt-whose-yours = your
# Composed: as `prompt-whose-yours`.
prompt-whose-owners = its owner's

# Arena: 0VsYGs88NXA 18:50.0, 3sEoP_s4DQE 17:48.0 (an arranging browser);
# 4NAmeM3Eoj4 17:31.5 (the card-name catalog).
prompt-done = Done

# Arena: SswBO8aOOgc 42:37.0, pE4XSNi-nZc 34:00.5 ("Decline").
prompt-decline = Decline

# Arena: 3sEoP_s4DQE 17:44.0, 5UHzpVvUkfI 25:00.5 ("Take Action", the button of a "may").
prompt-take-action = Take Action

# Arena: 3SEgIYXJgdQ 44:52.0, tovCPHl-gOM 15:37.0 ("Choose One"... "Decline" keeps the
# target); the title is "Target a creature." (0VsYGs88NXA 25:33.5, 30:48.0). The named title can ask for one permanent
# (UrGalw_f35w 44:59.0, iRr-GeSF0lI 28:50.0) or several targets (3sEoP_s4DQE 28:30.0,
# TbrYIs2juCw 26:58.5, rjPyWNcNT_Y 17:37.5). Earthbend's land reads "Target a land you
# control." (IACoyoys7w8 6:43.5). A player is "Target a player." (0VsYGs88NXA 30:48.0) or
# "Target an opponent." (MnhyzykajXw 45:28.5), a spell "Target a spell." (AhTcvQ-lQQQ 43:56.0)
# and a graveyard card "Target a creature card." (I3Te0m1bBFw 18:03.0). `.unnamed` is
# the title for "any target", which has no noun (K4pLirrqGmg 1:18:00.0, 5gOyVPr9K7s 1:08:32.0,
# I3Te0m1bBFw 32:12.0). `.up-to-one` is a pick that may take no target, over
# "Submit 0" (Arena: FGsR_FGChOU 7:26.5, "Target up to one player."; IHPV6yRaFlk 35:30.0,
# "Target up to one nonland permanent you control."). "Up to that many target
# creatures" names its number in figures as `.title`'s `what` (Arena: SswBO8aOOgc 36:55.5,
# "Target up to 2 creatures.").
prompt-target =
    .title = Target { $what }.
    .unnamed = Choose any target.
    .up-to-one = Target up to one { $what }.

# Composed: from "Choose any target.", for a target that must be another legal one.
prompt-retarget =
    .title = Choose a target.
    .which = Choose a target to change.

# Arena: vh8OpGnYC1U 35:12.0 ("Choose a creature to be your Ring-bearer.", asked as the Ring
# tempts a player who controls one creature too).
prompt-ring-bearer =
    .title = Choose a creature to be your Ring-bearer.

# Arena: gIhJjyoJ0_M 25:26.5, krskVfn2v5Q 16:53.0, 38:51.5 ("Choose One", over "Choose options."); iRr-GeSF0lI 1:04:35.5
# ("Choose 3"); E5Hzcz9AWLk 25:44.5 ("Choose Options", over "Choose options.", Farewell's "Choose
# one or more"). The line under a chooser that takes several is composed from the repeated
# chooser's "You may choose the same option more than once, N options remaining". `.up-to`, over
# the modes of an ability that chooses "up to" a number, is composed: no recording shows one, so
# it takes Arena's heading over a pick of up to that many cards (E5Hzcz9AWLk 4:26.0, "Choose Up To
# One", 24:30.5, "Choose Up To Two"; krskVfn2v5Q 23:44.5, "Choose Up To 4").
prompt-modes =
    .title =
        { $count ->
            [1] Choose One
           *[other] Choose { $count }
        }
    .range = Choose Options
    .up-to =
        { $most ->
            [1] Choose Up To One
            [2] Choose Up To Two
           *[other] Choose Up To { $most }
        }
    .single = Choose options.
    .remaining = { $most } options remaining
    .repeat = You may choose the same option more than once, { $most } options remaining

# Arena: sPb-ekv9d1c 1:12:39 to 1:12:48; yL8aHeztXdY 47:20 to 47:24 (the heading and
# instruction over modes chosen within a budget of pawprints).
prompt-modes-budget = Choose Modes
    .repeat = You may choose the same option more than once.

# Arena: iRr-GeSF0lI 24:13.0, 36:28.5 (the heading and instruction over a spree spell's modes).
prompt-spree =
    .title = Spree
    .subtitle = Choose one or more additional costs

# Arena: 9NBkUDWlVXc 32:15.7, SKdweFR8E9s 1:13:03.3 (the heading and instruction over a tiered
# spell's modes).
prompt-tiered =
    .title = Tiered
    .subtitle = Choose an additional cost.

# Composed: the recordings show no dungeon.
prompt-dungeon =
    .title = Choose a dungeon
# Composed: an option of `prompt-dungeon`, the dungeon's name and how many rooms its venture
# marker passes through to complete it.
prompt-dungeon-option =
    { $name } ({ $count ->
        [one] { $count } room
       *[other] { $count } rooms
    })
# Composed: as `prompt-dungeon-option`, for a dungeon whose paths differ in length.
prompt-dungeon-option-range = { $name } ({ $fewest }–{ $most } rooms)

# Composed: the recordings show no dungeon, so no venture into one of its rooms.
prompt-room =
    .title = Choose a room

# Composed: the recordings show no choice of which kind of counter to remove, as Heartless Act's
# "Remove up to three counters" and Loch Mare's cost ask. Its options are the kinds of counter on
# the permanent, each as `prompt-remove-counter-kind-option` names it, and Done where the removal
# may stop.
prompt-remove-counter-kind =
    .subtitle = Remove a counter.
# Composed: `prompt-remove-counter-kind` for a counter that goes onto another permanent, as Nesting
# Grounds and Goldberry, River-Daughter move one.
prompt-move-counter-kind =
    .subtitle = Move a counter.
# Composed: an option of `prompt-remove-counter-kind`. `$counter` is the counter's name ("+1/+1").
prompt-remove-counter-kind-option = { $counter } counter

# Composed: the recordings show no choice of which kind of counter to put, as Reluctant Role
# Model's "put a flying, lifelink, or +1/+1 counter on it" asks. Each option is the kind's name
# alone.
prompt-add-counter-kind =
    .subtitle = Put a counter.
# Composed: an option of `prompt-add-counter-kind`. `$counter` is the counter's name ("Flying").
prompt-add-counter-kind-option = { $counter }

# Composed: the recordings show no choice between keywords an effect gives, as Manifold Mouse's
# trigger asks. `$keyword` is the keyword as a card prints it ("Double strike").
prompt-choose-keyword-option = { $keyword }

# Arena: 0VsYGs88NXA 40:00.5, 4NAmeM3Eoj4 32:52.0 ("Choose One" over "Click an option below to
# select it.", the options of Lion Sash's two halves and of Arena of Glory's exert cost).
prompt-cost-choice =
    .title = Choose One
    .subtitle = Click an option below to select it.
# Composed: an option of `prompt-cost-choice`, the alternative's cost as Oracle text writes it.
prompt-cost-choice-option = { $cost }
# Composed: an option of the form a creature enters in, "3/3 with flying", from the card's text.
prompt-form-option = { $form }
# Arena: g_Oit-lEcs4 12:05.5, 20:47.5 ("Choose an additional cost.", over the table, with the
# buttons "Pay {2}." and "Behold a Merfolk."), for a spell that asks for one cost or another.
prompt-additional-cost =
    .title = Choose an additional cost.
    .pay = Pay { $cost }.
    .option = { $cost }.

# Arena: yL8aHeztXdY 55:40, fsCskc9PJC4 25:55 (the question of an effect that offers forage, over
# "Decline").
prompt-forage =
    .title = Forage a Food you control or three cards from your graveyard?
# Arena: KjeB9GiU-3c 1:02:17.7 to 1:02:18.4 (Highway Robbery: "Choose One" over "Click an option
# below to select it.", with the buttons "Discard a card", "Sacrifice a land" and "Decline").
# `$cost` is the way to pay as Oracle text writes it. `.pay` is composed, for a way that is mana.
prompt-may-pay-either =
    .title = Choose One
    .subtitle = Click an option below to select it.
    .option = { $cost }
    .pay = Pay { $cost }
# Arena: yL8aHeztXdY 27:09, fsCskc9PJC4 33:15 (the pick that pays a forage cost).
prompt-forage-cost =
    .title = Forage: Exile three cards from your graveyard or sacrifice a Food.
# Arena: yL8aHeztXdY 27:10.3 ("Submit Food", the button once a Food is picked).
prompt-forage-submit = Submit Food
# Arena: fsCskc9PJC4 25:56.5, 33:16.5 (under "Choose 3", the browser of the graveyard that forage
# opens).
prompt-forage-browser = Exile three cards or sacrifice a Food

# Composed: no recording shows a blight. The title is the keyword and its number, as Arena
# titles a fabricate choice (`HZqIS7wFshc` 9:03.5); the pick is the existing single-creature pick.
prompt-blight =
    .title = Blight { $count }

# Arena: g_Oit-lEcs4 12:08.0, 20:49.0 ("Behold a Merfolk."). `$what` is the quality ("a Dragon").
# `.unnamed` is composed. `.exile` follows the printed cost when the same payment exiles the pick.
prompt-behold =
    .title = Behold { $what }.
    .exile = Behold { $what } and exile it.
    .unnamed = Behold a card or permanent.
# Arena: SsXhLYvN2gk 21:09.5, 38:44.5 ("Behold a Dragon?", the question of a cost that may be
# paid). A face camera covers its buttons there, so they are composed as Arena words other
# questions, by their verb and "Decline".
prompt-behold-whether =
    .title = Behold { $what }?
    .yes = Behold

# Composed as Behold above for an additional cost paid only from hand.
prompt-reveal-cost =
    .title = Reveal { $what }?
    .yes = Reveal
    .pick = Reveal { $what }.

# Composed: the cost as Oracle text says it, each pick taking one counter. `$what` is the counters
# and what they come from ("two +1/+1 counters from among artifacts you control").
prompt-remove-counters-among =
    .title = Remove { $what }.
    .unnamed = Remove counters from among permanents you control.

# Composed: the recordings show no learn. Its actions are a modal spell's modes, each cut to half
# the words of the action: reveal a Lesson card, discard a card to draw one, or do nothing.
prompt-learn =
    .title = Learn
    .lesson = Lesson
    .redraw = Discard, draw
    .nothing = Nothing

# Composed: the recordings show no card that takes turns with a pile. `$owner` is
# `hud-notices-opponent`.
prompt-dig-alternate =
    .hand = Put a card into your hand.
    .bottom = Put a card on the bottom of { POSSESSIVE($owner) } library.

# Arena: TxBsHuzGkzQ 32:51.5 to 32:55. The label of the third choice is composed, and so are
# the last two, of a search of the hand, the graveyard and perhaps the library.
prompt-search-zone =
    .subtitle = Select a zone to search.
    .library = Search Your Library
    .graveyard = Search Your Graveyard
    .both = Search Both
    .hand-graveyard = Hand and graveyard
    .all = Hand, graveyard, and library
    .hand = Hand
    .hand-library = Hand and library

# Arena: 5UHzpVvUkfI 25:17.0, 3sEoP_s4DQE 27:04.5 ("Choose One"); I3Te0m1bBFw 29:36.5,
# SN9QFe2kM4Y 27:05.0 ("Choose Two"); 9-iWvWANENU 34:25.7, XYkigNjhINU 29:38.0,
# T83EnnSBzLA 8:58.1 ("Choose 3", "Choose 5").
# `.option` is Arena's heading over the materials of a craft, where all are graveyard cards
# (92KeSu_ByBg 1:12:08).
# `.any-number` is composed: a pick with no most, as "put any number of permanent cards from
# your hand onto the battlefield" asks, in the case of "Choose One".
prompt-choose =
    .title =
        { $most ->
            [1] Choose One
            [2] Choose Two
           *[other] Choose { $most }
        }
    .any-number = Choose Any Number
    .option = Choose Option

# Composed from the Ring-bearer prompt (vh8OpGnYC1U 35:12.0) for a single battlefield pick.
prompt-choose-creature = Choose a creature.

# Composed: amass asks which of several Armies gets the counters.
prompt-choose-army = Choose an Army.

# Arena: RwKoGGUmw2k 32:13.5, bJQDi6NIrZA 31:03.5, 42:14.5, 61:07.5.
# The ability names the eligible exiled cards below Choose One.
prompt-choose-from-exile = Choose { $what }.
# Composed: private pick of any number of cards matching a filter.
prompt-choose-any-number-of = Choose any number of { $what }.

# Composed: the instruction of an effect that returns one of the cards it put into graveyards.
# `$what` is "a creature card".
prompt-choose-return = Return { $what } to the battlefield.
# Composed: as `prompt-choose-return`, for a prompt whose filter is unknown.
prompt-choose-return-unnamed = Return a card to the battlefield.

# Arena: _IBqPx0gcag 20:12.0, 26:31.0 ("(Mockingbird) Select object to copy.").
# Composed: the same instruction when the entering card's name is unavailable.
# `.card` is Composed for a card in a graveyard or in exile, on "Choose a card": `$what` is "a
# creature card".
prompt-enter-as-copy =
    .title = Select object to copy.
    .card = Choose { $what } to copy.

# Composed: no recording shows an Aura entering other than from its own spell. The words follow
# "Choose a creature to be your Ring-bearer." (vh8OpGnYC1U 35:12.0). `$source` is the Aura, and
# `.unnamed` is for one whose name the player may not see.
prompt-enchant =
    .title = Choose what { $source } enchants.
    .unnamed = Choose what to enchant.

# Composed: the recordings show the attachment and no words for its question. `$source` is the
# Equipment, whose text says "attach it to a creature you control".
prompt-attach =
    .title = Attach { $source } to a creature you control.
    .unnamed = Attach it to a creature you control.

# Arena: GMOLhMTuijg 6:26.0 ("Discard up to one card?", with "Decline").
prompt-discard-up-to =
    .title =
        { $most ->
            [1] Discard up to one card?
           *[other] Discard up to { prompt-number-word } cards?
        }

# Arena: 3sEoP_s4DQE 39:01.5 ("Discard a card.", "Discard two cards."), 5UHzpVvUkfI 27:36.5
# ("Discard two cards.", the discard of Seasoned Cryomancer's enters ability). Composed:
# `.instead`, which folds Arena's two screens into one (UrGalw_f35w 21:13.5).
# Arena: bJQDi6NIrZA 23:29.0, 57:20.5 ("(Mox Diamond) Discard a land card?", over Decline and
# Submit 0): `.whether`, the question a card asks as it enters.
# Arena: 3sEoP_s4DQE 35:54.2, IEXcjBn3BXk 45:46.0 ("Discard a card?" over Decline and
# counted Submit): `.whether-unnamed`, whose several cards are composed.
# Arena: _IBqPx0gcag 7:59.5 ("Discard a card. (If you discard a nonland card, put a +1/+1
# counter on the conniving creature.)", over Submit 0): `.connive`, connive's discard.
# Composed: for connive N, use the calculated discard count (WCknTZNbraE 24:09.0)
# and the reminder for each nonland card from connive N.
# Composed: no recruit is recorded. `.recruit`, recruit's discard, puts the reminder of recruit in
# the words of connive's.
# Arena: IEXcjBn3BXk 32:07.5, RwKoGGUmw2k 40:02.0 ("Discard a land card.", the cost of a retrace
# cast): `.named`.
prompt-discard =
    .title =
        { $most ->
            [1] Discard a card.
           *[other] Discard { prompt-number-word } cards.
        }
    .instead = Discard { $what } or { prompt-number-word } cards.
    .named = Discard { $what }.
    .whether = Discard { $what }?
    .whether-unnamed =
        { $most ->
            [1] Discard a card?
           *[other] Discard { prompt-number-word } cards?
        }
    .connive =
        { $most ->
            [1] Discard a card. (If you discard a nonland card, put a +1/+1 counter on the conniving creature.)
           *[other] Discard { $most } cards. (Put a +1/+1 counter on the conniving creature for each nonland card discarded this way.)
        }
    .recruit = Discard a card. (If you discard a nonland card, create a 1/1 white Human Soldier creature token.)

# Composed: no cleanup discard is recorded. Arena uses figures for calculated counts
# (WCknTZNbraE 24:09.0 "Discard 2 cards.", sMpAJ0HKDdg 36:38.5 "Discard 3 cards."). One card is
# Arena's "Discard a card." (3sEoP_s4DQE 39:01.5).
prompt-cleanup =
    .title =
        { $most ->
            [1] Discard a card.
           *[other] Discard { $most } cards.
        }

# Arena: 0VsYGs88NXA 54:21.5, MnhyzykajXw 32:10.0 ("Return 1 Card", over "Drag 1 card to the
# bottom of your library."). Composed: "Return 3 Cards".
prompt-put-on-bottom =
    .title =
        { $most ->
            [1] Return 1 Card
           *[other] Return { $most } Cards
        }

# Arena: krskVfn2v5Q 27:53.0, the one time the recordings show it.
prompt-legend-rule =
    .title = Choose the legendary permanent that you wish to keep. All others will go to their owner's graveyard.

# Composed: the recordings show no player with two Jace tokens.
prompt-empower-jace = Choose a Jace token to empower

# Composed: Arena orders permanents that enter together itself.
prompt-enter-order =
    .title = Choose which enters first.

# Composed: each pick goes under the cards left, so the first is the bottom card.
prompt-pile-order =
    .title = Choose the bottom card.

# Composed: each copy goes on the stack over the one before, so the last resolves first.
prompt-copy-order =
    .title = Choose which to copy next.

# Composed: Arena has no card with dredge.
prompt-replace =
    .title = Choose an effect to apply.

# Arena: 6aai5sMxV1o 4:29.6, G-0349Izc0U 1:18.0 ("Choose One" over "Return a non-Avatar
# creature card or a planeswalker card to your hand?"). `.unnamed` is composed.
prompt-look-graveyard =
    .title = Choose One
    .subtitle = Return { $what } to your hand?
    .unnamed = Return a card to your hand?

# Arena: FGsR_FGChOU 37:08.0 ("Choose One" over "Put a permanent card into your hand?"), a look
# at revealed cards; yvNZVakbnrQ 26:06.0, 34:29.0 ("Choose One" over "Reveal a noncreature,
# nonland card?", `.reveal`), a private look whose card taken is revealed. E5Hzcz9AWLk 24:30.5
# ("Choose Up To Two" over "Put up to two of them into your hand."), a look that may take two.
prompt-look-reveal =
    .title =
        { $most ->
            [1] Choose One
            [2] Choose Up To Two
           *[other] Choose Up To { $most }
        }
    .subtitle = Put { $what } into your hand?
    .reveal = Reveal { $what }?

# Arena: 3SEgIYXJgdQ 6:33.0, 8:39.0 ("Choose a nonland card."); WCknTZNbraE 26:03.5,
# 46:59.5 ("Choose a noncreature, nonland card."). Both appear under "Choose One" on an
# opponent's hand.
prompt-choose-from-hand = Choose { $what }.

# Arena: 5UHzpVvUkfI 25:17.0, IHPV6yRaFlk 28:19.5 ("Choose One"), a look that sends its cards
# nowhere.
prompt-look-none =
    .title = Choose One

# Arena: SN9QFe2kM4Y 54:07.5 ("Put one of them into your hand."), 27:05.0 and
# y1U1ASq94mY 18:59.0 ("Put two of them into your hand."). Composed: the question form
# `.whether` and the forms that name what the decision's filter describes, `.named` and
# `.named-whether`.
prompt-look-hand =
    .title = Put { prompt-number-word } of them into your hand.
    .whether = Put { prompt-number-word } of them into your hand?
    .named = Put { $what } into your hand.
    .named-whether = Put { $what } into your hand?

# Arena: 3sEoP_s4DQE 1:03:15.5, jD7VqaT8VC8 37:36.5 ("Exile one of them."); qF4GF-vfc8Y 30:13.0,
# 3SEgIYXJgdQ 15:20.8 ("Exile a nonland card?", `.named-whether`). Composed: the others.
prompt-look-exile =
    .title = Exile { prompt-number-word } of them.
    .whether = Exile { prompt-number-word } of them?
    .named = Exile { $what }.
    .named-whether = Exile { $what }?
    .face-down =
        { $most ->
            [1] Exile a card face down.
           *[other] Exile { prompt-number-word } cards face down.
        }

# Composed: Arena's "Put one of them into your library." (qF4GF-vfc8Y 40:12.5) names no end,
# and a look that sends one card to each end would ask the same sentence twice.
prompt-look-top =
    .title = Put { prompt-number-word } of them on top of your library.
    .whether = Put { prompt-number-word } of them on top of your library?
    .named = Put { $what } on top of your library.
    .named-whether = Put { $what } on top of your library?

# Composed: as `prompt-look-top`.
prompt-look-bottom =
    .title = Put { prompt-number-word } of them on the bottom of your library.
    .whether = Put { prompt-number-word } of them on the bottom of your library?
    .named = Put { $what } on the bottom of your library.
    .named-whether = Put { $what } on the bottom of your library?

# Composed: Arena has no look that sends cards to the graveyard.
prompt-look-graveyard-to =
    .title = Put { prompt-number-word } of them into your graveyard.
    .whether = Put { prompt-number-word } of them into your graveyard?
    .named = Put { $what } into your graveyard.
    .named-whether = Put { $what } into your graveyard?

# Arena: sybcO8S7x6A 26:33.5, nBj2ikeYCtk 17:02.5 ("Put an artifact, creature, enchantment, or
# land card onto the battlefield?", `.named-whether`). nBj2ikeYCtk 0:06.5, 4:02.5 and 20:18.0
# show "Choose Up To Two" over the instruction without "from among them". Composed: the others.
prompt-look-battlefield =
    .heading =
        { $most ->
            [2] Choose Up To Two
           *[other] Choose Up To { $most }
        }
    .up-to = Put up to { prompt-number-word } { $what } onto the battlefield.
    .up-to-unnamed = Put up to { prompt-number-word } of them onto the battlefield.
    .any = Put any number of { $what } onto the battlefield.
    .any-unnamed = Put any number of them onto the battlefield.
    .title = Put { prompt-number-word } of them onto the battlefield.
    .whether = Put { prompt-number-word } of them onto the battlefield?
    .named = Put { $what } onto the battlefield.
    .named-whether = Put { $what } onto the battlefield?
    .cloak = Cloak { prompt-number-word } of them.
    .manifest = Manifest { prompt-number-word } of them.

# Arena: krskVfn2v5Q 23:44.5, AhTcvQ-lQQQ 12:51.5 ("Choose Up To 4" over "Choose up to one card
# of each type.", with "Decline").
prompt-take-by-type =
    .title = Choose Up To { $most }
    .subtitle = Choose up to one card of each type.

# Arena: SswBO8aOOgc 42:37.0, pE4XSNi-nZc 34:00.5 ("Search for an artifact card with mana value
# 1 or less."); 0VsYGs88NXA 26:43.0, TbrYIs2juCw 33:40.5 ("Search for a card.", `.unnamed`).
# s8bAMcK1U9c 6:48.0 (Prismatic Vista) and 9-iWvWANENU 6:41.0 (Flooded Strand) show
# "Choose Up To One" over the instruction headed by the source's name. Decline is available
# before picking, as in AhTcvQ-lQQQ 12:31.5 and 2VW6ZzmS8U4 9:38.5.
# 1y3mXeCC8tw 17:47.0 and 3SEgIYXJgdQ 29:19.0 show "Choose Up To One" over
# "(Marsh Flats) Search for a Plains or Swamp card." 4NAmeM3Eoj4 4:14.0 shows the same
# heading over "(Scalding Tarn) Search for an Island or Mountain card." Both offer Decline.
# Vellum leaves out the "(Source)" prefix (UI Conventions 14).
# Composed: `.several` and `.up-to-several`, a search for several cards, which says how many
# with the cards in the plural. `.up-to-*` is a search that may find fewer.
prompt-search =
    .title = Search for { $what }.
    .unnamed = Search for a card.
    .up-to-one = Choose Up To One
    .several = Search for { prompt-number-word } { $what }.
    .several-unnamed = Search for { prompt-number-word } cards.
    .up-to-several = Search for up to { prompt-number-word } { $what }.
    .up-to-several-unnamed = Search for up to { prompt-number-word } cards.

# Arena: tovCPHl-gOM 40:24.0 ("Exile" over one fan of the cards searched, with "Done" alone:
# Surgical Extraction's search of a graveyard, a hand and a library).
prompt-search-exile =
    .title = Exile

# Arena: gIhJjyoJ0_M 20:07.0, iRr-GeSF0lI 25:17.5, yvNZVakbnrQ 21:53.5 ("Untap up to two
# lands."). The askers untap lands. The singular is composed.
prompt-untap =
    .title =
        { $most ->
            [1] Untap up to one land.
           *[other] Untap up to { prompt-number-word } lands.
        }

# Composed: from "Untap up to two lands." (gIhJjyoJ0_M 20:07.0), over the tapped permanents
# the active player may choose not to untap in their untap step, answered by "Submit" and the
# number picked.
prompt-keep-tapped =
    .title = Keep permanents tapped.

# Composed: as "Exile one of them." is said of cards looked at. Only an opponent's manifest
# dread is in the recordings (pE4XSNi-nZc 28:43.5).
prompt-manifest-dread =
    .title = Manifest one of them.

# Arena: sybcO8S7x6A 3:46.5, NTZ5XGRUVmg 2:20.5 ("Return an Island you control to its owner's
# hand."). Composed: the plural title and both unnamed titles.
prompt-return-to-hand-cost =
    .title =
        { $most ->
            [1] Return { $what } you control to its owner's hand.
           *[other] Return { $what } you control to their owners' hands.
        }
    .unnamed =
        { $most ->
            [1] Return a permanent you control to its owner's hand.
           *[other] Return { prompt-number-word } permanents you control to their owners' hands.
        }

# Arena: TbrYIs2juCw 54:31.5 ("Select an artifact to sacrifice.", the choice of emerge's
# cost: `.emerge`, which names the creature CR 702.119c's cost takes). Arena: IT6nwh6HtYk 14:59.5
# ("Sacrifice a nontoken creature."); FGsR_FGChOU 39:33.0
# ("Sacrifice 6 permanents." for annihilator 6, a digit, not a word). Composed: the single
# permanent. Arena: XYkigNjhINU 33:11.0 ("Sacrifice a creature?" over Decline and Submit 0,
# Grist's "you may sacrifice a creature"): `.whether`; also kQSea5k5YQs 9:56.0 ("Sacrifice two
# permanents?" over Decline and Submit 0, a ward sacrifice paid). `.whether-unnamed` is composed.
# Composed from `.whether`: `.up-to-one`, exploit's pick of at most one creature, and
# `.any-number`, devour's picks, each ended by Submit 0. `$kind` is the card type the prompt's
# count names: 1 for creatures, 2 for artifacts, 3 for nonland permanents (a sacrifice for a
# lower cost), 0 for any other.
prompt-sacrifice =
    .title = Sacrifice { $what }.
    .unnamed =
        { $most ->
            [1] Sacrifice a permanent.
           *[other] Sacrifice { $most } permanents.
        }
    .whether = Sacrifice { $what }?
    .whether-unnamed = Sacrifice a permanent?
    .emerge = Select a creature to sacrifice.
    .up-to-one =
        { $kind ->
            [1] Sacrifice a creature?
            [2] Sacrifice an artifact?
           *[other] Sacrifice a permanent?
        }
    .any-number =
        { $kind ->
            [1] Sacrifice any number of creatures
            [2] Sacrifice any number of artifacts
            [3] Sacrifice any number of nonland permanents
           *[other] Sacrifice any number of permanents
        }

# Composed: from `prompt-sacrifice`, a choice of any number of permanents, ended by "Submit" and the
# number picked, Submit 0 included. `$what` names them in the plural ("other creatures", "Equipment",
# "Sagas") and `$kind` a counter ("lore"). `.exile` and `.tap` are what a spell's caster gives up for
# a lower cost, or taps as an additional cost: "white cards from your hand", "untapped creatures you control".
prompt-any-number =
    .sacrifice = Sacrifice any number of { $what }.
    .exile = Exile any number of { $what }.
    .tap = Tap any number of { $what }.
    .attach = Attach any number of { $what }.
    .discard = Discard any number of { $what }.
    .discard-unnamed = Discard any number of cards.
    .counter = Remove a { $kind } counter from any number of { $what }.
    .all-counters = Remove all counters from any number of { $what }.
    .all-counters-unnamed = Remove all counters from any number of permanents.

# Arena: yL8aHeztXdY 16:34.0 to 16:40.0 (Rottenmouth Viper with one counter): the line over the
# table and the one button that declines, `.lose`, which gives the life all the picks not made
# cost. More than one pick is composed, as is `.no-life`, for a decline that costs no life.
prompt-sacrifice-or-discard =
    .title =
        { $most ->
            [1] Choose up to 1 nonland permanent to sacrifice or card to discard. You will lose { $count } life if nothing is selected.
           *[other] Choose up to { $most } nonland permanents to sacrifice or cards to discard. You will lose { $count } life for each not selected.
        }
    .lose = Lose { $total } Life
    .no-life =
        { $most ->
            [1] Choose up to 1 nonland permanent to sacrifice or card to discard.
           *[other] Choose up to { $most } nonland permanents to sacrifice or cards to discard.
        }

# Composed: from the sacrifice-or-discard line above, for a discard that takes several cards
# (the rest of them are asked for after the first).
prompt-sacrifice-or-discard-several =
    .title = Choose a permanent to sacrifice or { $cards } cards to discard. You will lose { $count } life if nothing is selected.

# Composed: from the heading of a sorting tray, which names the action ("Surveil",
# iRr-GeSF0lI 1:01:36.5), over the players and permanents a proliferate may choose, answered by
# "Submit" and the number picked or by Submit 0.
prompt-proliferate =
    .title = Proliferate
    .subtitle = Choose players and permanents

# Composed: as proliferate's prompt above, over the permanents and suspended cards with a time
# counter. "Choose One" then asks of each one picked whether to put a time counter or remove one.
prompt-time-travel =
    .title = Time travel
    .subtitle = Choose permanents and suspended cards

# Composed: from battlefield picks. The player confirms one permanent for each available type.
prompt-keep-by-type =
    .title = Choose { $what } to keep.
    .artifact = an artifact
    .battle = a battle
    .creature = a creature
    .enchantment = an enchantment
    .kindred = a kindred permanent
    .land = a land
    .planeswalker = a planeswalker
    .permanent = a permanent
    .or = { $left } or { $right }

# Arena: TbrYIs2juCw 32:00.5, 9-iWvWANENU 38:08.5, EyXrltZ1IBE 14:06.5 ("Exile a blue card.");
# 9-iWvWANENU 34:25.7 ("Exile three cards."); Jid9FrYiQSs 23:28.0, 29:17.5 ("(Gemstone Caverns)
# Exile a card.", a choice from the chooser's hand). Composed: the single card of a graveyard, and
# `.whether`, champion's question over the permanents it may exile, modelled on exploit's
# "Sacrifice a creature?". Decline sacrifices the permanent that champions, as its text says.
prompt-exile-cost =
    .title = Exile { $what }.
    .unnamed = Exile a card.
    .many = Exile { prompt-number-word } cards.
    .whether = Exile { $what }?

# Arena: T83EnnSBzLA 8:58.1, XYkigNjhINU 29:38.0 ("Exile five other cards.", "Exile three other
# cards."). Composed: one other card.
prompt-exile-other-cost =
    .title =
        { $most ->
            [1] Exile another card.
           *[other] Exile { prompt-number-word } other cards.
        }

# Composed: the cards opponents own in exile that a cost puts into their owners' graveyards, as
# Processor Assault's does. No recording shows a card with such a cost. `.linked` is a cost of one
# card among those that the permanent named `$what` exiled, as Void Maw's is.
prompt-process =
    .title =
        { $most ->
            [1] Put a card an opponent owns from exile into that player’s graveyard.
           *[other] Put { prompt-number-word } cards your opponents own from exile into their owners’ graveyards.
        }
    .linked = Put a card exiled with { $what } into its owner’s graveyard.

# Composed: a graveyard cost that asks for card types among the cards exiled, as Nethergoyf's
# escape does; no recording shows it, and Uro's escape (`krskVfn2v5Q 40:37`) is the nearest.
# `.title` is the prompt's heading, `.progress` the types the cards picked have so far over the
# types the cost asks for, written as the inspector's "Delirium 3/4" is.
prompt-exile-card-types =
    .title = Choose Cards
    .progress = Card types { $have }/{ $need }

# Arena: VBLoMG5n7uQ 46:49 ("Exile any number of cards with total mana value 3 or greater." over
# the cards of the graveyard, with "Submit 4", the total mana value picked, and Cancel). Arena's
# heading is "Choose Option"; this is the heading of Vellum's other graveyard costs.
prompt-collect-evidence =
    .title = Choose Cards
    .subtitle = Exile any number of cards with total mana value { $need } or greater.
    .submit = Submit { $total }

# Arena: SN9QFe2kM4Y 29:52.0, yvNZVakbnrQ 22:50.5 ("Order Cards" over "Drag cards to order them
# on the bottom of your library."); XQi0k3X_Zu0 5:48.0, AhTcvQ-lQQQ 1:12.5 (`.top`).
prompt-arrange =
    .title = Order Cards
    .bottom = Drag cards to order them on the bottom of your library.
    .top = Drag cards to order them on top of your library.

# Composed: Arena asks a "may" in its card's words. Where Vellum has no question for the effect,
# the title is the asker's name (`$source`); with none known, `.unnamed`.
prompt-may =
    .title = { $source }
    .unnamed = Take Action?

# Composed: the recordings have no cumulative upkeep. A cost that is an action is asked in the
# card's words, over Decline and Take Action. `$action` is that action, and `$count` is how many
# age counters it is taken for.
prompt-may-upkeep-action =
    .title =
        { $count ->
            [one] { $action }?
           *[other] { $action }, { $count } times?
        }

# Composed: the recordings show no optional sacrifice of several permanents. `$count` is how many,
# all of them or none, with Decline.
prompt-may-sacrifice =
    .title =
        { $count ->
            [one] Sacrifice { $count } permanent?
           *[other] Sacrifice { $count } permanents?
        }
    .pay = Pay { $cost } and sacrifice a permanent?

# Composed: the recordings show no sacrifice of creatures by total power. The words are the
# instruction's, and Submit counts the selected creatures' total power as a crew payment's does
# (RwKoGGUmw2k 23:09.0), over Decline.
prompt-sacrifice-by-power = Sacrifice any number of creatures with total power { $count } or greater?

# Composed: a card looked at that may go onto the battlefield instead of into the hand, over
# Decline and Take Action. `$card` is the card.
prompt-may-put-onto-battlefield =
    .title = Put { $card } onto the battlefield?

# Composed: a card found and revealed whose finder chooses where it goes, over the buttons "Hand"
# and "Graveyard" (`prompt-pile-hand`, `prompt-pile-graveyard`). `$card` is the card.
prompt-hand-or-graveyard = Put { $card } into your hand or graveyard?

# Arena: 9NBkUDWlVXc 41:48.75 asks about the attacking permanent over Transform and Decline.
prompt-may-transform =
    .title = Transform { $card }?
    .unnamed = Transform?
    .yes = Transform

# Composed: no recording shows a card that exiles drafted cards before the game (Arcane Savant).
prompt-may-exile-drafted =
    .title = Reveal { $card } and exile cards you drafted?
    .unnamed = Reveal it and exile cards you drafted?

# Composed from the transform question. A voluntary conversion uses Take Action and Decline.
prompt-may-convert =
    .title = Convert { $card }?
    .unnamed = Convert?

# Composed: from `prompt-pay-cost` and `prompt-exile-cost`, mana paid and cards exiled from a
# graveyard as one cost, over "Pay" and Decline. `$source` is the permanent it transforms.
# `.alone` is a cost of the cards and no mana, over Take Action and Decline.
prompt-may-pay-exile =
    .alone =
        { $most ->
            [1] Exile a card?
           *[other] Exile { prompt-number-word } cards?
        }
    .title =
        { $most ->
            [1] Pay { $cost } and exile a card?
           *[other] Pay { $cost } and exile { prompt-number-word } cards?
        }
    .transform =
        { $most ->
            [1] Pay { $cost } and exile a card to transform { $source }?
           *[other] Pay { $cost } and exile { prompt-number-word } cards to transform { $source }?
        }
    .yes = Pay

# Composed: as `prompt-may-pay-exile`, for cards discarded with the mana ("You may pay {1} and
# discard a card"). `.alone` is a discard and no mana ("Any player may discard three cards"), and
# `.hand` is the discard of a hand with no cards in it, as Perplex may still ask for.
prompt-may-pay-discard =
    .hand = Discard your hand?
    .alone =
        { $most ->
            [1] Discard a card?
           *[other] Discard { prompt-number-word } cards?
        }
    .title =
        { $most ->
            [1] Pay { $cost } and discard a card?
           *[other] Pay { $cost } and discard { prompt-number-word } cards?
        }

# Arena: I3Te0m1bBFw 17:50.8 ("Create a Treasure token?", over Decline and Take Action).
prompt-may-create-tokens =
    .title = Create { $what }?

# Composed: as `prompt-may-create-tokens`, since no recording shows tokens replaced by copies of a
# permanent. `$source` is the permanent copied.
prompt-may-copy-tokens =
    .title = Create copies of { $source } instead?
    .yes = Create Copies

# Arena: fCpA9w_6hI0 3:40.5 (Arena's "(Arcbound Ravager) Put +1/+1 counters on target creature?", over
# Decline and Take Action): the "may" of modular's dies trigger.
prompt-may-modular =
    .title = Put +1/+1 counters on target creature?

# Composed: as `prompt-may-modular`, for counters an ability puts on its own permanent. `$what`
# is the counters with their number ("a +1/+1 counter", "two charge counters").
prompt-may-put-counters =
    .title = Put { $what } on it?
    .unnamed = Put counters on it?

# Composed like the fight question. The raid recordings show no optional return.
prompt-may-return-permanent =
    .title = Return { $card } to its owner's hand?
    .unnamed = Return that permanent to its owner's hand?

# Composed: as `prompt-may-shuffle`, for a copy of the spell whose cast triggered the ability.
prompt-may-copy-spell =
    .title = Copy that spell?

# Composed: no recording shows myriad. As `prompt-may-shuffle`, for a token copy of the attacking
# creature. `.attacking` is the line below the title, asked once for each opponent it could attack,
# and `$player` is `hud-shortcut-seat`.
prompt-may-copy-itself =
    .title = Create a token copy?
    .attacking = Attacking { $player }

# Composed: Arena has no ante. As `prompt-may-shuffle`, for a "may ante the top card".
prompt-may-ante =
    .title = Ante the top card of your library?

# Composed: from Stromgald Spy's own words. As `prompt-may-shuffle`, for a "may have defending
# player play with their hand revealed".
prompt-may-reveal-defenders-hand =
    .title = Have defending player play with their hand revealed?

# Composed: no recording shows ripple. As `prompt-may-shuffle`, for a "may reveal the top four
# cards of your library". `$most` is how many, always two or more.
prompt-may-reveal-top =
    .title = Reveal the top { prompt-number-word } cards?

# Arena: AhTcvQ-lQQQ 2:04.0 ("Shuffle?").
prompt-may-shuffle =
    .title = Shuffle?

# Composed: as `prompt-may-shuffle`. No recording shows a vote. It is asked only where another player
# chooses how this one votes.
prompt-may-vote-again =
    .title = Vote again?

# Composed: no recording shows a vote. The line below the title where a player chooses how another
# one votes. `$player` is the seat's display name.
prompt-vote-of =
    .opponent = Your opponent's vote
    .player = { POSSESSIVE($player) } vote

# Arena: UrGalw_f35w 57:17.0, XYkigNjhINU 1:17:11.0 ("Draw a card?").
# Composed: the title for several cards, as "you may draw that many cards" asks. `$count` is
# how many.
prompt-may-draw =
    .title =
        { $count ->
            [1] Draw a card?
           *[other] Draw { $count } cards?
        }

# Composed: as `prompt-may-draw`. No recording shows an exchange of life totals. `$yours` and
# `$theirs` are the two totals before the exchange.
prompt-may-exchange-life =
    .title = Exchange life totals with your opponent?
    .subtitle = You: { $yours }, opponent: { $theirs }

# Arena: kvVLJ_cS_KE 1:56.0 ("Have Kraul Harpooner fight that creature?", buttons "Take Action" and "Decline").
# Composed: the unnamed form. `$card` is the deciding player's creature.
prompt-may-fight =
    .title = Have { $card } fight that creature?
    .unnamed = Have your creature fight that creature?

# Composed: as `prompt-may-fight`. No recording shows an optional damage question. `$source`
# is the asker, `$card` the permanent it would damage and `$count` how much damage.
prompt-may-damage =
    .title = Have { $source } deal { $count } damage to { $card }?
    .unnamed = Deal { $count } damage to that permanent?

# Composed: as `prompt-may-damage`. No recording shows an optional prevention. `$count` is how
# much of the damage is prevented, `$player` is `hud-shortcut-seat` for one of several opponents,
# and `.source` is the line below the title, where `$source` would deal the damage.
prompt-may-prevent =
    .you = Prevent { $count } damage to you?
    .opponent = Prevent { $count } damage to your opponent?
    .player = Prevent { $count } damage to { $player }?
    .source = From { $source }

# Composed: as `prompt-may-prevent`. No recording shows a player who may be dealt a creature's
# damage. `$count` is all the damage the creature would be dealt, and `.instead` is the line below
# the title.
prompt-may-take-damage =
    .title = Take { $count } damage?
    .instead = Instead of { $creature }

# Composed: no recording shows a shield of an amount that can't prevent all of the damage dealt at
# one time. A number is set for each source of the damage, or for each permanent and player that one
# source would damage. `$count` is that damage. The last one gets what is left without a question.
prompt-damage-share =
    .from = Prevent how much of the { $count } damage from { $what }?
    .to = Prevent how much of the { $count } damage to { $what }?
    .you = Prevent how much of the { $count } damage to you?
    .unnamed = Prevent how much of { $count } damage?

# Composed: as `prompt-damage-share`, for an effect that deals the damage to something else.
prompt-redirect-share =
    .from = Redirect how much of the { $count } damage from { $what }?
    .to = Redirect how much of the { $count } damage to { $what }?
    .you = Redirect how much of the { $count } damage to you?
    .unnamed = Redirect how much of { $count } damage?

# Arena: MnhyzykajXw 28:13.5, I3Te0m1bBFw 19:13.0 ("Search your library for a basic land
# card?"). Composed: `.unnamed`.
# gh2t8ZP9wXM 29:28.5 ("(Boseiju, Who Endures) Search your library for a land card with a
# basic land type?"); Vellum leaves out the prefix, so the words are `.title`.
prompt-may-search =
    .title = Search your library for { $what }?
    .unnamed = Search your library?

# LnC4VDdzG6E 50:06.0 asks about a single card the player has just seen.
prompt-reveal-first-draw =
    .title = Reveal that card?

# Composed: no recording shows a card revealed for miracle.
prompt-miracle =
    .title = Reveal for miracle?

# Composed: no recording shows a creature that may assign its combat damage as though it
# weren't blocked. Arena answers "Untap Xander's Lounge?" with Take Action and Decline
# (qF4GF-vfc8Y 1:06:28.5).
prompt-assign-as-unblocked =
    .title = Assign damage as though unblocked?

# Composed: as the question above. No recording shows a creature whose combat damage may be
# divided among the defending player and creatures.
prompt-assign-divided =
    .title = Divide combat damage?

# Composed: no recording shows a creature that may assign its combat damage to a creature
# instead of the player it attacks.
prompt-assign-to-defender =
    .title = Assign damage to a creature?

# Composed: modelled on proliferate's prompt above, because no recording shows a card spliced.
# Each pick reveals a card from the hand, and Done casts the spell with those picked or none.
prompt-splice =
    .title = Splice
    .subtitle = Choose cards to splice

# Composed: no recording shows amplify. Built as splice's pick of hand cards is, titled with the
# keyword and its number. `$count` is N.
prompt-amplify =
    .title = Amplify { $count }
    .subtitle = Choose cards to reveal

# Arena: 5kkWu5BExSs 35:22, picking in hand over Submit 0. The effect names the cards.
prompt-reveal-any = Reveal any number of { $what } in your hand.

# Composed: no recording shows a mana ability that reveals cards. Built as amplify's pick of hand
# cards is, titled with what to do.
prompt-reveal-for-mana =
    .title = Choose cards to reveal

# Composed: no recording shows soulbond. Modelled on exploit's "Sacrifice a creature?" over the
# creatures the soulbond creature may pair with, answered by one of them or by Decline.
prompt-pair =
    .title = Pair with a creature?

# Arena: 3sEoP_s4DQE 26:19.0, 42:17.5, 5UHzpVvUkfI 26:53.5: clicking an exert creature in
# "Choose attackers." offers "Attack" and "Exert" with Cancel. `$card` is the attacker's name.
prompt-exert =
    .title = Choose attackers.
    .yes = Exert
    .no = Attack

# Composed: enlist's optional tap cost as a creature attacks.
prompt-enlist =
    .title = Choose a creature to enlist.

# Arena: woCWwYZ7hcs 16:47.5, 28:27.5 (a commander died or was exiled: "Move your commander to
# the command zone?" over Take Action and Decline); LnC4VDdzG6E 49:07.0 (a library tuck: "Put
# Sheoldred, the Apocalypse in the command zone or in your library?" over Library and Command)
# and 49:39.5 (a bounce: "... or in your hand?" over Hand and Command). `$card` is the
# commander's name.
prompt-command-zone =
    .title = Move your commander to the command zone?
    .hand = Put { $card } in the command zone or in your hand?
    .hand-unnamed = Put your commander in the command zone or in your hand?
    .library = Put { $card } in the command zone or in your library?
    .library-unnamed = Put your commander in the command zone or in your library?
    .yes = Command
    .no-hand = Hand
    .no-library = Library

# Arena: 3sEoP_s4DQE 17:44.0, 5UHzpVvUkfI 25:00.5 ("Exile that card from your graveyard?").
# Composed: the other places. `$card` is `prompt-card` or `prompt-card-*`, `$from` is
# `prompt-from-*` or empty, and `$whose` is `prompt-whose-*`.
prompt-move =
    .exile = Exile { $card }{ $from }?
    .hand = Put { $card } into { $whose } hand{ $from }?
    .graveyard = Put { $card } into { $whose } graveyard{ $from }?
    .battlefield = Put { $card } onto the battlefield{ $from }?
    .top = Put { $card } on top of { $whose } library{ $from }?
    .bottom = Put { $card } on the bottom of { $whose } library{ $from }?
    .none = Move { $card }{ $from }?

# Arena: vPdoSA5H5xU 19:31.0 ("Are You Sure?" over "Do you want to target Nadu, Winged Wisdom with
# this ability?", answered "Yes" or "No"; the one time the recordings show it). Composed: `.title`
# stops at the name, because the record does not say whether a spell or an ability asks.
# `.unnamed` is used where the target has no name the viewer knows. UI Conventions, exception 7.
prompt-own-target =
    .title = Do you want to target { $name }?
    .unnamed = Are You Sure?
    .yes = Yes
    .no = No

# Arena: kQSea5k5YQs 9:41.5 and 9:52.0 ("Are You Sure?" over "This target has Ward. Your spell will
# be countered unless you pay the Ward cost.", answered "Yes" or "No", as Ulamog, the Defiler is
# chosen as Sink into Stupor's target). Arena says "spell" for an ability's target too.
prompt-ward-warning =
    .title = Are You Sure?
    .subtitle = This target has Ward. Your spell will be countered unless you pay the Ward cost.

# Arena: jD7VqaT8VC8 17:54.5, SN9QFe2kM4Y 26:54.0 ("Target a spell.", Arena's browser of the stack
# with nothing picked, `.unnamed`). Composed: `.title`, the spell picked while it waits to be
# confirmed.
prompt-aimed =
    .title = Target { $name }
    .unnamed = Target a spell.

# Arena: 3SEgIYXJgdQ 44:52.0, tovCPHl-gOM 15:37.0 ("Target a player.", a spell copy's player target).
prompt-retarget-player = Target a player.

# Arena: 0VsYGs88NXA 55:32.0 ("X = 0" under the button "Pay"): the value set.
prompt-x-value = X = { $n }

# Arena: IHPV6yRaFlk 35:30.0, gIhJjyoJ0_M 20:07.0 ("Submit 0", the button of a pick that may take
# nothing: "Target up to one nonland permanent you control.", "Untap up to two lands.").
prompt-submit-none = Submit 0

# Arena: WQiYBv23buw 35:54.3, 2VW6ZzmS8U4 6:13.7 ("Choose One" over "Target a creature card." with
# Reanimate, "Target a land card." with Deathrite Shaman): targeting across graveyards.
# `.aura` is an Aura's instruction (Arena: WQiYBv23buw 32:31.5, "Target ... in a graveyard.").
prompt-graveyard-target =
    .title = Choose One
    .subtitle = Target { $what }.
    .aura = Target { $what } in a graveyard.

# Arena: XQi0k3X_Zu0 4:39.0, XQi0k3X_Zu0 5:40.0 ("Your Library" and "Your Graveyard", the tabs of
# Doomsday's search); WQiYBv23buw 35:54.5, 2VW6ZzmS8U4 6:14.0 ("Your Graveyard", "Opponent
# Graveyard" across graveyards).
prompt-zone-tab =
    .your-library = Your Library
    .your-graveyard = Your Graveyard
    .opponent-graveyard = Opponent Graveyard

# Composed: Arena has no ante. The label over each player's anted cards in the tray of a target
# among them. `$owner` is `hud-notices-opponent`, or `hud-shortcut-seat` for a later opponent.
prompt-ante-owner =
    .yours = Your Ante
    .theirs = { POSSESSIVE($owner) } Ante

# Composed: the label over each opponent's exiled cards in the tray of a choice among the cards of
# several opponents. `$owner` is as in `prompt-ante-owner`.
prompt-exile-owner = { POSSESSIVE($owner) } Exile

# Composed: the tab of a zone in a choice of cards from several zones, where `$count` of the
# zone's cards are picked, so the player can see picks in a zone not shown (UI Conventions,
# exception 13).
prompt-zone-tab-picked =
    .your-library = Your Library ({ $count })
    .your-graveyard = Your Graveyard ({ $count })
    .opponent-graveyard = Opponent Graveyard ({ $count })

# Arena: XQi0k3X_Zu0 4:39.0, XQi0k3X_Zu0 5:40.0 ("Choose Cards" over "Click a zone name on the left
# to view that zone. Choose a card by clicking it.", answered by "Done" with no count). Composed:
# `.counted` is "Done" with the cards picked in every zone (`$count`) over how many the choice
# takes (`$most`), written as the inspector's "Delirium 3/4" is (UI Conventions, exception 13).
# Views saved before the count say `.confirm`.
prompt-zones-browser =
    .title = Choose Cards
    .subtitle = Click a zone name on the left to view that zone. Choose a card by clicking it.
    .confirm = Done
    .counted = Done { $count }/{ $most }

# Composed: from the power instruction on pE4XSNi-nZc 28:21.5. Submit is `prompt-submit-total`.
prompt-keep-power = Choose creatures to keep with total power { $limit } or less.

# Composed: for a choice of up to a number of permanents to keep. Submit is `prompt-submit-total`.
prompt-keep-up-to = Choose up to { $count } permanents to keep.

# Composed: for a choice of exactly a number of permanents to keep. Submit is
# `prompt-submit-total`.
prompt-keep-exactly = Choose { $count } permanents to keep.

# Composed: for a search with two different kinds or different names.
prompt-search-pair = Search for { $first } and { $second }.
# Composed: as `prompt-search-pair`, for three kinds.
prompt-search-three = Search for { $first }, { $second }, and { $third }.
# Composed: as `prompt-search-pair`, for cards that share no name.
prompt-search-distinct =
    { $most ->
        [1] Search for { $what } with different names.
       *[other] Search for up to { prompt-number-word } { $what } with different names.
    }
# Composed: as `prompt-search-distinct`, for cards that share no power.
prompt-search-distinct-powers =
    { $most ->
        [1] Search for { $what } with different powers.
       *[other] Search for up to { prompt-number-word } { $what } with different powers.
    }
# Composed: the line under "Choose One" where the cards picked go to the graveyard and the rest to
# the battlefield.
prompt-choose-graveyard = Choose cards to put into their owner's graveyard.

# Composed: the line under "Choose One" where a player exiles one of their own permanents or cards.
prompt-choose-exile-own = Exile a permanent or card.

# Composed: an opponent picks one of another player's cards, which is then put into that
# player's graveyard. The printed words speak to the card's owner.
prompt-choose-for-graveyard = Choose a card to put into its owner's graveyard.

# Composed: as `prompt-choose-for-graveyard`, where the picked card is exiled.
prompt-choose-for-exile = Choose a card to exile.

# Composed: an opponent may take any number of their own creatures, none included, for another
# player's ability (Oracle en-Vec).
prompt-choose-any-creatures = Choose any number of creatures.

# Composed: the line under "Choose One" where a player with several opponents picks a creature to
# tap for each of them (Nihiloor). `$player` is `hud-shortcut-seat`.
prompt-choose-for-opponent = For { $player }

# Composed: for a choice between taking damage and losing a permanent.
prompt-accept-damage = Have { $source } deal { $damage } damage to you?
# Composed: the line under `prompt-accept-damage`.
prompt-destroy-otherwise = Otherwise, destroy { $permanent }.
