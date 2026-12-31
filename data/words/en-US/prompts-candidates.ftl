### The names of the choices the engine session offers: each candidate answer of a decision, as
### a button, a hover choice or the agent's report names it.
###
### The rules at the top of prompts.ftl hold here. A card's name is the variable `$card`, as text;
### where the viewer cannot see the card the session passes `prompt-candidate-hidden-card`
### instead. Mana symbols (`{W}`, `{2}{U}`) and loyalty costs (`+1`, `−2`) are passed as text.

# Composed: a damage source that left its zone. The reference number distinguishes
# earlier objects even when the same card left more than once.
prompt-candidate-previous-source = { $card } (previous source { $number })
# Composed: as above when no public name is available.
prompt-candidate-previous-object = Previous source { $number }

# Composed: a spell cast earlier in the turn, with the damage it has dealt since.
prompt-candidate-spell-damage = { $card }: { $damage } damage

# Composed: a card the viewer cannot see, named where a choice names a card.
prompt-candidate-hidden-card = a hidden card

# Composed: the recordings' games begin with the choice made.
prompt-candidate-play = Play
# Composed: as `prompt-candidate-play`.
prompt-candidate-draw = Draw

# Arena: 0VsYGs88NXA 16:58.0, UrGalw_f35w 16:04.5 ("Keep 7"). The number is how many cards the
# hand keeps.
prompt-candidate-keep = Keep { $count }
# Arena: 0VsYGs88NXA 16:58.0, UrGalw_f35w 16:04.5.
prompt-candidate-mulligan = Mulligan
# Composed: from Arena's "Mulligan" (0VsYGs88NXA 16:58.0).
prompt-candidate-free-mulligan = Free Mulligan

# Composed: the answers to a question that the prompt words as "Yes" or "No" where it has no
# words of its own.
prompt-candidate-yes = Yes
# Composed: as `prompt-candidate-yes`.
prompt-candidate-no = No

# Composed: playing a land.
prompt-candidate-play-card = Play { $card }
# Composed: casting a spell.
prompt-candidate-cast = Cast { $card }
# Composed: casting a spell in one of its ways, which `$options` says, as " with kicker {2}".
prompt-candidate-cast-with = Cast { $card }{ $options }

# Composed: two parts of a choice's name written one after the other, as two ways of casting
# (" with kicker {1} with overload {4}").
prompt-candidate-joined = { $first }{ $rest }
# Composed: two parts of a cost, as Oracle text writes a cost: "{2}, exile a blue card".
prompt-candidate-cost-and = { $first }, { $rest }

# Composed: a way of casting, after the spell's name. The words begin with a space, which the
# quoted text keeps.
prompt-candidate-face-down = { " face down" }
# Composed: as `prompt-candidate-face-down`.
prompt-candidate-with-flashback = { " with flashback" }
# Composed: as `prompt-candidate-face-down`.
prompt-candidate-with-escape = { " with escape" }
# Composed: as `prompt-candidate-face-down`.
prompt-candidate-prototyped = { " prototyped" }
# Composed: as `prompt-candidate-face-down`; `$options` is the other ways, or nothing.
prompt-candidate-without-paying = { $options } without paying its mana cost
# Composed: as `prompt-candidate-face-down`, with the way's mana cost.
prompt-candidate-with-kicker = { " with kicker " }{ $cost }
# Composed: as "with kicker", with the number of counters in the optional cost.
prompt-candidate-with-blight = { " with blight " }{ $count }
# Composed: as `prompt-candidate-face-down`.
prompt-candidate-with-gift = { " with gift" }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-sticker-kicker = { " with sticker kicker " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-offspring = { " with offspring " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-dash = { " with dash " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-warp = { " with warp " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-miracle = { " with miracle " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-overload = { " with overload " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-mutate = { " with mutate " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-buyback = { " with buyback " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-spectacle = { " with spectacle " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-surge = { " with surge " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-web-slinging = { " with web-slinging " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-sneak = { " with sneak " }{ $cost }
# Composed: as `prompt-candidate-face-down`.
prompt-candidate-with-jump-start = { " with jump-start" }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-mayhem = { " with mayhem " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-freerunning = { " with freerunning " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-prowl = { " with prowl " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-beam-me-up = { " with beam me up " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-cleave = { " with cleave " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-squad = { " with squad " }{ $cost }
# Composed: as `prompt-candidate-with-kicker`.
prompt-candidate-with-harmonize = { " with harmonize " }{ $cost }
# Composed: as `prompt-candidate-face-down`.
prompt-candidate-with-conspire = { " with conspire" }
# Composed: as `prompt-candidate-with-kicker`, with the number of time counters first.
prompt-candidate-with-impending = { " with impending " }{ $count }, { $cost }
prompt-candidate-with-awaken = { " with awaken " }{ $cost }
# Composed: as `prompt-candidate-face-down`, with the parts of the evoke cost.
prompt-candidate-with-evoke = { " with evoke, " }{ $costs }
# Composed: as `prompt-candidate-face-down`, with the parts of an alternative cost.
prompt-candidate-for = { " for " }{ $costs }

# Composed: paying life as part of a cost, as Oracle text writes it.
prompt-candidate-life = { $count } life
# Composed: exiling a card as part of a cost, as Oracle text writes it.
prompt-candidate-exile-card = exile a card
# Composed: discarding a card as part of a cost, as Oracle text writes it.
prompt-candidate-discard-card = discard a card
# Composed: putting a card from hand on top of library as part of a cost.
prompt-candidate-put-on-top = put a card from your hand on top of your library
# Composed: collecting evidence as a cost, as Oracle text writes it.
prompt-candidate-collect-evidence = collect evidence { $need }
# Composed: as `prompt-candidate-exile-card`, where the card must be one of some colors. The
# colors are `prompt-candidate-colors`.
prompt-candidate-exile-colored = exile a { $colors } card
# Composed: up to five colors joined as a list with "or" ("white or blue"). The session passes
# an empty text for each color it does not name, and the list leaves it out.
prompt-candidate-colors = { LIST($first, $second, $third, $fourth, $fifth, type: "or") }
# Composed: a color as card text names it.
prompt-candidate-white = white
# Composed: as `prompt-candidate-white`.
prompt-candidate-blue = blue
# Composed: as `prompt-candidate-white`.
prompt-candidate-black = black
# Composed: as `prompt-candidate-white`.
prompt-candidate-red = red
# Composed: as `prompt-candidate-white`.
prompt-candidate-green = green

# Composed: an activated ability, by its card and its cost as Oracle text writes it.
prompt-candidate-activate-cost = { $card }: { $cost }
# Composed: an activated ability whose cost the viewer cannot see.
prompt-candidate-activate = Activate { $card }
# Composed: the cost of an activated ability with no cost to write.
prompt-candidate-activate-free = Activate
# Arena: 0VsYGs88NXA 27:51.75 ("Ninjutsu" over the ability's frame in the card's Choose One).
prompt-candidate-ninjutsu = Ninjutsu
# Arena: sybcO8S7x6A 15:32.83, 0VsYGs88NXA 40:00.5 (over the frame of reconfigure's first ability
# in the Equipment's Choose One).
prompt-candidate-attach = Attach
# Arena: sybcO8S7x6A 15:32.83, 0VsYGs88NXA 40:00.5 (as `prompt-candidate-attach`, over its second
# ability's frame).
prompt-candidate-unattach = Unattach
# Composed: a crew cost, as Oracle text writes it.
prompt-candidate-crew = Crew { $power }
# Composed: a waterbend cost, as Oracle text writes it.
prompt-candidate-waterbend = Waterbend { $mana }
# Composed: a cost that sacrifices the permanent, as Oracle text writes it.
prompt-candidate-sacrifice-this = Sacrifice this
# Composed: a cost that exiles the permanent, as Oracle text writes it.
prompt-candidate-exile-this = Exile this
# Composed: a cost that taps the permanent that granted the ability, as Oracle text writes it.
# `$card` is that permanent's name.
prompt-candidate-tap-granter = Tap { $card }
# Composed: as `prompt-candidate-tap-granter`, for a cost that exiles it.
prompt-candidate-exile-granter = Exile { $card }
# Composed: as `prompt-candidate-tap-granter`, for a cost that sacrifices it.
prompt-candidate-sacrifice-granter = Sacrifice { $card }
# Composed: as `prompt-candidate-tap-granter`, for a cost that unattaches it.
prompt-candidate-unattach-granter = Unattach { $card }
# Composed: a cost that discards any one card, as Oracle text writes it.
prompt-candidate-discard-a-card = Discard a card
# Composed: a cost that discards the card, as Oracle text writes it.
prompt-candidate-discard-this = Discard this card
# Composed: a cost that removes a counter, as Oracle text writes it. `$counter` is the
# counter's name ("story").
prompt-candidate-remove-counter = Remove a { $counter } counter
# Composed: a cost that removes two or more counters of one kind, as Oracle text writes it.
# `$count` is how many and `$counter` the counter's name ("+1/+1").
prompt-candidate-remove-counters = Remove { $count } { $counter } counters
# Composed: a cost that removes a counter of any kind, as Oracle text writes it.
prompt-candidate-remove-any-counter = Remove a counter
# Composed: a cost that removes two or more counters of any kinds, as Oracle text writes it.
# `$count` is how many.
prompt-candidate-remove-any-counters = Remove { $count } counters
# Composed: a cost that removes as many counters as the player says, as Oracle text writes it.
# `$counter` is the counter's name.
prompt-candidate-remove-x-counters = Remove X { $counter } counters
# Composed: the same cost where the card says "any number of" rather than X.
prompt-candidate-remove-number-counters = Remove any number of { $counter } counters
# Composed: a cost that removes every counter of one kind, as Oracle text writes it.
prompt-candidate-remove-all-counters = Remove all { $counter } counters
# Composed: as `prompt-candidate-remove-all-counters`, of the permanent that granted the ability.
prompt-candidate-remove-all-granter = Remove all { $counter } counters from { $card }

# Composed: a mana ability that taps its permanent, with the mana it makes.
prompt-candidate-tap-for = Tap { $card } for { $mana }
# Composed: a mana ability that sacrifices its permanent, with the mana it makes.
prompt-candidate-sacrifice-for = Sacrifice { $card } for { $mana }
# Composed: a mana ability that exiles its permanent, with the mana it makes.
prompt-candidate-exile-for = Exile { $card } for { $mana }
# Composed: spending mana from the pool.
prompt-candidate-spend = Spend { $mana }

# Composed: a number chosen from a list of numbers.
prompt-candidate-number = { $number }

# Composed: turning a manifested card with morph face up by paying its mana cost.
prompt-candidate-pay-mana-cost = Pay mana cost { $cost }
# Composed: as `prompt-candidate-pay-mana-cost`, by paying its morph cost.
prompt-candidate-pay-morph-cost = Pay morph cost { $cost }
# Composed: one of several ways to pay, counted from 1.
prompt-candidate-payment = Payment { $number }

# Composed: the viewer, chosen as a player.
prompt-candidate-you = You
# Composed: the viewer's opponent, chosen as a player.
prompt-candidate-your-opponent = Your opponent

# Composed: attacking with a creature.
prompt-candidate-attack-with = Attack with { $card }
# Composed: attacking with every creature that has the same name.
prompt-candidate-attack-with-every = Attack with every { $card }
# Composed: attacking with the first creature of a band.
prompt-candidate-start-band = Start a band with { $card }
# Composed: attacking with a creature in the band that `$leader` started.
prompt-candidate-attack-in-band = Attack with { $card } in { POSSESSIVE($leader, "’") } band
# Composed: attacking the viewer.
prompt-candidate-attack-you = Attack you
# Composed: attacking the viewer's opponent.
prompt-candidate-attack-opponent = Attack your opponent
# Composed: attacking a planeswalker.
prompt-candidate-attack = Attack { $card }
# Composed: blocking with a creature.
prompt-candidate-block-with = Block with { $card }
# Composed: assigning lethal damage to a creature, in damage assignment order.
prompt-candidate-lethal = Assign lethal damage to { $card }

# Composed: an ability on the stack, chosen as a target, by its source.
prompt-candidate-ability-of = { POSSESSIVE($card) } ability
# Composed: an ability on the stack whose source is not known.
prompt-candidate-ability = Ability
# Composed: putting a waiting triggered ability on the stack.
prompt-candidate-trigger = Put { POSSESSIVE($card) } trigger on the stack
# Composed: turning a face-down permanent face up.
prompt-candidate-turn-face-up = Turn { $card } face up
# Composed: plotting the top card of the library.
prompt-candidate-plot = Plot { $card }
# Composed: unlocking the one door of a Room that can be unlocked, on the choice a click on the
# Room opens. Where both can be, each button is the name of its half.
prompt-candidate-unlock = Unlock
# Composed: a door an effect unlocks or locks (Keys to the House). `$door` is the name of the
# half, as "Unlock Meat Locker".
prompt-candidate-unlock-door = Unlock { $door }
# Composed: the same choice, for a door it locks, as "Lock Meat Locker".
prompt-candidate-lock-door = Lock { $door }
# Composed: which way up a card returns to the battlefield (Deathmist Raptor), under the card
# itself and under "Face Down Card".
prompt-candidate-return-face-up = Face up
# Composed: as `prompt-candidate-return-face-up`.
prompt-candidate-return-face-down = Face down
# Composed: the two answers to "Choose left or right." (Order of Succession, Aminatou, the
# Fateshifter). No recording has a game of more than two players.
prompt-candidate-left = Left
prompt-candidate-right = Right
# Composed: a direction with the player it names, as "Left (Opponent 1)".
prompt-candidate-named = { $choice } ({ $player })
# Composed: from "Pay {1} to put into hand" on Arena's companion button (_IBqPx0gcag 5:05).
# `$card` is the companion's name, or `prompt-candidate-companion-unnamed`.
prompt-candidate-companion = Put { $card } into your hand
# Composed: from the shape of `prompt-candidate-pay-mana-cost`. Paying to stop a delayed triggered
# ability before it triggers (Quenchable Fire). `$cost` is the mana cost and `$card` the card that
# made the ability, as "Pay {U}: stop Quenchable Fire".
prompt-candidate-cancel-delayed = Pay { $cost }: stop { $card }
# Composed: as `prompt-candidate-cancel-delayed`, where the same card made another such ability that is
# about something else. `$target` is the permanent this one is about.
prompt-candidate-cancel-delayed-on = Pay { $cost }: stop { $card } on { $target }
# Composed: from the shape of an activated ability. Paying for the action that a spell lets its
# controller take until end of turn (Guardian Angel). `$cost` is the mana cost and `$card` the spell's
# name, as "{1}: Guardian Angel".
prompt-candidate-paid-action = { $cost }: { $card }
# Composed: as `prompt-candidate-paid-action`, where the same card offers another such action that is
# about something else. `$target` is the permanent or player this one is about.
prompt-candidate-paid-action-on = { $cost }: { $card } ({ $target })
# Composed: as `prompt-candidate-cancel-delayed`. Paying to end the effect that made a creature an
# Aura (Calming Licid). `$cost` is the mana cost and `$card` the card whose ability started the
# effect, as "{W} End this effect (Calming Licid)".
prompt-candidate-end-effect = { $cost } End this effect ({ $card })
# Composed: as `prompt-candidate-end-effect`, where the player may end another effect of the same card.
# `$target` is the permanent that this one enchants.
prompt-candidate-end-effect-on = { $cost } End this effect ({ $card }) on { $target }
# Composed: from Arena's "Pay 2 life?" (WCknTZNbraE 27:25.5). Paying life that an effect lets the player
# pay for mana whenever they could activate a mana ability (Channel). `$count` is the life.
prompt-candidate-pay-life = Pay { $count } life
# Composed: a companion whose name is not known.
prompt-candidate-companion-unnamed = companion
