### Why a session could not start or read a replay.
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

# Composed: any failure that another library or the operating system described, shown as it
# described it.
error-cause = { $cause }

# Composed: a file that could not be read or written, with the operating system's reason.
error-io = { $path }: { $cause }

# Composed.
error-deck-sideboard-too-large = player { $player } has { $count } cards in their sideboard

# Composed.
error-deck-second-deck = a shared deck was given a second deck of { $count } cards

# Composed: an entry of an Attraction deck must give a set and a collector number.
error-deck-attraction-unknown = { $entry } is not an Attraction printing

# Composed.
error-deck-attraction-count = An Attraction deck needs at least { $minimum } cards, and this one has { $count }

# Composed.
error-deck-attraction-repeated = An Attraction deck can't have two cards named { $name }

# Composed: a limited player brings only what they opened.
error-deck-attraction-unopened = The Attraction deck has more copies of { $name } than were opened

# Composed.
error-deck-sheet-unknown = { $entry } is not a sticker sheet

# Composed.
error-deck-sheet-count = This list needs at least { $minimum } sticker sheets, and has { $count }

# Composed.
error-deck-sheet-limit = This list has { $count } sticker sheets and may have at most { $maximum }

# Composed.
error-deck-sheet-repeated = Sticker sheet { $number } is listed twice

# Composed: a limited player brings only what they opened.
error-deck-sheet-unopened = The list has more copies of sticker sheet { $number } than were opened

# Composed.
error-deck-supplement-empty = { $entry } is listed with no copies

# Composed.
error-deck-supplement-large = a list of Attractions or sticker sheets has more than { $maximum } entries

# Composed.
error-deck-supplement-shared = a shared deck can't have an Attraction deck or sticker sheets

# Composed.
error-deck-supplement-seat = there are Attraction decks or sticker sheets for more players than the game has

# Composed.
error-deck-cost = { $card } has a cost the engine cannot pay: { $detail }

# Composed.
error-deck-trigger = { $card } has a trigger the engine cannot match: { $detail }

# Composed.
error-deck-static = { $card } has a static ability the engine cannot apply: { $detail }

# Composed.
error-deck-unlisted = { $card } creates { $creates }, which it does not list

# Composed.
error-deck-zone = { $card } has an ability that works in a zone the engine does not look in

# Composed.
error-deck-granted = { $card } grants an ability the engine does not read

# Composed.
error-deck-players = { $card } has a filter naming players the engine cannot read

# Composed.
error-deck-replacement = { $card } has a replacement effect the engine cannot apply: { $detail }

# Composed.
error-deck-rule = { $card } names a rule change the engine cannot check: { $detail }

# Composed.
error-deck-subtypes = the decks name { $count } subtypes, more than a game can number

# Composed.
error-deck-mana-change = { $card } has a mana change the engine does not support yet

# Composed.
error-deck-mana-value = { $card } uses a mana-value amount filter outside a cast trigger

# Composed.
error-deck-unknown-deck = no deck is named { $deck }; the decks are { $decks }

# Composed.
error-replay-no-seat = no seat { $seat }

# Composed.
error-replay-no-seat-won-flip = no seat { $seat } won the coin flip

# Composed.
error-replay-no-card = player { $player }'s deck and sideboard have no { $card } to { $verb }

# Composed.
error-replay-board-differs = turn { $turn }: the board as it began is not the record's: { $difference }

# Composed.
error-replay-no-rebuild = { $reason }; no rebuild from turn { $turn }'s beginning, which would lose { $lingering }

# Composed.
error-replay-board-unreached = the record's board as turn { $turn } began was never reached

# Composed.
error-replay-checkpoint = the checkpoint of turn { $turn }: { $cause }

# Composed.
error-replay-parted = turn { $turn } { $step }: { $what }

# Composed.
error-replay-upgrade-left = the upgrade from version { $version } left version { $next }

# Composed.
error-replay-no-version = no format version { $version }

# Composed.
error-replay-upgrade-mismatch = upgrading version { $from }, a file of version { $found }

# Composed.
error-replay-does-not-replay = version { $from } does not replay on this build: { $reason }

# Composed.
error-replay-not-an-object = the file is not an object

# Composed.
error-sideboard-unavailable = Sideboarding is unavailable for this match.

# Composed.
error-sideboard-stale = This sideboard draft belongs to an earlier game or match.

# Composed.
error-sideboard-closed = This game is no longer accepting sideboard changes.

# Composed.
error-sideboard-locked = You already submitted your sideboard changes.

# Composed.
error-sideboard-count = The number of copies of { $name } is invalid.

# Composed.
error-sideboard-pool = Your match pool does not contain enough copies of { $name }.

# Composed.
error-sideboard-main = Your main deck must contain at least { $minimum } cards.

# Composed.
error-sideboard-size = Your sideboard can contain at most { $maximum } cards.

# Composed.
error-sideboard-basics = { $required ->
    [0] Your match pool does not need any additional basic lands.
    [one] Add exactly one basic land from the options shown.
   *[other] Add exactly { $required } basic lands from the options shown.
    }
