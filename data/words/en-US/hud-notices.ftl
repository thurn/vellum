### The notices on the table: the turn banner, pills beside a life total, and the game banner.
###
### The rules at the top of hud.ftl hold here.

# Arena: 2VW6ZzmS8U4 12:47.0 (the banner when the turn changes to the viewer's).
hud-notices-your-turn = Your Turn
# Arena: 2VW6ZzmS8U4 12:47.0 (as `hud-notices-your-turn`, for the opponent). `$owner` is
# `hud-notices-opponent`.
hud-notices-opponent-turn = { POSSESSIVE($owner) } Turn

# Composed: how a banner names the viewer.
hud-notices-you = You
# Composed: how a banner names the other player.
hud-notices-opponent = Opponent

# Composed: the pill beside a life total after a scry.
hud-notices-scry = Scry: { $top } top, { $bottom } bottom.
# Composed: as `hud-notices-scry`, after a surveil.
hud-notices-surveil = Surveil: { $top } top, { $graveyard } graveyard.
# Composed: the pill that says which end of their library the opponent put a card on.
hud-notices-top =
    { $n ->
        [1] Top
        [2] Second from Top
       *[other] { $n } from Top
    }
# Composed: as `hud-notices-top`.
hud-notices-bottom = Bottom

# Composed: the banner's title for a coin flip no card is named for.
hud-notices-coin-flip = Coin flip
# Composed: the line under a coin flip's title when the flip was won. `$who` is `hud-notices-you`
# or `hud-notices-opponent`.
hud-notices-coin-won = { $who } won the flip
# Composed: as `hud-notices-coin-won`, when it was lost.
hud-notices-coin-lost = { $who } lost the flip
# Composed: as `hud-notices-coin-won`, for a flip that nobody wins or loses, which came up heads.
hud-notices-coin-heads = { $who } flipped heads
# Composed: as `hud-notices-coin-heads`, when it came up tails.
hud-notices-coin-tails = { $who } flipped tails
# Composed: as `hud-notices-coin-heads`, for one coin of several. `$card` is the permanent it was
# flipped for.
hud-notices-coin-heads-for = { $who } flipped heads for { $card }
# Composed: as `hud-notices-coin-heads-for`, when it came up tails.
hud-notices-coin-tails-for = { $who } flipped tails for { $card }

# Composed: the banner as a game of a match starts.
hud-notices-game = Game { $number }

# Composed: the banner of a die a player rolled for a spell's or ability's effect.
hud-notices-rolled = Rolled { $result } (d{ $sides })
# Composed: the final result when it differs from the visible face.
hud-notices-die-modified = Modified to { $result }
# Composed: the range of the row applied to the final result.
hud-notices-die-row = Result row { $range }

# Arena: vh8OpGnYC1U 29:07.5, _R14oAqrau4 0:45.5 (the banner when the Ring tempts a player).
hud-notices-ring-tempts = The Ring Tempts You
# Composed: the banner as a player claims the prize of an Attraction, before what the prize does.
hud-notices-prize = Prize
