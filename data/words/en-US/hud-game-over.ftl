### The result screen shown when a game has ended, and its buttons.
###
### The rules at the top of hud.ftl hold here.

# Composed: the result's title, as the web's `resultTitle` words it. The title is drawn in capitals.
hud-game-over-stopped = Game stopped
# Composed: as `hud-game-over-stopped`.
hud-game-over-victory = Victory
# Composed: as `hud-game-over-stopped`.
hud-game-over-defeat = Defeat
# Composed: as `hud-game-over-stopped`.
hud-game-over-draw = Draw
# Composed: as `hud-game-over-stopped`.
hud-game-over-stalled = Stalled

# Composed: why the game ended where it was not by damage, as the web's `LOSSES` words it.
hud-game-over-library = Library
# Composed: as `hud-game-over-library`.
hud-game-over-card-effect = Card effect
# Composed: as `hud-game-over-library`.
hud-game-over-poison = Ten poison counters
# Composed: as `hud-game-over-library`.
hud-game-over-conceded = Conceded
# Composed: why a game stalled, as the web's `STALLS` words it.
hud-game-over-stall-decisions = too many decisions in one turn
# Composed: as `hud-game-over-stall-decisions`.
hud-game-over-stall-turns = too many turns
# Composed: as `hud-game-over-stall-decisions`.
hud-game-over-stall-state-based = state-based actions did not settle
# Composed: as `hud-game-over-stall-decisions`.
hud-game-over-stall-capacity = a zone or queue was full

# Composed: Arena has no ante. Under why the game ended, the cards the viewer now owns.
hud-game-over-you-win = You win { $cards }
# Composed: Arena has no ante. As `hud-game-over-you-win`, the cards the viewer no longer owns.
hud-game-over-you-lose = You lose { $cards }

# Composed: the button in the dock that brings the result back. `$title` is the result's title.
hud-game-over-back = Back to { $title }
# Composed: the button that puts the result aside to show the battlefield.
hud-game-over-view-battlefield = View Battlefield
# Composed: the button that opens the start screen.
hud-game-over-new-game = New Game
# Composed: the button of a viewer who has left a game of more than two, which returns to the table to watch it end.
hud-game-over-keep-watching = Keep watching
# Composed: the button that ends the session of a game the viewer has left.
hud-game-over-leave = Leave

# Arena, pA-b71DMGcs at 19:02, on the final battlefield.
hud-game-over-return = Return to Sideboard
# Arena, pA-b71DMGcs at 10:30, after confirmation.
hud-game-over-wait = Waiting on Your Opponent
# Composed: the live counts and limits of the two piles.
hud-game-over-side = Sideboard { $count }/{ $limit }
# Composed: as hud-game-over-side.
hud-game-over-main = Main deck { $count }/{ $limit }
# Composed: basic lands added only for the rest of this match.
hud-game-over-basics = Match lands { $chosen }/{ $required }
# Composed: subtract one of the chosen match lands, showing the current count.
hud-game-over-fewer = − { $count }
# Composed: accessible name of the matching subtraction button.
hud-game-over-remove = Remove { $land }
