### What each pile on the table is called, as the pile's element name, its tip and the viewer of
### its cards, and the other labels the table's HUD draws over a card or beside its controls.
###
### The rules at the top of hud.ftl hold here.

# Composed: the name of the viewer's own library pile.
hud-pile-your-library = Your library
# Composed: as `hud-pile-your-library`.
hud-pile-your-graveyard = Your graveyard
# Composed: as `hud-pile-your-library`.
hud-pile-your-exile = Your exile
# Composed: the name of the other player's library pile.
hud-pile-opponent-library = { POSSESSIVE("Opponent") } library
# Composed: as `hud-pile-opponent-library`.
hud-pile-opponent-graveyard = { POSSESSIVE("Opponent") } graveyard
# Composed: as `hud-pile-opponent-library`.
hud-pile-opponent-exile = { POSSESSIVE("Opponent") } exile
# Composed: the name of a pile that both players share.
hud-pile-shared-library = Library
# Composed: as `hud-pile-shared-library`.
hud-pile-shared-graveyard = Graveyard
# Composed: as `hud-pile-shared-library`.
hud-pile-shared-exile = Exile
# Composed: both players can inspect either face-up ante pile.
hud-pile-ante = Ante
# Composed: the face-up pile of a player's Attractions that left play. The rules' own word (CR
# 718.6a). Attractions are not in the recordings.
hud-pile-junkyard = Junkyard
# Composed: the face-down pile a player's Attractions are opened from. The rules' own words (CR
# 718.2).
hud-pile-attraction-deck = Attraction deck

# Arena: 2VW6ZzmS8U4 12:47.0 (the title of the library viewer, capital L, with the owner's name
# in front of it for the other player's).
hud-pile-title-opponent-library = { POSSESSIVE("Opponent") } Library

# Composed: the name of the sign that marks the game as played with full control.
hud-control-full-control = Full control

# Composed: the one line a permanent shows when a text-changing effect altered its text or type
# line.
hud-control-text-changed = Text changed

# Composed: the label a copy of a permanent wears.
hud-control-copy = Copy

# Composed: the label a prepared creature wears at the foot of its card, in the style of "Copy".
# The rules' own word for the status. Arena shows a badge and says "Prepare" on hover.
hud-control-prepared = Prepared

# Composed: the label a renowned creature wears at the foot of its card, in the style of "Copy".
# Renown is not in the recordings; Arena's own word for the status is "Renowned".
hud-control-renowned = Renowned

# Composed: the label a creature paired by soulbond wears at the foot of its card, in the style of
# "Copy". Soulbond is not in the recordings.
hud-control-paired = Paired

# Composed: the label a harnessed permanent wears at the foot of its card, in the style of "Copy".
# The rules' own word for the status. Harnessing is not in the recordings.
hud-control-harnessed = Harnessed

# Composed: the label a commander on the battlefield wears at the foot of its card, in the style of
# "Copy". The recordings show a commander only by name on its player's nameplate.
hud-control-commander = Commander

# Composed: the label a creature wears at the foot of its card for the sector it is assigned to,
# in the style of "Copy". The rules' names for the sectors. Space sculptor is not in the recordings.
hud-control-sector-alpha = Alpha
hud-control-sector-beta = Beta
hud-control-sector-gamma = Gamma

# Composed: the label of an object with a sticker on it, in the same style. Arena has no stickers.
hud-control-stickered = Stickered

# Composed: the label a creature wears at the foot of its card for the pile it is in, and an
# attacker for the pile that can block it, in the style of "Copy". The words of the Oracle text.
# Dividing creatures so is not in the recordings.
hud-control-pile-left = Left
hud-control-pile-right = Right

# Composed: the label a battle wears when the player who protects it is not an opponent of its
# controller, which no two-player game with Sieges shows: "Protected by you" cut to half.
hud-control-protector-you = You protect
# Composed: as `hud-control-protector-you`, for a battle the other player protects.
hud-control-protector-opponent = Opponent protects

# Not seen in Arena: the label an owner's foretold card wears at its foot in exile, in the style of
# "Copy".
hud-exile-foretold = Foretold


# Composed: the name of the button of a stepper that takes one from a number.
hud-control-less = Less
# Composed: the name of the button of a stepper that adds one to a number.
hud-control-more = More

# Arena: vh8OpGnYC1U 35:15.5 (the label on the creature the Ring tempted its controller to
# choose).
hud-control-ring-bearer = Ring-Bearer

# Composed: combat picks assign lethal damage by tapping a highlighted creature.
hud-damage-pick = Tap a highlighted creature to assign lethal damage.
# Composed: the current split can stand without a lethal pick.
hud-damage-optional = Tap for lethal damage or keep this split with Done.
# Composed: tapping a selected creature again removes the lethal pick.
hud-damage-revise = Tap again to undo or choose Done to confirm.
