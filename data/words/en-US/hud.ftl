### Notices, banners, viewers and counters on the table.
###
### Rules for every file in this folder (the build script of vellum_messages reads them all):
### - Each message id is lowercase words joined by hyphens and starts with its area.
### - The English text is the old text, character for character. A comment directly above
###   a message cites the MTG Arena recording and time its wording comes from, or says it is
###   composed.
### - A count that changes a word uses a plural selector on the number: { $count -> ... }.
### - Mana and tap symbols are written as quoted text, { "{T}" }, so the output is unchanged.
### - A variable that the client adds when it formats is declared directly above the message
###   with "# client: picked, of"; the constructor takes every other variable.
### - An English fragment passed as a hole is a nested message with its own id, written
###   { other-message-id }. Lists and possessives come from the formatter's functions.
### - Text that is data (a card's name, a player's name) is a variable, never a message.

# Arena: 2VW6ZzmS8U4 12:47.0, 3SEgIYXJgdQ 7:04.5.
hud-library = Library

# Arena: RwKoGGUmw2k 23:00.5, gIhJjyoJ0_M 27:44.0.
hud-graveyard = Graveyard

# Composed: on a dungeon's plate beside a player's portrait while its card has no face loaded.
hud-badge-dungeon = Dungeon
# Composed: as `hud-badge-dungeon`, on an emblem's plate.
hud-badge-emblem = Emblem
# Composed: Arena has no commander damage. The tip over a plate of the combat damage one
# commander has dealt a player, above the commander's card.
hud-badge-commander-damage = Commander damage
# Composed: as `hud-badge-dungeon`, on a commander damage plate.
hud-badge-commander = Commander
# Composed: after an emblem's card for two or more of the same name, as a pile of lands counts
# its cards.
hud-badge-count = x{ $count }

# Composed: Arena has no shortcuts. The button at a priority that offers loops of the viewer's
# cards to repeat for them; it opens the Propose Shortcut modal.
hud-shortcut = Shortcut
# Composed: as `hud-shortcut`, the title of the modal that lists the offers and proposes one.
hud-shortcut-propose-title = Propose Shortcut
# Composed: as `hud-shortcut`, the modal's button that proposes the selected offer.
hud-shortcut-propose = Propose
# Composed: as `hud-shortcut`, over the stepper that picks how many times the loop repeats.
hud-shortcut-times = How many times?
# Composed: as `hud-shortcut`, between the stepper's buttons, as an X's says "X = 2".
hud-shortcut-count =
    { $count ->
        [one] Once
       *[other] { $count } times
    }
# Composed: as `hud-shortcut`, in place of the stepper for a loop that runs until the viewer
# wins.
hud-shortcut-until-win = Until you win
# Composed: as `hud-shortcut`, over the dropdown of the opponents a loop may pick in a game of
# more than two.
hud-shortcut-opponent = Opponent
# Composed: as `hud-shortcut`, an opponent in that dropdown; `$n` is their place in turn order
# after the viewer, from 1, as the orbs over the table count them.
hud-shortcut-seat = Opponent { $n }

# Composed: as `hud-shortcut`, the title of the modal that asks the viewer to answer another
# player's proposal; `$player` is that player's name.
hud-shortcut-responder-title = { $player } proposes a shortcut
# Composed: as `hud-shortcut`, the responder modal's button that accepts the proposal as it is.
hud-shortcut-accept = Accept
# Composed: as `hud-shortcut`, the responder modal's button that names the iteration where the
# viewer will choose differently.
hud-shortcut-respond-at = Respond at
# Composed: as `hud-shortcut`, over the responder modal's stepper that picks that iteration.
hud-shortcut-respond-at-label = At which time?
# Composed: as `hud-shortcut-until-win`, in the responder modal for a loop that runs until the
# proposer wins.
hud-shortcut-until-they-win = Until they win
# Composed: as `hud-shortcut`, what the proposer's bar says while the other players answer.
hud-shortcut-waiting = Waiting for opponents

# Composed: the title of the Ring's plate. It shows how many times the Ring has tempted the
# player, 1 to 4.
hud-badge-ring-level = The Ring { $level }
# Composed: the title of the day and night plate while it is day.
hud-badge-day = Day
# Composed: as `hud-badge-day`, while it is night.
hud-badge-night = Night
# Composed: a player's speed plate, 1 to 4.
hud-badge-speed = Speed { $speed }
# Composed: as `hud-badge-speed`, at 4, the greatest speed.
hud-badge-max-speed = Max speed

# Composed: Arena has no game of several human players. Under the orb of a player whose app has
# lost its link to the host's game, which waits at that player's decisions until it is back.
hud-waiting-for = Waiting for { $name }
# Composed: as `hud-waiting-for`, the host's button under it that hands the player's seat to the
# AI until the player's app connects again.
hud-let-ai-play = Let AI play
# Composed: as `hud-waiting-for`, the host's button beside Let AI play that opens the player's seat
# to a guest on another device, whose app the room does not know yet.
hud-open-seat = Open seat
