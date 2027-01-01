# UI Conventions

MTG Arena is the reference for Vellum's flow, the order and timing of events,
table layout and wording (AGENTS.md, UI;
[Engine architecture](engine-architecture.md), K22). This page lists only what
Arena does not settle: where Vellum differs on purpose, what Arena has no
equivalent for, and what the recordings do not show.

The rulings were made on 2026-11-10 from an audit of 180 bug reports against the
recordings in `~/arena`. Each Arena finding cites the recording moments that
show it, as `<recording id> <time>`, for `just video film`.

This page is generated from `data/ui-conventions.json` (K28) by
`just conventions`: edit the data, not the page. The repo lane fails when the
page is stale.

## Vellum exceptions

Vellum does these and Arena does not. A bug report from the user adds, changes
or removes an entry; nothing else does.

01. **Phase icons.** Twelve icons, two rows of three on each side of the life
    total, filled where a stop is set, the same rows for both seats. On the
    phone they open under the phase icon, each player's twelve in two rows of
    six. The drawer names the current step. A finger resting on an icon shows
    its name in a tooltip until the finger lifts or drags away. Tapping outside
    the drawer closes it and consumes the tap (by-2o5, by-42v, by-sjp, by-cio).
    Arena shows one row above the action button.
02. **Full cards that tap.** A permanent is its whole card and turns when it
    taps. Each row stands its permanents apart with a gap, and a crowded row
    shrinks them, to no less than three fifths of their size, before it lays one
    over another. Arena shows a crop of the art, on cards small enough that a
    row of them stands apart with a gap even on a crowded board (IACoyoys7w8
    38:40 and 42:45).
03. **No question before a choice.** Never ask a yes or no whose answer the next
    screen could take: open the search, chooser or payment with a way to decline
    (by-kac). Arena asks "Search your library…?" first.
04. **Target arrows by relationship.** Red at something an opponent controls,
    green at your own. While a target is being picked, the live arrow to the
    pointer is red for harmful effects, green for buffs and beneficial effects,
    and cyan when neutral or unknown. This is skin, listed so nobody removes it
    (by-pnm, by-sm5, by-vrv). Arena draws every target arrow cyan, whoever
    controls either end; its one red line is an opponent's declared attack, with
    a red chevron under the attacker (UrGalw_f35w 40:58, UrGalw_f35w 48:57,
    IEXcjBn3BXk 34:04, UrGalw_f35w 48:33.5).
05. **Lands and desktop creatures unstacked until seven.** Each land is separate
    until its controller has seven or more; then same-named lands stack. On a
    desktop, creatures follow the same rule in their own row: alike creatures
    stack only once their controller has seven or more creatures. A phone, with
    less room, stacks alike creatures from the second copy (by-p9e, by-goui).
    Arena piles same-named lands from the second copy, a tapped pile apart from
    an untapped one, and a pile of four shows "x4" (UrGalw_f35w 17:00,
    UrGalw_f35w 48:44, iRr-GeSF0lI 49:10).
06. **Linked exile under its host.** A card exiled "until this leaves the
    battlefield" sits tucked under the permanent that exiled it (by-8g5). Arena
    shows no link on the table.
07. **Own-target warning.** Confirm before a counter or removal spell targets
    the player's own spell or permanent (by-cp2y, by-jmx9).
08. **Cards put back in one screen.** Cards a player puts from their hand on top
    of their library (Brainstorm, Jace, the Mind Sculptor's 0) are chosen and
    ordered in one screen over the shaded table: the library face down at the
    left, the cards put on it fanned down its face with the top card lowest and
    in front, and the hand fanned beside it. A click moves a card between the
    hand and the library, and a drag puts it at a height on the library
    (by-rm60). Arena has the cards picked in the hand itself, "Put two cards
    into your library. (ordering will be done in next step)" with Submit, then
    orders them in an "Order Cards" screen between Bottom and Top (AhTcvQ-lQQQ
    4:52, IT6nwh6HtYk 10:35).
09. **AI thinking indicator.** While the AI opponent is deciding, an indicator
    shows beneath the opponent's life orb on desktop and phone. In Enhanced,
    gold and blue comets chase each other around a tilted ellipse. In Baseline,
    a bright arc runs around a faint ring once every 0.8 seconds. The indicator
    hides as soon as the opponent acts. It shows while the AI decides whether to
    keep its opening hand. It does not show during a combat step banner or while
    the player is deciding. Arena has no AI opponent and shows only a disabled
    "Opponent's Turn" button.
10. **Combat glow without spikes.** From the beginning of combat to its end, the
    active player's turn glow on their life orb keeps its own outline: in
    Enhanced its rim brightens, and a band of light runs round it once every two
    seconds. It grows no spikes. Baseline draws no combat mark. Arena's avatar
    frame grows blade-like spikes along its arms while combat lasts
    (`Player_CombatFrame`, UrGalw_f35w 20:53.5).
11. **Choosing X.** On the desktop, the value of X is set in the action dock:
    the question "Select a value for X." over one row of -5, -, the button that
    answers, +, +5, over Cancel. Replicate and multikicker counts are set the
    same way. On the phone the row stands under the spell, as Arena puts it. The
    button reads "Pay" over "X = 1". No other value or cost is shown, and the
    permanents that would pay it are outlined as the value changes (BDR53).
    Arena writes the question across the middle of the table and puts the row
    under the spell on the stack, at the right edge, away from Cancel (Mind
    Twist, 0VsYGs88NXA 55:32.0) (0VsYGs88NXA 55:32.0, WQiYBv23buw 1:03:49.0,
    3sEoP_s4DQE 25:01.0, FHDdnadkX70 6:47.0, GMOLhMTuijg 10:08.5, Qrd11-wXZrk
    20:44.5, SN9QFe2kM4Y 22:49.0, 0VsYGs88NXA 20:39.0).

<!-- Number 12 was removed and stays unused. -->

13. **Picks counted across zones.** In a choice of cards from several zones,
    such as Doomsday's search of a library and a graveyard, "Done" counts the
    cards picked in every zone over how many the choice takes ("Done 4/5"), and
    each zone's tab with cards picked says how many ("Your Graveyard (4)"). Only
    the zone shown lies in the fan, so without the counts a player could not see
    picks made in the other zone. Doomsday's "Choose Cards" shows "Done" with no
    count and nothing on the tabs, and the gold outline of a picked card shows
    only while its zone is shown.
14. **No source name in prompts.** No prompt starts with its source's name in
    parentheses. A choice that Cabal Therapy asks reads "Choose a card name.", a
    fetch land's search reads "Search for a Forest or Island card.", and
    Modular's question reads "Put +1/+1 counters on target creature?". Arena
    writes the name of the card whose ability asks in front of the instruction,
    as "(Cabal Therapy) Choose a card name.", "(Marsh Flats) Search for a Plains
    or Swamp card." and "(Arcbound Ravager) Put +1/+1 counters on target
    creature?" (1y3mXeCC8tw 17:47.0, fCpA9w_6hI0 3:40.5).
15. **The card being played waits at the right.** A card played from the hand,
    dropped or clicked, moves to the right side of the screen, where the stack
    shows a card being cast or resolved, and waits there while its player
    answers every prompt about playing it: a choice among its ways to play it,
    its targets, modes, X and costs, and a choice it makes as it enters, such as
    the creature type a land names. It never returns to the hand meanwhile. Once
    the prompts are answered it goes on to the stack or the battlefield; it
    returns to the hand only if the play is cancelled. On a phone it waits where
    that layout's stack shows a card being cast (BCVH7). Arena leaves a dropped
    card where it was let go, out of the hand's fan, while Choose One among its
    ways to play it is open.
16. **Throwing a card.** When an effect calls for throwing a card, the player
    flicks it onto a tilted mat of the chosen player's permanents. A shadow
    shows where the card would be released. After it lands, an outline shows
    each card it touched. A throw that did not turn over touches nothing. A
    Practice button turns practice on: a practice throw shows what it would have
    hit and sends nothing, and where practice is limited the button shows how
    many throws are left. A gamepad or keyboard moves the aim with the
    directions and holds confirm while a speed meter rises and falls; letting go
    throws straight away from the player. Auto-throw has the computer make the
    throw. With reduced motion the card fades to where it rests instead of
    tumbling. Arena has no cards that ask a player to throw a card.
17. **Questions whose answer can't matter.** Vellum answers a question that
    Arena asks when nothing is lost: every other answer is the same or worse for
    the player who is asked, and answering shows nobody anything hidden. With
    Full Control on, the question is asked as Arena asks it. This holds only for
    the cases listed here. The change that builds a new case adds it to this
    list, with the recording moment that shows Arena asking and a test that the
    other answers are no better. No case is listed yet. Arena asks some
    questions of this kind. Each case cites where.

## Settled as Arena

Arena's way stands where an earlier report asked for something else, so do not
restore the old behavior.

- **A batch exile.** Cards exiled together leave one at a time, about 0.3 s
  apart. A batch from a graveyard, from exile or from a library spreads its
  starts over at most 1.5 s, however many cards it holds (by-5pj). Delve's cards
  gather on the graveyard, then peel off its top one by one into a vortex.
  Doomsday's exile of the rest of a library and a graveyard is over in about
  half a second, after its "Order Cards" closes and before the life loss
  (5UHzpVvUkfI 26:06.7, 5UHzpVvUkfI 47:36.2, XQi0k3X_Zu0 6:00.0).
- **A battle cry trigger.** A battle cry trigger goes on the stack as its
  source's ability card with the plate text "Battle cry" alone. Hero of
  Bladehold's other attack trigger shows its own sentence, and its two Soldier
  tokens enter tapped and attacking as Mobilize's tokens do. The attacking
  player orders the two triggers as for any two triggers of theirs. Sanguine
  Evangelist's trigger card on the stack reads "Battle cry". The opponent's Hero
  of Bladehold puts its token trigger on the stack as it attacks, the two
  Soldiers enter beside it already attacking, and "Choose blockers." follows
  (3sEoP_s4DQE 57:20.5, I3Te0m1bBFw 34:26.0, I3Te0m1bBFw 34:40.0, jD7VqaT8VC8
  25:34.5).
- **A battle on the table.** A battle lies landscape, a quarter turn from
  upright, among its protector's noncreature permanents, so a Siege lies on the
  side of the opponent its caster chose to protect it. Its defense is on a badge
  in the middle of its long foot, where a planeswalker's loyalty would be. As
  with a planeswalker, the battle glows with the player as a target. Choosing it
  ends the attack line on it. Invasion of Mercadia, cast by the player, lies at
  the right end of the opponent's back row with the opponent's artifacts,
  landscape with its name bar along the top and its defense of 4 on a dark badge
  centred on its foot. When the player picks an attacker, the battle glows cyan
  beside the opponent's life total (2VW6ZzmS8U4 24:21.0, 2VW6ZzmS8U4 24:26.0,
  2VW6ZzmS8U4 33:47.0, f3lG55afpgI 13:57.5).
- **A card a look puts in the graveyard.** When the chooser closes, the card
  appears on the graveyard at pile size. For surveil, both players see it fly
  face up from the library to the graveyard while the source remains visible.
  Neither sees a result pill (by-2ma). The overlay closes and the selected card
  moves over the library to the graveyard. Kept cards close with the overlay.
  The trigger remains visible through the move (1y3mXeCC8tw 2:51.0, 5UHzpVvUkfI
  43:27.1, iRr-GeSF0lI 21:23.9, SN9QFe2kM4Y 13:10).
- **A card discarded with mayhem.** A card you discard that you may cast from
  the graveyard this turn, as mayhem lets you, flies face up from your hand to
  the middle of the table, pauses there, and drops to the right end of your
  hand's fan, about a second in all, before what follows the discard. It lies
  there apart from the hand as any castable graveyard card does. While mayhem is
  the only way to cast it, it shows its mayhem cost and wears a jagged-crown
  badge in its top-left corner. During combat, or while you cannot pay, it lies
  there without the cyan outline. Hovering it shows a tip above the raised card,
  "Mayhem" and the cost over the reminder text. A click casts it, the spell
  wears the same badge on the stack, and its inspector says "Cast with mayhem".
  Cards in your hand show nothing extra for mayhem. A discarded card turns over
  as it leaves the hand, crosses the middle of the table face up, rests about a
  quarter of a second partly under the spell or ability on the stack, and drops
  to the right end of the hand in violet wisps, about a second after it left.
  Its mayhem cost shows above it and a crown badge on its left edge. Discarded
  in combat, it waits in the wisps without the cyan outline until the second
  main phase. A click casts it, and the spell on the stack keeps the badge at
  its top left. The drawn cards fly only once it has landed. Resting on the
  raised card shows "Mayhem" and its cost over the reminder text beside it
  (T3rHEyTB-xw 11:34.0, T3rHEyTB-xw 16:19.2, VXnx3DA7NkQ 13:48.0, VXnx3DA7NkQ
  22:32, VXnx3DA7NkQ 30:43.2, T3rHEyTB-xw 16:26, VXnx3DA7NkQ 13:54, T3rHEyTB-xw
  16:27.3).
- **A card hidden under its land.** The card hideaway exiles lies tucked under
  the land that exiled it, in that land's row. Its controller, who looked at it,
  sees its face and can inspect it; the other player sees a card back. After
  Shelldock Isle's "Hideaway 4" resolves, the chosen card sits behind the land,
  upright and offset to its left and a little below it. The streamer's own
  hidden card shows its face (Leyline Binding behind their Shelldock Isle). From
  across the table, the opponent's hidden card shows no face (SN9QFe2kM4Y
  17:22.0, 3sEoP_s4DQE 1:03:24.0, 0VsYGs88NXA 47:58.0).
- **A card only you see.** Cards a player looks at without revealing them
  (Mishra's Bauble, Gitaxian Probe) appear in a dimmed overlay under "Seen
  Cards" with "Done" for the viewer only, pausing their playback until they
  press "Done". The opponent sees nothing. Mishra's Bauble opens a dimmed
  overlay headed "Seen Cards" with the card large in the center and "Done" below
  it. The opponent's Bauble shows the watcher nothing (2VW6ZzmS8U4 8:43,
  AhTcvQ-lQQQ 17:42).
- **A card picked face down.** While the other player still has to pick, a card
  a player has picked from their hand stays in their hand. The opponent sees no
  card separated from the hand and cannot tell which opposing card was picked
  early. Once both players have chosen, the chosen cards leave their hands for
  the battlefield together, and the opponent's card joins Revealed Cards once it
  lands. After submitting a card, the picker still sees it in their hand while
  the other player chooses. The opponent sees no card separated from the hand
  while making their own choice. Both chosen cards start entering together, and
  the opponent's card joins Revealed Cards (AhTcvQ-lQQQ 29:08.5, AhTcvQ-lQQQ
  29:10.6, AhTcvQ-lQQQ 29:11.4, FGsR_FGChOU 39:03.0, 3SEgIYXJgdQ 40:44.5).
- **A card returned from a graveyard to the battlefield.** The card flies face
  up from its graveyard directly to its controller's row and flashes at the
  landing. The flight takes about one sixth of a second from both seats. The
  next card in the graveyard is exposed as the creature departs (WQiYBv23buw
  36:03.42, SN9QFe2kM4Y 33:49.69, XYkigNjhINU 34:22.57).
- **A card the pick cannot take is blocked.** In a chooser, a card that cannot
  be picked, whether the prompt never allowed it or an earlier pick ruled it
  out, has no eligible mark and shows the blocked mark. Clicking it plays the
  refusal sound and changes nothing. Only the cards that can be picked have cyan
  outlines. Picking a creature removes the outlines of the other creatures, and
  they can no longer be picked (krskVfn2v5Q 23:46.5, krskVfn2v5Q 23:52.6).
- **A card turning face up.** A face-down permanent turning face up enlarges in
  place and flips, where Arena shows a flash. The lands tap first, nothing goes
  on the stack for the turning, and an ability that triggers on it goes on the
  stack from the permanent with its new face. One leaving reveals its face
  during its flight, and one that leaves for a hand or a library, where no face
  shows, joins the Revealed Cards as it goes (by-5hcb, by-thod). The lands tap
  and light runs from them to the card. The card flashes orange, is dark for an
  instant in black smoke, and is then the real card in the same place, still
  tapped or untapped as it was. The trigger on turning face up goes on the stack
  as the card flashes, before its new face is lit. Killed, Arena's face-down
  card dissolves as a card back and a "Revealed Cards" panel then shows its face
  at the top left (VBLoMG5n7uQ 58:39.0, VBLoMG5n7uQ 58:39.75, VBLoMG5n7uQ
  58:40.5, I3Te0m1bBFw 29:42.9).
- **A card you may cast from outside your hand.** While you may cast a card from
  your graveyard (flashback, escape, or a permanent that lets you) or from exile
  (Ragavan, Elite Spellbinder, adventures, warp, or plot), it lies at the right
  end of your hand's fan, after the cards in your hand and with exile cards
  after graveyard cards. A gap of about one card's spacing separates these cards
  from the cards in your hand, as in Arena; a crowded fan narrows the gap before
  it would scroll a card out of view or add a row. A card on an adventure wears
  an open-book badge in its top-left corner, a warped card wears a warp badge,
  an airbent card wears an airbend badge, and a plotted card wears the spiked
  wheel of a spur; a card with escape, its own or one that a permanent grants
  it, wears a broken chain, as it does in your hand, in a chooser of graveyard
  cards and on the stack whichever way it was cast; a warped or plotted card
  that cannot be cast until a later turn waits there without the playable
  outline. A graveyard card wears a solid purple outline just outside its edge
  in both tiers, with rising pale violet wisps in Enhanced and a breathing
  violet halo in Baseline. The player asked for the purple outline (Arena marks
  the card only with violet smoke, leaving the cyan outline for whether it can
  be played); dark wisps mark an exiled card in Enhanced (breathing halo in
  Baseline). The cyan outline still shows whether you can play it now. The card
  flies into the fan when it gains permission (or directly from the library when
  exiled with permission) and flies back onto its pile when it loses permission.
  An exiled card that cannot be cast, such as an exiled land, stays in the exile
  pile. A card stays in the fan without the outline while its permission lasts
  but it cannot be played now, as a graveyard land does once the turn's land
  plays are used. A card the opponent may cast or play from their own graveyard,
  such as a land under Icetill Explorer, lies face up at the end of their hand
  row, set apart by the same gap, with the same purple outline and violet wisps,
  and leaves from there when they play it. A card on an opponent's adventure
  lies face up at the end of their hand row too, with its badge and the dark
  wisps, and leaves from there when they cast it. The opponent's other castable
  exile cards stay on their pile. Hovering an exiled card shows "Entered Exile
  this turn." when it entered exile on the current turn, and "May Play Until End
  of Turn" when an until-end-of-turn permission applies. Hovering a playable
  exiled card in your hand fan shows the permission in a tooltip above the
  raised card. When Past in Flames or Emry grants permission from the graveyard,
  the cards fly into the right end of the hand fan wrapped in drifting violet
  smoke over the cyan playable outline. A gap of about a card's width separates
  them from the cards in hand: with Icetill Explorer, Forest and Wasteland from
  the graveyard stand well right of Willowrush Verge. When Ragavan exiles a
  nonland card, it flies from the opponent's library directly to the right end
  of the hand row with dark wisps and the cyan outline; an exiled land stays in
  the opponent's exile pile; hovering a card exiled by the opponent's Ragavan
  shows "Entered Exile this turn." and "May Play Until End of Turn". After
  Expressive Iteration, Inti sits at the right of the hand with dark wisps
  before being cast. A warped Quantum Riddler waits at the right end of the hand
  row in purple wisps until a later turn, and Brazen Borrower waits there after
  Petty Theft resolves with a yellow open-book badge at its top-left until its
  creature half is cast. With Icetill Explorer, the graveyard's lands
  (Wasteland, Forest) join the right end of the hand fan in violet wisps with
  the cyan outline, Wasteland returns there as soon as it is sacrificed, and
  once the turn's land plays are used the lands stay at the end of the fan in
  wisps without the outline. The opponent's playable graveyard lands lie face up
  in violet wisps among the face-down cards of their hand at the top of the
  table, and a land they play from the graveyard leaves from there, turns face
  up large near the middle and drops into their land row. After the opponent's
  Ardenvale Fealty resolves, Virtue of Loyalty flies face up into their hand at
  the top of the table with its badge and amber wisps, and is cast from there as
  an enchantment. A card with escape wears a broken gold chain at its left edge
  below its name: Kroxa and Phlage in the hand, every nonland card in the
  graveyard under Underworld Breach (in the hand fan, on the raised card and in
  the "Choose 3" chooser), and Uro on the stack though it was cast from the hand
  and is sacrificed as it enters. The Escape line of Kroxa and Uro cast from the
  hand is dimmed on the stack. Demonic Tutor, whose escape Underworld Breach
  grants, has no chain once it is on the stack (tovCPHl-gOM 9:07.75, MnhyzykajXw
  31:30.0, MnhyzykajXw 31:44.0, qF4GF-vfc8Y 32:13.0, IHPV6yRaFlk 24:25.5,
  tovCPHl-gOM 15:02.5, IT6nwh6HtYk 6:07.0, 3sEoP_s4DQE 35:47.5, IHPV6yRaFlk
  28:03.8, mO8wiR8IHXU 25:12.5, Q-Hlet3WXig 13:15.7, T83EnnSBzLA 8:50.0,
  EyXrltZ1IBE 6:12, SN9QFe2kM4Y 42:50, SN9QFe2kM4Y 51:31.9, iRr-GeSF0lI 52:33.6,
  iRr-GeSF0lI 52:45.5, LegP5lqmrmY 27:26, G-0349Izc0U 4:58, wF9V0THz2Ms 14:33,
  wF9V0THz2Ms 14:36, 4NAmeM3Eoj4 25:08).
- **A Case.** A Case wears a lamp in the tiles at the lower left of its card:
  dark while the Case is unsolved and gold from the moment it is solved. Until
  then the "Solved" paragraph of its text is dim, on the table and when the card
  is inspected. As the ability that solves it resolves, the light that plays on
  a permanent an effect changes plays on the Case, and nothing moves. A copy of
  a solved Case is unsolved. Both players see all of it. Arena's badge has a
  number until the Case is solved, the count that its condition asks for. Vellum
  does not show that count yet. A Case is an upright card at its controller's
  right, with its art at the left and its three paragraphs at the right. While
  it is unsolved the third paragraph is gray and a yellow badge at the lower
  left has a number, 0 for Case of the Stashed Skeleton when its controller has
  no suspected Skeletons. The "To solve" ability goes on the stack at the
  beginning of the end step. As it resolves the paragraph turns black and the
  number becomes a lamp in the same badge. A Case that is not going to be solved
  puts nothing on the stack (VBLoMG5n7uQ 15:37.0, VBLoMG5n7uQ 21:12.0,
  VBLoMG5n7uQ 21:15.0, VBLoMG5n7uQ 49:48.0, vYdcbVfqAvQ 26:07.0, vYdcbVfqAvQ
  32:15.0).
- **A choice of ways to pay as an effect resolves.** A spell or ability that
  says "you may discard a card or sacrifice a land", or "you may discard a card
  or pay {2}", asks as it resolves. "Choose One" stands over "Click an option
  below to select it.", with a button for each way to pay, worded as the card
  says it, and "Decline". A way that can't be paid has no button, and with none
  left nothing is asked. After "Discard a card" or "Sacrifice a land" the player
  picks the card or the land. As Highway Robbery resolves, Choose One opens over
  Click an option below to select it., with the buttons Discard a card,
  Sacrifice a land and Decline in a column. After the first, Discard a card.
  stands over the table, the cards in the hand are outlined, and Submit counts
  the pick (KjeB9GiU-3c 1:02:17.7, KjeB9GiU-3c 1:02:20.3).
- **A Class's level.** A Class shows which levels it has reached. On the table
  its numbered badges brighten from the first level through the current one, and
  its inspector names the current level. The level changes when the level
  ability resolves, before any triggered ability that gaining it puts on the
  stack. Stormchaser's Talent has a full-height Class face on the right of the
  battlefield. Reached rules sections are dark ink and later sections are gray.
  The inspection callout names the level. The flash on the stack accompanies
  mana payment, and the level changes as the ability resolves (TbrYIs2juCw
  1:00:36.5, 3sEoP_s4DQE 26:30.3, 3sEoP_s4DQE 26:33.7, 5UHzpVvUkfI 59:01.0).
- **A commander in the command zone.** A card in a player's command zone lies
  face up at the end of their hand row, after any cards the row shows from their
  graveyard or exile. Your commander glows there when you can cast it, and you
  cast it as you would a card in your hand: it lifts, flies to the stack and
  resolves onto the battlefield with the moves a spell from hand makes. When
  your commander dies or is exiled, the prompt "Move your commander to the
  command zone?" opens at once over Take Action and Decline, and Take Action
  flies the card from the pile it went to back to the end of your hand row. When
  a move would put your commander into your hand or library instead, the prompt
  is "Put {card} in the command zone or in your hand?" over Hand and Command, or
  "... or in your library?" over Library and Command. Brawl shows the commander
  as a glowing card in the player's hand row with its printed cost, and no
  command zone pile. Casting it is the cast of a card from hand. When it dies,
  "Move your commander to the command zone?" opens at the centre of the table
  over Decline and Take Action, and after Take Action the card is back in the
  hand row. A library tuck asks "Put Sheoldred, the Apocalypse in the command
  zone or in your library?" over Library and Command, and a bounce "... or in
  your hand?" over Hand and Command (woCWwYZ7hcs 16:50.0, woCWwYZ7hcs 17:32.0,
  woCWwYZ7hcs 16:47.5, woCWwYZ7hcs 16:49.5, LnC4VDdzG6E 49:07.0, LnC4VDdzG6E
  49:39.5).
- **A companion.** The opponent's revealed companion has a paw and its name at
  the top left, from opening hands onwards. Hover to see the card and its Public
  Information and Chosen Companion reminders. On the phone, tap the line to
  inspect the card. The companion line takes the place of the title below the
  opponent's name (3SEgIYXJgdQ 5:52.0, 6aai5sMxV1o 4:20.0, \_IBqPx0gcag 5:05.0).
- **A conditional alternative cost.** Where a conditional alternative cost is
  offered alongside the ordinary cast, the casting chooser shows the ordinary
  face without the alternative-cost paragraph. The alternate face keeps that
  paragraph, puts the alternative mana cost in the cost corner, and reads "Cast
  With" over "Alternate Cost". If the condition fails, the cast proceeds with
  the ordinary cost and the chooser has no alternative to offer. Only the player
  casting sees the chooser. Force of Negation has two copies in Choose One. The
  ordinary copy omits the exile paragraph and the alternate copy has {0}. On
  selecting the alternate copy, Arena asks "Exile a blue card." On the caster’s
  own turn Force of Negation goes straight to the stack and the caster pays
  mana. Across the table the viewer sees a spell on the stack, as also seen for
  Once Upon a Time and Snuff Out (9-iWvWANENU 38:06.0, EyXrltZ1IBE 14:06.5,
  9-iWvWANENU 16:56.5, xc8o0M3H124 41:41.0, ESfG6j5tDn8 5:30.0, 3sEoP_s4DQE
  18:40.5).
- **A copy on the stack.** A spell copy grows into place on the stack. Its edges
  have a blue haze while it is there. A player who can choose a new target can
  press Decline to keep the original target. A spell copy grows into place with
  a blue haze and bright motes at its edges. For a player's target, the prompt
  says "Target a player." with Decline and Submit 0. The top copy fades as it
  resolves, exposing the next one (3SEgIYXJgdQ 44:51.5, G-0349Izc0U 10:59.5,
  tovCPHl-gOM 15:54.0).
- **A cost to enter.** A permanent spell that enters only if its controller pays
  asks as it resolves: "(Mox Diamond) Discard a land card?" over the hand, with
  Decline and Submit 0, the lands outlined. Declining, or having no land to
  discard, puts the card into the graveyard without it entering. Mox Diamond is
  held at the right, then the heading "(Mox Diamond) Discard a land card?" shows
  with Decline over Submit 0 and the hand's lands outlined; a picked land turns
  the button to Submit 1. The Mox then enters, and the land goes to the
  graveyard. The declined case was not filmed (bJQDi6NIrZA 23:29.0, bJQDi6NIrZA
  57:20.5).
- **A countered spell.** It leaves before the spell that countered it (by-kxyq).
  The countered spell crumbles in place under the counterspell, which stays
  until the debris is gone and then fades, 0.5 to 0.9 s later. A spell that is
  exiled by the counter disappears into a vortex, followed by a flash at exile
  before the counterspell leaves (I3Te0m1bBFw 39:50.0, IEXcjBn3BXk 51:35.0,
  9-iWvWANENU 46:32.85, 9-iWvWANENU 46:33.97).
- **A creature that enters attacking.** A creature put onto the battlefield
  attacking what another creature attacked, as ninjutsu puts it, asks nothing:
  the returned attacker vanishes to its owner's hand, the creature flies from
  the hand and lands tapped at the end of its controller's creature row, and an
  attack line to a planeswalker moves from the returned creature to it. The
  opponent sees the card held up in Revealed Cards while its ability waits.
  After the cost's pick, a white puff takes the returned attacker to hand, then
  Kaito lands tapped at the right end of the creature row with the attack
  chevron and no question. On the opponent's side the card shows in Revealed
  Cards at the top left while the ability resolves (0VsYGs88NXA 27:58.0,
  0VsYGs88NXA 28:01.0, SswBO8aOOgc 33:09.3).
- **A finished ability.** It is removed at once, with no fade (by-c8b).
- **A land that is a creature.** A land that becomes a creature, such as an
  activated Mutavault, slides from the lands row into the creatures' row when
  the effect starts, with its power and toughness in its lower-right corner and
  no other mark. It taps for mana from there. When the effect ends, as the turn
  ends, it slides back to the lands row and piles with its twins again under
  exception 5. The land leaves its land row as its ability resolves and stands
  in the creature row beside the other creatures, showing its power and
  toughness at the lower right; it attacks from there. As the turn ends it is
  back in the land row, before the next turn's banner. The opponent's lands do
  the same at the top of the table (0VsYGs88NXA 41:22.0, GMOLhMTuijg 16:01.0,
  GMOLhMTuijg 16:06.0).
- **A land with changed land subtypes.** When a continuous effect changes a
  land's subtypes on the battlefield, such as Magus of the Moon or Harbinger of
  the Seas replacing nonbasic lands with Mountains or Islands under CR 305.7, or
  Urborg, Tomb of Yawgmoth adding Swamp, the affected land wears its effective
  land subtypes on its card note bar across the top of the card, updates its
  printed type bar over the scan, and shows the effective type line and
  intrinsic mana text in the inspector. A basic land whose type an effect
  changes, such as a Mountain under Glaciers, shows it the same way, its frame
  taking the color of the new type, and a snow land keeps the word Snow in its
  type line. A land that keeps its type but makes other types of mana, such as
  an Island under Infernal Darkness, wears the symbols of that mana on the same
  note bar, the inspector lists its mana ability as it works now below the
  printed text, and lands that make different mana aren't piled together.
  Unaffected lands stay unchanged, and the cue disappears as soon as the effect
  ends. Under Blood Moon or Magus of the Moon, nonbasic lands on both sides
  change their frame border to red while basic lands stay unchanged; hovering an
  affected nonbasic land shows the type line "Land - Mountain" and the mana
  ability "{T}: Add {R}." in place of its printed abilities. Under Harbinger of
  the Seas, nonbasic lands change their frame border to blue while basic lands
  stay unchanged (GMOLhMTuijg 12:15.0, 1y3mXeCC8tw 19:48.5, Jid9FrYiQSs 6:38.0,
  Ho50lkx10Zc 42:09.0).
- **A library search that may find one card.** A library browser that can find
  one card or none is headed "Choose Up To One". The instruction under it says
  "({source}) Search for {what}." when it can name both the source and the kind
  of card. Decline takes none, and Submit takes the selection. The library's
  cards lie in one fan of full-size cards. A phone narrows them by up to a
  quarter where that shows every card. A fan with more cards than fit scrolls
  sideways, and the cards scrolled past either end stack at that end, each
  showing an edge, instead of being cut off; a stacked card is pressed once it
  is scrolled out of the stack. On the desktop a slider lies under a fan that
  scrolls: a thin line centred under the fan, about four tenths of its width,
  with a pill on it that shows two arrows and stands as far along the line as
  the fan is scrolled. Dragging the pill, or pressing the line, scrolls the fan,
  and scrolling the fan any other way moves the pill. A phone draws no slider,
  since it has no room for one between the fan and the prompt's question, and a
  finger drags the fan itself. Only the searching player sees the browser.
  Players pay life and sacrifice Prismatic Vista, Flooded Strand, Misty
  Rainforest or Verdant Catacombs before the browser opens. The acting player's
  browser highlights eligible lands, including Volcanic Island for Misty
  Rainforest. The opposing player sees the life change, the sacrifice and the
  land that enters. A Demonic Tutor search holds up the whole library in one fan
  of full-size cards, turned more toward its ends, with a slider under it; the
  cards past either end of the fan lie stacked at that end, three edges showing,
  and the stack at the right lies under its top card (0VsYGs88NXA 26:50.0,
  3SEgIYXJgdQ 30:05.0, AhTcvQ-lQQQ 12:31.5, 2VW6ZzmS8U4 9:38.5, 3SEgIYXJgdQ
  21:20.5, s8bAMcK1U9c 6:48.0, 9-iWvWANENU 6:41.0, 9-iWvWANENU 5:50.0,
  3sEoP_s4DQE 43:46.5, jD7VqaT8VC8 57:03.5).
- **A library while its owner scries.** In the Enhanced tier, while a scry,
  surveil or explore prompt holds a library's cards up, a glow lies over that
  library's pile: a symbol breathing over the top card, which is an eye for a
  scry or surveil and a compass rose with four points for an explore, pale blue
  ghost-line wisps rising from it, and a polar wave that leaves the card's
  outline every half second or so. When the prompt closes, a flash, a shock ring
  with spokes and thrown motes burst from the pile for 0.65 s. The Baseline tier
  draws one pale halo while the prompt is up and no burst. The compass fades out
  during the burst. It has the scry glow's colors and leaves out the letters of
  Arena's. Surveil has no symbol of its own: apart from explore, every prompt
  that holds cards from a library in boxes shows the scry glow. Arena shows a
  symbol, blue wisps and a polar wave over the library while a scry or surveil
  prompt is up, and ends it in a burst (`Bucket_Card.MultistepEffects_FX` Start
  and End, `Ability_SubCategory` 15 for scry, 11 for surveil, 8 for explore).
  For an explore the symbol is a gold compass rose with the letters N, E, S and
  W at the card's edges, and it fades about a second after the answer
  (UrGalw_f35w 24:33.5, UrGalw_f35w 43:24.5, dozRqzCdFbc 30:04.5).
- **A line from an ability to its source.** It is always shown while the ability
  is on the stack, thin and faint as Arena draws it, and hidden during a prompt.
  A heavy arrow is not that line (by-wkr, by-afh, by-110h).
- **A may-fight question.** An ability that may have a creature fight asks its
  controller after the target is chosen: "Have Kraul Harpooner fight that
  creature?" with Take Action and Decline. A target of "up to one" is chosen
  first with Submit 0 offered. Kraul Harpooner's trigger asks "Target up to one
  creature you don't control with flying." with Submit 0, then "Have Kraul
  Harpooner fight that creature?" with Take Action and Decline (kvVLJ_cS_KE
  1:53.0, kvVLJ_cS_KE 1:56.0).
- **A mulligan's hand.** The opening's own hand drops out of the screen's foot
  in about 0.17 s as soon as the player takes the mulligan, fading as it goes,
  and the title and coin stay where they are. About 0.1 s after it has gone, the
  new hand rises from the screen's foot into the opening's fan in about 0.27 s,
  and Keep and Mulligan come back with it. The opponent's mulligan shows only in
  the line under the opening's title, and their cards on the dimmed table go and
  come back in place. The fan collapses to the screen's foot and is gone 0.1 to
  0.2 s after the click; the dimmed opening stays empty for 0.03 to 0.2 s; the
  new hand rises from the foot's middle as a pile and spreads into the fan in
  0.1 to 0.25 s, and the buttons return about 0.5 s after the click. The
  opponent's mulligan is only the line under the title, "Your opponent has taken
  1 mulligan" and "Your opponent is choosing whether to keep 6 cards or to
  mulligan." (kQSea5k5YQs 27:40.6, f3lG55afpgI 9:32.6, 0VsYGs88NXA 54:16.15,
  kQSea5k5YQs 20:13.0).
- **A mythic rare spell on the stack.** In the Enhanced tier, a mythic rare
  spell is ringed in a looping aura in its colors from the moment it starts its
  flight to the stack until it leaves: a soft glow hugging the card's edge that
  drifts upward in wisps, faint slow rays, a thin shockwave that leaves the edge
  every few seconds with its red and blue split apart, sparks and dust motes
  rising past the edges, and a four-point star flare that travels round the
  outline. The card's face stays clear. As the spell resolves or is countered,
  the outline flares and a card-shaped shockwave, a ring of rays, a star flare
  and thrown sparks burst from it for up to 0.55 s, riding on the card as it
  goes. The color follows the effects palette
  (`data/client/effects/palette.json`): violet for black, blue, white, red,
  green, gold for more than one color and pale silver for colorless. The
  Baseline tier rings the card in two breathing halos in its colors instead, and
  draws no burst. Abilities of mythic rare permanents get no aura yet. Arena
  outlines a mythic rare spell on the stack in a looping colored aura with rays,
  a chromatic shockwave, sparks and dust motes
  (`VFX_Stack_Mythic_Tier2_loop_LUT`, chosen by rarity alone as the card moves
  to the stack), and bursts it as the card moves off the stack
  (`VFX_Stack_Mythic_Tier2_outro_LUT`). Sheoldred, the Apocalypse glows violet;
  Ugin, Eye of the Storms, which is colorless, is wrapped in pale smoke
  (9-iWvWANENU 28:46.0, 0VsYGs88NXA 1:11:36).
- **A permanent that is not yet a creature.** A permanent counting down its
  impending cost is dimmed in the noncreature row beside the lands. Its round
  badge shows its time counters. Its creature stats and place in the creatures'
  row appear on the counter step that makes it a creature. An enchantment that
  becomes a creature also shows its power and toughness beside the lands before
  it slides into its controller's creature row. A creature card that is not a
  creature for any other reason, such as Hydro-Man, Fluid Felon while he is a
  land, also shows no power and toughness, and the ones printed on its face are
  covered. The smaller, dark permanent with an impending counter stands to the
  right of the lands, away from the creatures, from both seats. Its stats appear
  as the last counter comes off, and it slides into the creatures' row
  (6aai5sMxV1o 5:10.5, EyXrltZ1IBE 3:10.0, G-0349Izc0U 5:16.1).
- **A permanent that skips its next untap.** A permanent that will not untap
  during its controller's next untap step, because an effect said so or because
  it was exerted, wears a chain badge in its top corner, beside the lock when it
  has one. The badge is the corner badge the lock and the monstrous claw marks
  use. It leaves when the untap step passes over the permanent. An exerted
  Glorybringer is tapped with a blue chain wrapped across the middle of the
  card. The chain stays while the card is tapped, and the card is upright
  without it after the untap step. Vellum draws a chain icon in the corner badge
  row instead of a chain across the card, to keep card faces readable and to
  reuse the badge code (3sEoP_s4DQE 26:27.0, 3sEoP_s4DQE 26:31.0, 3sEoP_s4DQE
  27:30.0).
- **A permanent's chosen value.** A permanent shows the value chosen as it
  entered on one line of its card, for both players, for as long as it stays.
  The anchor word of a Siege, such as "Sultai", is one of these values. Its
  inspection panel shows "Chosen:" and the value. For a player it shows "Chosen
  player:" and the same name as the avatar, relative to the viewer. As Windcrag
  Siege or Hollowmurk Siege reaches the table, the chosen word appears in a dark
  speech bubble over its controller's avatar, fades after a few seconds, and is
  not written on the card. Vellum writes the word on the card so that two Sieges
  with different words can be told apart (nvFECVD1Sfg 56:12.5, 4_5h98ZoL50
  1:09:32.5).
- **A planeswalker that becomes a creature.** While a planeswalker is also a
  creature, as Kaito, Bane of Nightmares is on his controller's turn, it stands
  in the creatures' row with its power and toughness on its plaque and its
  loyalty in the first disc down its right edge, below the name bar. When it
  stops being a creature it slides to the other permanents' row as the turn
  changes, and back again on its controller's next turn. Kaito, Bane of
  Nightmares as a 3/4 Ninja sits among the creatures with "3/4" at the lower
  right and his black loyalty shield at the upper right edge below the name bar,
  for the player and for the opponent. On the opponent's turn he moves to the
  planeswalker spot at the table's right, showing only his loyalty, as the turn
  banner plays (0VsYGs88NXA 31:16.0, 9-iWvWANENU 13:52.0, 0VsYGs88NXA 57:07.0).
- **A player losing the game.** When a game ends with a loser, from both seats,
  the table is left in view for the game-ending dwell before the result covers
  it. The defeat burst plays over the loser's orb at the dwell's start
  (blue-white after a draw from an empty library), and from 0.25 s into the
  dwell the loser's orb and life total go dark over 0.5 s and stay dark, as the
  ended game stays on the table when its result is put aside. The darkened orb
  wears no turn or decision glow. The spell or ability that ended the game stays
  on the stack through the dwell and leaves only as the result appears. Baseline
  draws the burst from flat layers and darkens the orb the same way. Vellum's
  dwell lasts 1.6 s where Arena's lasts about 3 s. Red beams converge on the
  loser's avatar, which bursts with a red flash and throws debris over about
  half a second; the avatar and its life total are dark from then on. The spell
  or triggered ability that ended the game stays on the stack until the result
  display begins about 3 s after the burst (XQi0k3X_Zu0 15:08.75, XQi0k3X_Zu0
  15:12.25, UrGalw_f35w 38:04.0, UrGalw_f35w 38:06.5).
- **A player's counters.** A player's counters stand to the right of their life
  total. Energy has a lightning symbol and a count. Poison has a black droplet
  rimmed in green, drawn as a droplet glyph in Vellum's icon style, and a count
  to its right, and stands beside the energy badge, which stays closest to the
  orb. Each other kind uses the same badge with an abbreviated name. The phone
  puts the counters beside the life total in its resource area. Inspecting the
  life orb names the counters, and for poison gives Arena's words: "Poison
  Counter", "A player with ten or more poison counters loses the game." Both
  seats show the same dark lightning badge to the right of the life orb, with
  the count at the lower right. The symbol is over twice as tall as the count.
  The count changes as an energy streak reaches its destination. Poison is a
  black droplet with a green rim and the count beside it, about 210 pixels right
  of the orb's center in a 1920-wide frame and level with the life total. It
  appears with a green burst from the right as combat damage with toxic or
  infect is dealt, and the hover panel names it "Poison Counter" (2VW6ZzmS8U4
  28:51.0, bJQDi6NIrZA 20:47.0, g_Oit-lEcs4 12:29.5, GMOLhMTuijg 15:58.5,
  GMOLhMTuijg 16:04.0, GMOLhMTuijg 21:17.5).
- **A private look that may reveal a card.** A look at the top cards of your own
  library that may reveal one card a filter describes and put it into your hand,
  as Narset, Parter of Veils' −2 does, opens "Choose One" over "Reveal {what}?",
  with the cards fanned over the shaded table, the ones the filter accepts
  outlined, "Submit 0" and "Decline" below and View Battlefield at the upper
  right. Inspecting one of the cards shows "Private Information" under it, over
  "Only you can see this card. It's hidden to your opponent." The rest go to the
  bottom with no question. Narset's −2 opens Choose One over Reveal a
  noncreature, nonland card? with the eligible cards outlined in cyan, Submit 0
  and Decline. Hovering a card enlarges it and shows Private Information, Only
  you can see this card. It's hidden to your opponent., beside it (yvNZVakbnrQ
  26:06.0, yvNZVakbnrQ 34:29.0, yvNZVakbnrQ 34:30.5).
- **A protected player.** Protection from everything puts a gold shield around
  the protected player's life orb. Enhanced flashes as the shield appears, then
  light moves along its rim. Baseline draws a still outline. The frame clears
  when the protection ends. Inspecting the life total shows "Protection from
  Everything". The desktop tip also shows the ability's reminder text. The
  protected player gets no eligible mark when a spell or ability asks for a
  target. A translucent gold shield flashes into place around either avatar as
  the trigger resolves and stays until their next turn. The shield clears in one
  frame. A tooltip on the card names the ability "Protection from Everything"
  (xc8o0M3H124 10:24.78, 9-iWvWANENU 27:31.02, Q-Hlet3WXig 5:50.01, uzg_P976qhc
  42:16.42, uzg_P976qhc 42:19.5).
- **A question that asks for energy.** A resolving ability that lets a player
  pay energy asks "Pay {E}{E}?" across the middle of the table, with one symbol
  for each counter up to four, over Decline and Take Action, the primary button.
  No energy, or more than four, is the number and one symbol: "Pay 6 {E}?".
  "Unless you pay {E}" is asked in the same words. There is no Cancel. The
  opponent sees the ability and no question. A player who can't pay is asked
  nothing. When the player accepts, energy streaks from their badge to the
  ability on the stack and the count in the badge falls. The ability leaves once
  the streak has landed. Hexgold Slith's attack trigger asks "Pay {E}{E}?" and
  Electrozoa's trigger "Pay {E}?", between the two rows of creatures, with
  Decline above Take Action at the lower right. The ability's card stands on the
  stack at the right. After Take Action a blue streak curls from the badge to
  the ability's card in about a third of a second, the badge counts down as it
  arrives, and the card is gone in a blue flash about a quarter of a second
  later. An opponent's payment for Static Prison shows the same streak from
  their badge, with no question (Tg8DchnuSjE 22:57.0, Tg8DchnuSjE 29:30.0,
  Tg8DchnuSjE 35:23.5, Tg8DchnuSjE 24:20.5).
- **A reduced cost.** A card in its owner's hand shows in its cost corner what
  casting it would cost now, after reductions such as affinity for artifacts,
  and the cost falls as the count rises. The card stays its scan: the current
  cost is drawn on larger mana symbols over the printed cost corner, never as a
  redrawn card. Paying for it asks for that cost. Thought Monitor in hand beside
  artifacts shows {1}{U} in its corner instead of {6}{U}. Casting it with more
  artifacts asks "Pay {U}." With It That Heralds the End on the battlefield,
  Devourer of Destiny in hand shows {4}{C}{C} instead of {5}{C}{C} (hLEgbzXzmhM
  8:05.0, hLEgbzXzmhM 8:09.5, hLEgbzXzmhM 39:45.5, FHDdnadkX70 8:22.0).
- **A saddled Mount.** A Mount that has been saddled this turn wears a saddle
  badge in its top-left corner, beside the lock, chain, earthbend and monstrous
  badges, until the turn ends. A saddled Caustic Bronco wears a golden saddle
  badge in its top-left corner while saddled, including as it attacks
  (3sEoP_s4DQE 54:09.5, 3sEoP_s4DQE 54:10.0).
- **A Saga's chapters.** A Saga shows its chapters down the left edge and its
  lore count on the right. The current chapter stands out. Each chapter ability
  shows its numeral at the foot of its stack card. A Saga that is a creature
  stands in the creature row with its power and toughness box at the lower
  right, its lore count first among the counters at the right edge above that
  box, and its chapters at the left edge, and it attacks and taps as any
  creature does. The battlefield card emphasizes the rules text for its current
  chapter. The stack ability shows a Roman numeral centered at its foot. Fable's
  chapter II asks "Discard up to two cards?" with "Decline" and "Submit 0".
  Urza's Saga stands among its controller's lands and taps like one; hovering it
  shows the card with "2 Lore Counters" beside it. When an opponent's chapter
  III triggers, the watching player sees its stack card with the numeral III at
  its foot and then the card it found arrive. Summon: Knights of Round stands in
  the creature row with its power and toughness box at the lower right and its
  lore count on a disc at the right edge, just below its name. It shows no
  chapters on the permanent (9NBkUDWlVXc 35:05.0, GMOLhMTuijg 6:15.0,
  GMOLhMTuijg 6:26.0, IT6nwh6HtYk 16:49.0, IT6nwh6HtYk 17:39.2, FHDdnadkX70
  39:38.0, SswBO8aOOgc 51:32.5, gIhJjyoJ0_M 28:12.0, mO8wiR8IHXU 38:48.5).
- **A Saga's scroll.** As a Saga's chapter ability goes on the stack, a closed
  parchment scroll flares up at the left of the table in the Saga's color and
  unrolls from its middle, in about 0.7 s, with the Saga's art and its chapters'
  numerals, after the lore count and the current chapter have changed on the
  card. The numeral of the chapter on the stack is gold and the others are dark;
  Arena prints them alike. The scroll stays until the ability leaves the stack,
  and then burns away from its edges under tendrils of the Saga's color, which
  leave long streaks, in about 0.8 s. Both players see it. A Saga that has left
  the battlefield keeps its scroll. Two abilities of one Saga share one scroll
  with both numerals bright. With several Sagas the scroll is the topmost
  chapter ability's, also under another spell, and the next one unrolls when the
  first has burnt. On a phone too it stands at the left edge, in the free place
  nearest the hand. It covers no card, prompt, text or button, is drawn smaller
  where there is little room, and is left out where there is none. Baseline and
  reduced motion fade it in and out. When chapter I of Summon: Knights of Round
  triggers, the permanent flashes, and two closed rolls of parchment appear at
  the left of the table under tendrils of green fire. They part from the middle
  and show columns of writing with the numerals I, II and III in one dark ink,
  and then the art burns into the empty panel beside them, about 0.8 s after the
  first fire. The scroll is as tall as the table and covers the lands there. It
  stays while the ability is on the stack. Then the tendrils return, holes open
  in the parchment, the last scraps go within 0.4 s, and long level streaks fade
  in about 0.4 s more. Summon: Esper Maduin's does the same. The fire is the
  same pale green for these two and for Ifrit, Warden of Inferno, a red Saga
  (9NBkUDWlVXc 26:35.7, 9NBkUDWlVXc 35:02.4, lWgUE2pJg7o 26:49.0).
- **A search of three zones that exiles.** A search of a player's graveyard,
  hand and library whose cards are exiled, as Surgical Extraction's, opens one
  browser headed "Exile": every card it can find, from all the zones searched,
  lies in one fan sorted by name, with no zone tabs. "Done" answers with the
  cards picked, any number, none included. The other player sees only the cards
  that leave for exile. Surgical Extraction, cast at instant speed on the
  opponent's turn, opens a browser headed "Exile" over the shaded table about 13
  s after the cast, once the spell resolves. About nine cards fan in the middle
  with a slider under them, and one "Done" button sits under the fan. There are
  no tabs. The recordings hold only this one instance, so how the zones are told
  apart and whether the fan holds only the cards that can be chosen is not seen
  (tovCPHl-gOM 40:24.0, tovCPHl-gOM 40:28.0).
- **A shuffle.** When a library is shuffled, a dark swirling puff of dust rises
  over the library pile for about 0.7 s. A dark smoky dust puff with pale specks
  expands over the library pile for about 0.7 s (XQi0k3X_Zu0 17:14.0,
  3SEgIYXJgdQ 15:34.0, TbrYIs2juCw 1:01:49.0).
- **A target in either graveyard.** Each graveyard tab shows the cards in its
  pile and marks the eligible targets. Picks stay selected when the other tab is
  shown. On portrait phones, the tabs sit below the fan, beside the stack. While
  the spell or ability is on the stack, the card it targets lies on top of its
  graveyard's pile for both players, and the arrow ends on that card. The pile
  returns to its own order once nothing on the stack targets the card. Choose
  One opens on Opponent Graveyard over the shaded table. The two tabs sit to the
  left of the fan, with the open tab filled. Every card of that graveyard can be
  read and legal targets have an outline. A click on the one target closes the
  chooser and an arrow connects the stack entry to its graveyard. About half a
  second later the targeted card appears on top of the pile, a little lower than
  the card it covers, and the arrow ends on it. It stays there until the ability
  resolves (WQiYBv23buw 35:54.3, WQiYBv23buw 35:55.5, 2VW6ZzmS8U4 6:13.7,
  2VW6ZzmS8U4 4:37.2, 0VsYGs88NXA 39:47.5).
- **A target with ward.** Choosing an opponent's permanent with ward as the
  target of the player's spell or ability asks first, as the own-target warning
  does: "Are You Sure?" over "This target has Ward. Your spell will be countered
  unless you pay the Ward cost.", answered Yes or No. No takes the pick back and
  the target prompt returns; Yes aims the spell at it. The question waits for
  the answer, with no timer. On the phone, its two lines stand in the pill clear
  of the cards. Sink into Stupor's target prompt is replaced by "Are You Sure?"
  with the ward sentence under it and Yes and No, as Ulamog, the Defiler is
  clicked. No brings back "Target a spell or nonland permanent an opponent
  controls."; the second time, Yes puts the spell on the stack and the ward
  trigger follows (kQSea5k5YQs 9:41.5, kQSea5k5YQs 9:52.0).
- **A Vehicle.** A Vehicle on the battlefield uses the noncreature row while it
  is not a creature. Its power and toughness are grey there. They turn dark as
  it joins the creature row and grey again as it returns. An attack chevron
  indicates a declared attack. When crew resolves a brief flash and ring travel
  with the Vehicle. Rangers' Aetherhive shows 3/5 and Reckoner Bankbuster 4/4 in
  grey before they are crewed. The Copter moves beside the creature that paid
  for crew and shows 3/3 in black. The red chevron first appears when the
  Vehicle attacks (4KQXE9AfCUs 27:44.0, E5Hzcz9AWLk 50:36.0, UrGalw_f35w
  57:13.5, UrGalw_f35w 57:14.5, 5UHzpVvUkfI 17:53.0).
- **A ward trigger and its payment.** The ward trigger goes on the stack over
  the spell it threatens as the source's ability card, its text the ward line
  ("Ward—Pay 2 life.", "Ward {4}"), with no arrow or link between the trigger
  and the spell. The targeting player is asked to pay as it resolves: mana as a
  counterspell's tax ("Pay {4}." with Auto Pay and Decline), life as "Pay 2
  life?" with Pay 2 Life and Decline, a discard as "Discard a card?", and a
  sacrifice as "Sacrifice two permanents?" over the battlefield with the
  permanents that qualify outlined, Decline over Submit 0. The ward's controller
  watches the trigger on the stack while the other player decides, and sees
  their life drop when they pay. Ulamog's "Ward—Sacrifice two permanents." sits
  over Sink into Stupor, then "Sacrifice two permanents?" outlines the caster's
  permanents with Decline and Submit 0, Submit 1 once one is picked. Hexing
  Squelcher's "Ward—Pay 2 life." sits over Galvanic Discharge for two to three
  seconds from the ward controller's seat, and the opponent's life drops from 18
  to 16 when they pay (kQSea5k5YQs 9:53.5, kQSea5k5YQs 9:56.0, FGsR_FGChOU
  28:46.5, wF9V0THz2Ms 23:40.5).
- **A waterbend cost on the stack.** From the moment its cost is asked for until
  it resolves, a spell or ability with a waterbend cost is ringed with water.
  Two clear blue bands take turns behind its card or plate: one enters at the
  right and sweeps over the top to the left side, then the other enters at the
  right and sweeps under the bottom to the left side, and the pair comes round
  every 1.6 s. As an ability resolves its plate goes at once, and a spell's card
  goes as any other does. A thick wave with white foam curls round the left of
  where it stood and breaks into drops at the upper right, over 0.85 s, while
  play goes on. One that is countered leaves no wave. The Baseline tier rings
  the card or plate in two breathing blue outlines, and one blue ring expands
  from it as it resolves. Two translucent bands of water sweep behind the plates
  of Giant Koi and Katara, Bending Prodigy from right to left, one above and one
  below, about 1.6 s apart. The plate vanishes and a cartoon wave with white
  foam curls round the left of its place, from the lower right to the upper
  right, for about 0.8 s (Z7v8MeRXmR0 5:43.7, Z7v8MeRXmR0 6:41.6, Z7v8MeRXmR0
  6:44.0, Z7v8MeRXmR0 7:29.5, Z7v8MeRXmR0 7:31.2).
- **Abilities gained and lost.** A permanent wears a small light-blue tile at
  its lower left for each ability it gained, such as flying, hexproof,
  indestructible or defender, and for "can't attack" and "can't block" from an
  Aura, an Equipment or a resolved effect. A keyword it prints and has lost
  wears a grey tile with a red stroke across the icon. Tiles that don't fit
  beside the power and toughness go in a row above. A tile leaves when the
  change ends. Permanents pile together only when their tiles are the same. When
  Freestrider Aces gives a creature first strike and vigilance, two light-blue
  square icons appear at the card's lower left, left of its power and toughness,
  and stay through combat. Zack Fair's indestructible shows the same way as one
  light-blue shield. Arena also shows an icon for each printed ability, because
  its table cards show no rules text. No recording we read shows a creature
  losing a printed keyword. Vellum's table cards print their keywords, so only
  what differs from the print is marked, and a lost one is struck through
  because the card still prints it (VXnx3DA7NkQ 36:31.0, SKdweFR8E9s 1:09:33.0).
- **Additional costs.** A chooser that lowers the mana to pay (Delve) opens
  before mana taps, over every card of the graveyard, titled "Delve" with "Each
  card you exile from your graveyard pays for {1}" under it, and with "Submit"
  and "Cancel"; a sacrifice cost is chosen after the lands tap, as "Sacrifice a
  land." over Cancel and Submit 0 (Crop Rotation). The permanent pressed is lit
  as selected, and Submit 1 sacrifices it. A sacrifice that an effect asks for
  has no Cancel and is answered by the press alone (by-jqd). Treasure Cruise's
  Delve chooser opens before any land taps and lays out the whole graveyard face
  up under its "Delve" title and subtitle, with a dim "Submit 0" and "Cancel";
  Natural Order's lands send their mana, then "Sacrifice a green creature."
  opens. Uro sends mana before the five-card escape chooser; Psychic Frog puts
  its ability on the stack before its three-card graveyard chooser. Sweettooth
  Witch's Food and every bargained permanent turn orange when pressed and leave
  a moment later, once Submit is pressed. Archon of Cruelty's effect takes the
  creature as it is pressed (5UHzpVvUkfI 47:31.0, RwKoGGUmw2k 39:26.0,
  RwKoGGUmw2k 1:07:02.25, T83EnnSBzLA 8:57.7, 9-iWvWANENU 34:25.7, s8bAMcK1U9c
  7:32.0, y1U1ASq94mY 17:45.0, LegP5lqmrmY 1:06:53.5, SswBO8aOOgc 46:37.0).
- **Airbend.** As airbend resolves, rings of wind circle the permanent, which
  then turns up whole, lifts, tilts and flies off with a white streak behind it,
  in about 1.4 s. Several leave together. A card you own lands at the right end
  of your hand's fan, and an opponent's card on their exile pile, where Arena
  flies it to the edge of their hand. A token fades out at the top of its lift,
  and a land ends on the pile. A spell airbent from the stack leaves the same
  way, from its place there, and does not break up as a countered spell does.
  While the card may be cast from exile it wears a badge of two curling lines of
  wind in its top-left corner, shows its owner what casting it costs now, and in
  the fan its hover shows "Airbend" with its reminder above the raised card. An
  opponent sees the badge and no cost. It leaves for the stack with a short
  burst of the same wind. White rings close round the permanent, the whole card
  appears, lifts and swings to its owner's side of the table with a ribbon of
  wind behind it. The player's own Appa, Steadfast Guardian lands at the right
  end of the hand, wears a gold badge of three spirals, shows its cost above it,
  and leaves for the stack in a burst of white wind. The opponent's card ends
  beside their portrait. The reminder panel reads "Airbend" over "To airbend a
  permanent or card, exile it. If a card is exiled this way, its owner may cast
  it from exile by paying {2} rather than paying its mana cost." (VD56jU2JIbo
  1:44.0, VD56jU2JIbo 9:11.5, VD56jU2JIbo 9:38.0, VD56jU2JIbo 9:39.2,
  VD56jU2JIbo 16:55.5).
- **An ability with a reduced activation cost.** The ways chooser shows the land
  face and the Channel ability as separate choices, with Channel above the
  ability. The ability text shows its current activation cost. The other player
  sees the ability on the stack. Boseiju, Who Endures opens Choose One with the
  land face at left and an ability with the label Channel above it at right. The
  mana symbols are in the first line of the ability text. The other player sees
  the ability on the stack and its target (RwKoGGUmw2k 36:22.5, yvNZVakbnrQ
  28:16.5, xc8o0M3H124 32:44.5).
- **An ability word's progress.** Inspecting a permanent shows its ability word,
  when it has one, with the current count and the threshold. A count of distinct
  card types also lists the types, using the graveyard the ability refers to.
  The card preview shows Delirium 0/4 for an empty graveyard, Delirium 1/4
  beside one card type, and Delirium 4/4 beside four types. No recording shows a
  count for Metalcraft: the text read from the Mox Opal and Galvanic Blast games
  has only the rules text (3SEgIYXJgdQ 36:25.5, AhTcvQ-lQQQ 2:18.5, y1U1ASq94mY
  24:41.0).
- **An adventure on the stack.** A spell cast as an adventure shows the card's
  full frame on the stack with its adventure box highlighted, its permanent half
  dimmed, and an open-book badge in its top-left corner. The same card cast as
  its permanent wears the badge too, as does an Adventure card in your hand. An
  enchantment with an Adventure, such as Virtue of Loyalty, looks the same as a
  creature with one, without a power and toughness box. The adventure box leaves
  out the reminder about exiling the card. When Petty Theft is cast onto the
  stack, Arena shows the full Brazen Borrower card with the Petty Theft
  adventure box on the left and a glowing yellow open-book badge at the card's
  top-left corner. Virtue of Loyalty shows its Ardenvale Fealty box the same way
  when an opponent casts it. Cast from exile as an enchantment, it wears the
  badge again and its adventure box is dimmed instead. An Adventure card in the
  hand wears the badge, and none of these boxes prints the reminder (3sEoP_s4DQE
  57:37.5, SN9QFe2kM4Y 42:47, iRr-GeSF0lI 52:30.5, iRr-GeSF0lI 52:46,
  LegP5lqmrmY 27:22, LegP5lqmrmY 37:58).
- **An arrow to the pointer.** While a target is chosen, an arrow runs from the
  spell or ability that asks to the mouse, colored red for harmful effects,
  green for buffs and beneficial effects, and cyan when neutral or unknown
  (exception 4). On something that may be chosen it becomes the arrow the choice
  will draw, in that arrow's color and along its way, and the click draws the
  stage's own. It follows the pointer itself, with no lag: only the swing onto a
  target takes time. Nothing is drawn over a target already chosen, and a touch
  pulls none (by-w8gv.21.67). As the prompt opens, a cyan arrow runs from the
  ability that asks to the creature or avatar under the cursor (or briefly from
  the opponent's avatar to the cursor when the prompt first appears), "Submit 0"
  is shown with zero targets selected, and what may be chosen is outlined
  (IEXcjBn3BXk 23:13.17, 6aai5sMxV1o 32:38.9, 6aai5sMxV1o 3:14.3, 0VsYGs88NXA
  25:59.7, G-0349Izc0U 7:24.2, G-0349Izc0U 13:51.7).
- **An earthbent land.** Earthbend asks "Target a land you control." As it
  resolves, its +1/+1 counters arrive on the land where it lies, in a white
  flash, and stones break out of the table round it and stand for about 0.8 s.
  The land then slides into the creatures' row like any land that becomes a
  creature, and fewer stones follow it there and crumble. It stands there with
  its power and toughness at the lower right, its +1/+1 counters down the right
  edge, and a stone-peaks badge in its top-left corner while earthbend's return
  waits for it. When it dies or is exiled, the return goes on the stack drawn
  over the land's picture, reading "When this dies or is exiled, return it to
  the battlefield tapped under your control." ("Opponent's control" for the
  other seat), and a prompt that targets it calls it the land's ability. The
  plate is titled "Earthbend". The land shows its power and toughness once it is
  in the creatures' row, where Arena shows them as the counters arrive, and it
  wears the tile of the haste it gained. The target prompt reads "Target a land
  you control." with Submit 0. As the ability resolves, the Forest takes its
  counters and power and toughness in the lands' row, a white flash covers it,
  and tall brown stones stand behind its top edge for about 0.8 s. The stones
  sink, the land slides to the creatures' row in about 0.3 s with its counter,
  and a second, smaller group of stones follows it and crumbles over about 0.7 s
  (the clip shows the opponent's seat). The earthbent Windswept Heath stands in
  the creature row with a blue +1/+1 counter disc, a 1/1 plaque, and a haste
  icon beside an amber earthbend badge at the lower left. Sacrificed, it bursts
  in light and a stack plate titled "Earthbend" with the land's art and the
  words "When this dies or is exiled, return it to the battlefield tapped under
  <player>'s control." goes above the land's own ability (IACoyoys7w8 6:43.5,
  IACoyoys7w8 6:55.0, IEXcjBn3BXk 57:06.0, IEXcjBn3BXk 57:07.5, Z7v8MeRXmR0
  6:05.8, Z7v8MeRXmR0 6:06.8, Z7v8MeRXmR0 8:29.0).
- **An emblem.** Each emblem name a player has gets a plate in the place of
  their designation badges, after the monarch's when they hold it, running
  toward the middle of the table. The plate shows the emblem's card and "x2"
  when the player has two of that name. The plate's tip shows the card at full
  size, which prints the emblem's text. While its owner can activate an ability
  of the emblem, the plate has a gold border, and a press on it activates the
  ability. On the desktop the row starts at the left edge of its owner's half,
  where Arena puts the emblem. As the ability that makes an emblem resolves and
  its card leaves the stack, a dark shield-shaped plate with the planeswalker's
  picture appears at the left edge of its owner's half of the table, and it
  stays there through the next turn. The trigger of Chandra's emblem comes out
  of her plate when its owner casts a spell (0VsYGs88NXA 57:07.0, UrGalw_f35w
  29:51.0, SN9QFe2kM4Y 1:06:03.0, 3sEoP_s4DQE 48:40.5, 3sEoP_s4DQE 48:43.5).
- **An exalted trigger.** Each exalted trigger goes on the stack as its source's
  ability card with the plate text "Exalted" alone, without the reminder. Two
  exalted permanents put two cards on the stack, one after the other. The
  creature that attacked alone gets +1/+1 with the existing change of its power
  and toughness as each one resolves. Noble Hierarch's exalted trigger shows
  "Exalted" on its card on the stack, from the attacker's seat and from the
  opponent's. An attack with Emissary of Soulfire and Noble Hierarch on the
  table puts two exalted cards on the stack about a second apart before "Choose
  blockers." appears (krskVfn2v5Q 32:38.0, krskVfn2v5Q 40:59.0, IACoyoys7w8
  21:19.0, IACoyoys7w8 25:24.5, IACoyoys7w8 25:25.5).
- **An expend trigger.** An expend trigger goes on the stack above the spell
  whose payment crossed the number, with the usual trigger presentation, and
  resolves before that spell. As the opponent's lands pay for a spell, the
  ability rises from its creature and lands on the stack over that spell, which
  turns aside beneath it. It reads "Whenever you expend 4, ..." and shows no
  count of the mana spent. The change to the creature appears before the spell
  resolves. This was seen with Bakersbane Duo three times and with Bark-Knuckle
  Boxer (sPb-ekv9d1c 1:15:43.0, yL8aHeztXdY 50:28.0, fsCskc9PJC4 34:48.0,
  fsCskc9PJC4 41:11.0).
- **An opponent's spell returned to hand.** It breaks up in place on the stack
  over 0.5 to 1 s; it does not fly or flip toward their hand (by-e0l). Seen for
  Remand on the opponent's spells (3sEoP_s4DQE 45:32.0, 3sEoP_s4DQE 56:19.5,
  TbrYIs2juCw 36:04.5).
- **An optional mana payment during resolution.** A resolving ability that
  offers an affordable mana payment asks "Pay {cost}." with Decline and Auto
  Pay. When the player cannot pay, the ability resolves without a question.
  Leaf-Crowned Visionary asks "Pay {G}." with Decline and Auto Pay. Mana Vault
  has no question when its controller cannot pay {4}. The opponent sees the
  ability and Resolve when they have a response (r7GGmxMFc50 8:02.5, r7GGmxMFc50
  8:23.0, IHPV6yRaFlk 29:01.5, bJQDi6NIrZA 30:31.5).
- **An optional sacrifice or discard.** An effect that says the player may
  sacrifice a permanent or discard a card asks once, as a pick that can be
  declined: "Sacrifice a creature?" over the battlefield with the creatures that
  qualify outlined, or "Discard a card?" over the hand, with Decline over Submit
  0\. A picked card turns the button to Submit 1. With nothing that qualifies,
  the question is not asked. Grist's −2 resolves and "Sacrifice a creature?"
  shows above the table, the one creature its controller has outlined, with
  Decline over Submit 0. Inti's attack trigger opens "Discard a card?" over the
  hand with Decline and Submit 0. Formidable Speaker's enters trigger shows
  Submit 1 once a card is picked (XYkigNjhINU 33:11.0, IEXcjBn3BXk 45:46.0,
  3sEoP_s4DQE 35:54.2).
- **Attacking a planeswalker.** When an attacker has several legal defenders,
  the player chooses one explicitly. The heading names a single attacker
  awaiting a target. A gold outline marks the selection and a chevron appears
  once the player assigns a defender. An attack on a planeswalker also has a
  line to it (by-p00u). Attackers that can attack get a cyan outline; a clicked
  attacker turns gold, the opponent's life total and the planeswalker glow, and
  an arrow follows the cursor to the planeswalker (SswBO8aOOgc 33:30.5).
- **Behold.** A spell that may behold asks "Behold a Dragon?" over the table,
  with "Behold" and "Decline", when its card is clicked. A player who has
  nothing to behold is not asked. A spell that must behold or pay asks "Choose
  an additional cost." over the table, with one button for each cost, such as
  "Pay {1}." and "Behold a Dragon." The pick is titled "Behold a Dragon." over
  the table. The Dragons in the hand and on the table are outlined where they
  lie, one of either is picked, and "Submit 1" confirms it, over "Cancel". A
  lone Dragon in the hand is still picked by the player, because beholding it
  reveals it. A lone one on the table is taken without asking. An effect that
  beholds as it resolves asks the same pick, after the existing yes or no
  buttons where it says "you may", and takes a lone candidate without asking. A
  card beheld from an opponent's hand is listed under "Revealed Cards" and stays
  face up in the hand. A permanent beheld on the table flashes once, for both
  players. The inspector of the spell on the stack says what was beheld, as
  "Dragon beheld". "Choose an additional cost." stands over the table with the
  buttons "Pay {2}." and "Behold a Merfolk.", both blue. "Behold a Merfolk."
  follows after the lands have tapped. The Merfolk in the hand and on the table
  are outlined in blue, and the rest of the table is dimmed. A click outlines
  the picked one in gold, and "Cancel" stands over "Submit 1". Piercing Exhale
  and Dispelling Exhale ask "Behold a Dragon?" after the targets are chosen and
  the lands have tapped. A face camera covers its buttons (g_Oit-lEcs4 12:05.5,
  g_Oit-lEcs4 12:08.5, g_Oit-lEcs4 20:49.5, SsXhLYvN2gk 21:10.0, SsXhLYvN2gk
  38:44.5).
- **Button order.** It follows Arena prompt by prompt; there is no blanket
  "default on the right" (by-ceo3).
- **Cards discarded at random.** Cards discarded at random fly in the order they
  were picked, about 0.3 s apart. A card that leaves face down turns face up on
  its way to the graveyard. The opponent's cards leave their hand in succession
  and land face up on their graveyard. The spell stays on the stack until the
  hand finishes discarding. An opponent's spell made the viewer discard one card
  straight from their own hand (WQiYBv23buw 1:03:55.3, UrGalw_f35w 1:13:56.9).
- **Cards put on the bottom after a mulligan.** A card clicked in the hand
  glides down into its slot under the hand in a quarter of a second, slowing as
  it arrives, and the cards left in the hand close up in about a sixth of a
  second. A card clicked in its slot glides back up to its place in the hand the
  same way. Nothing jumps from one place to the other (by-uo1r). Arena's card is
  dragged to a Library box at the left of the hand, then settles into the
  library in about 0.2 s, slowing as it arrives, and slips behind its top card;
  the hand closes up as the card leaves it. Vellum keeps its slots under the
  hand, where a card clicked again comes back (2VW6ZzmS8U4 8:05.4, AhTcvQ-lQQQ
  14:16.3, 6aai5sMxV1o 11:38.5).
- **Cards the opponent looks at.** They come off the top of their library face
  down at library size and lie beside it; a top-bound card slides back onto the
  library and a bottom-bound one slides away from it, to either side. A
  surveilled card sent to the graveyard moves there face up, and a card kept on
  top stays face down. A pill above their avatar gives a scry's result for about
  3 s; their surveil shows no result pill (by-pv6p, by-yfb2, by-nva). The
  opponent’s surveil leaves the table and the resolving trigger visible. A card
  kept in the library stays face down. A card sent to the graveyard turns face
  up as it moves there. After their surveil nothing appears above their avatar,
  while their scry shows “Scry: 0 top, 1 bottom” there (IHPV6yRaFlk 52:55–52:58)
  (9-iWvWANENU 44:27.5, 6aai5sMxV1o 33:00.5, IHPV6yRaFlk 52:54.6, IHPV6yRaFlk
  53:31.2, qF4GF-vfc8Y 52:59.9, IEXcjBn3BXk 33:32.3, 9-iWvWANENU 14:01.3,
  6aai5sMxV1o 25:04.8, y1U1ASq94mY 24:39.0).
- **Choosing a color of mana.** Mana symbols form a wheel in white, blue, black,
  red and green order, clockwise from the top. Unavailable colors are dimmed. A
  press takes the color immediately. When a resolving effect asks for several
  colors, the slots above the wheel show the picks made so far and the picks
  left. A colorless option, when offered, sits in the hub. The player adding
  mana sees five wedges over the table, with no title or submit button.
  Chromatic Star's wheel appears over the source and Manamorphose's under the
  stack. The two slots above Manamorphose's wheel fill one at a time as the
  player chooses (tovCPHl-gOM 44:03.17, IHPV6yRaFlk 23:04.40, 2VW6ZzmS8U4
  6:17.03).
- **Choosing a player.** Pick an avatar, then confirm with Submit. Picking
  another avatar changes the choice. A single instruction names the source
  across the table. The resolving card stays at the right. Submit 0 becomes
  Submit 1 after the choice (jD7VqaT8VC8 16:32.5, jD7VqaT8VC8 49:29.0,
  RwKoGGUmw2k 32:17.5).
- **Choosing a range of modes.** When several modes can be chosen, Choose
  Options appears above Choose options. An ability that chooses "up to" a number
  says the number in the heading instead, as in Choose Up To Two. The player
  toggles the modes in place and presses Done. Done is disabled until the first
  pick. When only one mode is legal, Choose One appears with Cancel and picking
  the available mode goes straight to targets. Only the caster sees the chooser.
  Farewell offers four modes with Done and Cancel. Overwhelming Surge shows a
  dimmed artifact mode and a glowing creature mode. The caster goes straight to
  targeting a creature. The other seat sees the spell on the stack (E5Hzcz9AWLk
  25:44.5, krskVfn2v5Q 16:53.0, krskVfn2v5Q 38:51.5, IEXcjBn3BXk 22:48.5,
  SswBO8aOOgc 29:24.5).
- **Choosing a replicate count.** Choose options. appears across the table. The
  stepper starts at Replicate 0 and updates the amount on the confirm button.
  The outer steps change the amount by five where available. Cancel remains a
  separate action. After payment, the trigger shows the keyword and cost on its
  ability card for both players. Lose Focus shows the replicate stepper below
  the spell and Cancel in the action dock. Its trigger is a separate ability
  card reading Replicate {U} (yvNZVakbnrQ 54:31.5, sMpAJ0HKDdg 30:21.0,
  yvNZVakbnrQ 46:04.5).
- **Choosing an anchor word.** As a permanent that asks for an anchor word
  enters, such as Hollowmurk Siege, its controller sees "Choose One" over "Click
  an option below to select it." One copy of the card stands for each word, with
  the word above it and only that word's ability in its text box. A click on one
  chooses it. The choice cannot be cancelled, and "View Battlefield" puts it
  aside. On the table the card keeps its whole text, with the ability of the
  other word dimmed, for both players. The table dims behind two ability faces
  side by side, ringed in blue, with "Mardu" and "Jeskai" above them. The
  Siege's own card stays dimmed at the right, where it resolves from. "View
  Battlefield" is at the upper right, and there is no Cancel. A hovered face
  grows, and a click on it chooses it. The card then flies from the stack to the
  table (nvFECVD1Sfg 56:10.0, nvFECVD1Sfg 56:11.5, 4_5h98ZoL50 1:09:30.0).
- **Choosing an energy payment.** Choose amount of {E} to pay. appears across
  the table. The stepper has single steps and starts at Pay 0. Its buttons have
  at least 40-point targets on phones. Back resets a positive selection to Pay 0
  without spending energy. Only Pay commits the amount shown. The other player
  sees the spell and energy feedback. Wrath of the Skies asks for an energy
  payment under the spell as it resolves. Energy gained from the spell reaches
  the badge before the payment. The paid energy streak returns toward the spell
  before the affected permanents leave together. Galvanic Discharge and its blue
  target arrow stay visible while the player chooses. The opponent sees the
  badge rise to three and fall to one as the target takes two damage
  (Ho50lkx10Zc 14:48.0, Ho50lkx10Zc 40:49.5, vh8OpGnYC1U 22:21.5, bJQDi6NIrZA
  20:47.0, krskVfn2v5Q 18:32.0).
- **Choosing cards from two zones.** A search of a library and a graveyard
  together opens one browser headed "Choose Cards" over "Click a zone name on
  the left to view that zone. Choose a card by clicking it.", with a tab for
  each zone at its left ("Your Library", then "Your Graveyard"). The library's
  tab opens shown, and the shown zone's cards lie in one fan sorted by name,
  which scrolls sideways where it cannot show every card with room to press it,
  with the cards scrolled past either end stacked at that end and, on the
  desktop, the slider a library search's fan has under it. Cards picked stay
  picked when the other tab is shown. "Done" answers once as many cards as the
  effect takes are picked, and it and the tabs count the picks (exception 13,
  "Picks counted across zones"). The spell stays on the stack at the right. On
  portrait phones the tabs sit below the fan, as the graveyard target chooser's
  do. Doomsday's search opens "Choose Cards" about 1 s after the spell reaches
  the stack, over the shaded table with "View Battlefield" at the upper right.
  The "Your Library" and "Your Graveyard" tabs sit at the left with the open one
  filled, the zone's cards fan in the middle sorted by name with a slider under
  them, every card glows as selectable, and a chosen card gets a gold outline.
  One "Done" button under the fan shows no count. The spell's card stays at the
  right edge (XQi0k3X_Zu0 4:39.0, XQi0k3X_Zu0 4:41.0, XQi0k3X_Zu0 5:40.0).
- **Choosing from a list.** The entries stand in a column over the shaded table.
  A press on a color, a basic land type or a card type answers with it, and the
  list has no Submit button. In any other list a press lights an entry and
  "Submit 1" answers with it. A choice of color for a card effect keeps this
  column. When an effect changes a color, Choose One appears above “Choose a
  color.” and the five mana symbols stand beside their color names. A card-name
  choice opens a framed panel with a "Filter..." search field above the
  scrolling list. A choice of mana uses the wheel. Mother of Runes' color:
  Choose One over Choose Color, and White, Blue, Black, Red and Green in a
  column, each taken at a click. Pithing Needle's card name: (Pithing Needle)
  Choose a card name. over a framed list with a Filter... search field and Done
  (ZHtP28qXqKs 21:25.5, ZHtP28qXqKs 31:55.0, UrGalw_f35w 20:52.0, UrGalw_f35w
  45:18.5, xc8o0M3H124 8:47.0).
- **Choosing from a revealed hand.** The player choosing sees the whole hand in
  a fan with the resolving spell or ability beside it. Cards they can choose are
  outlined. The other cards are dimmed and can still be inspected. The player
  whose hand it is watches from the table. The chooser is the only place the
  hand shows: no card of it joins Revealed Cards, so once the pick is made the
  table shows no pile. After the pick, the top left of the table is empty: no
  Revealed Cards pile holds the rest of the hand. Thoughtseize and Grief open
  Choose One over Choose a nonland card. and Submit 0. Lands stay in the fan
  with a dim face and no outline. Hovering over a card lifts it above the fan.
  On the other side, the targeting arc reaches the player's avatar and the
  chosen card leaves their hand. Thought-Knot Seer puts a separate triggered
  ability on the stack before the hand choice (3SEgIYXJgdQ 6:43.4, 3SEgIYXJgdQ
  6:33.0, 3SEgIYXJgdQ 8:39.0, SswBO8aOOgc 28:07.8, EyXrltZ1IBE 2:41.3,
  GMOLhMTuijg 10:56.0, pA-b71DMGcs 26:20.5).
- **Choosing how to cast.** A card or permanent with more than one way to cast
  or use it opens "Choose One" with one face per option and a Cancel button.
  Kicker, gift, bargain, casualty and collect evidence say "Choose options." and
  the other casting and payment choices shown here say "Click an option below to
  select it." The alternate casting face has "Cast With" over "Kicker",
  "Bargain", "Casualty", "Dash", "Blitz", "Warp", "Impending", "Evoke" or
  "Alternate Cost", with mana symbols when the option has a mana cost. The rules
  text of a copy leaves out the line of each keyword that only the other copies
  use, and a spell on the stack has the line of a keyword it was not cast with
  dimmed, for both players. The ordinary cast has no such caption, nor do the
  two halves of an Adventure card, which stand as two cards with the Adventure
  at the left and the creature or enchantment at the right. An alternative cost
  without a keyword appears in the rules text of the copy that pays it. A spell
  already on the stack stays dimmed beside the chooser, which can be put aside
  with View Battlefield. An artifact that can pay by improvising or making mana
  opens the same chooser during payment. The left option reads "Pay With" over
  "Improvise", and the right shows the mana the artifact makes. A permanent with
  two or more activated abilities, a mana ability among them, shows them in
  their card's order on every click, with an unusable ability dimmed and
  unpressable. A planeswalker shows each loyalty ability with its cost, the one
  it cannot pay dimmed. Reconfigure's two abilities stand under "Attach" and
  "Unattach", and ninjutsu's under "Ninjutsu", with no label on the card's other
  faces. Attach's text is "Reconfigure {2} (Attach to target creature you
  control.)", Unattach's is "Reconfigure {2} (Unattach from a creature.)", and
  either on the stack says only "Reconfigure {2}". A level 1 Class shows its two
  level abilities in order. At level 2, clicking an eligible Class activates its
  remaining level directly (by-lzl, by-9fb). Brazen Borrower, Bonecrusher Giant
  and Force of Will open it from hand, Wasteland on the battlefield. Liliana of
  the Veil at 3 loyalty shows its +1 and −2 outlined and its −6 dimmed. Kicker
  and Warp show the mana symbols beside their keyword. Night Clubber, Riveteers
  Requisitioner and Plasma Jockey show "Blitz" alone with its cost on the face,
  and Dig Up the Body shows "Casualty" alone. Its plain copy has no "Casualty 1"
  line, and Night Clubber's no Blitz line. Wastescape Battlemage shows the
  ordinary cast and one copy for each affordable single kicker, with the cost of
  that kicker over its copy. Its opponent sees the spell and then the cast
  trigger above it. Dash and Impending show the symbols on the modified face
  instead, and the Evoke example exiles a card. Vault of Whispers offers both
  Improvise and its mana ability during payment. The opponent sees the resulting
  cast without being shown the chooser. Stormchaser's Talent at level 1 shows
  each level as an ability face with the cost and rules of that level. Its level
  2 option is outlined and level 3 is dimmed. The same Class at level 2
  activates level 3 directly. A land with a mana ability and a second ability
  (Wasteland, Ugin's Labyrinth) and a creature whose mana ability taps an
  artifact (Urza, Lord High Artificer) open it with the mana ability as one
  face. Ugin, Eye of the Storms shows +2, 0 and −11. Hamlet Glutton shows its
  ordinary cast without a caption and its bargained cast under "Cast With" over
  "Bargain". The Reality Chip and Lion Sash show "Attach" outlined and
  "Unattach" dimmed while they are creatures (pKgGyMU878o 26:36.6, pKgGyMU878o
  27:08.5, pKgGyMU878o 37:50.5, pKgGyMU878o 33:19.9, SN9QFe2kM4Y 42:44.2,
  3sEoP_s4DQE 50:44.3, 3sEoP_s4DQE 46:50.2, MnhyzykajXw 35:43, 2VW6ZzmS8U4
  6:24.5, TbrYIs2juCw 1:10:20.5, FHDdnadkX70 10:59.0, FHDdnadkX70 36:54.5,
  f3lG55afpgI 14:33.0, mO8wiR8IHXU 24:56.66, jD7VqaT8VC8 35:23.5, FHDdnadkX70
  41:38, RwKoGGUmw2k 54:21, 3sEoP_s4DQE 31:59, EyXrltZ1IBE 4:56.0, 6aai5sMxV1o
  4:23.9, rjPyWNcNT_Y 17:27.15, 3SEgIYXJgdQ 8:28.0, sybcO8S7x6A 3:45.0,
  EyXrltZ1IBE 15:38.5, hLEgbzXzmhM 9:15.0, MnhyzykajXw 31:19.7, IHPV6yRaFlk
  26:50.7, SswBO8aOOgc 22:20.7, FGsR_FGChOU 7:08.2, hLEgbzXzmhM 9:19.4,
  EyXrltZ1IBE 4:05.6, TbrYIs2juCw 55:26.45, 3sEoP_s4DQE 26:32.3, Ex72dU81FNg
  1:12:30, LegP5lqmrmY 37:58.5, sybcO8S7x6A 15:32.8, 0VsYGs88NXA 40:00.5,
  0VsYGs88NXA 27:51.75). The cards a `mode` prompt is about are the one thing on
  screen twice: the duplicate audit allows them while it is open.
- **Choosing modes.** The caster chooses modes from copies of the spell, each
  showing one mode in printed order. Unavailable modes stay visible and dimmed.
  A chosen mode stays available when repeats are allowed, and the lower-left row
  shows a copy for each pick. The final pick closes the chooser and moves to
  targets or payment. The stack shows the chosen mode text. A spell that simply
  says "Choose one —" keeps that heading above its chosen bullet. Only the
  player making the choice sees the chooser. Sheoldred's Edict shows three mode
  cards and Cancel. Mystic Confluence counts down the remaining choices and
  shows a disabled Done. Two picks of the return mode make two copies before the
  final pick opens the first target prompt. From the other seat, the spell
  appears with its announced targets and no mode chooser. Warping Wail
  emphasizes the chosen bullet on the stack and fades its other two bullets
  (gIhJjyoJ0_M 25:26.5, iRr-GeSF0lI 1:04:36.83, iRr-GeSF0lI 1:04:37.50,
  5UHzpVvUkfI 40:05.5, FHDdnadkX70 6:12.5, zeY9X6BWXEY 14:25.0, hLEgbzXzmhM
  6:41.0).
- **Choosing one card of each type.** Choose Up To N gives the maximum number of
  cards that can be picked with distinct types. Choose up to one card of each
  type. appears underneath. The cards stay in one scrolling fan in reveal order.
  Picked cards have the selected mark. A pick removes the eligible mark from
  cards that can no longer be assigned a different type. Submit counts the picks
  and Decline takes none. The unpicked cards fly back to the library. The
  heading reads Choose Up To 4. The ten cards share one scrolling fan, with
  Submit and Decline beneath it. Picking a creature removes the cyan outlines of
  the other creatures. After Submit, the unpicked cards fly toward the library
  and turn face down (krskVfn2v5Q 23:46.5, krskVfn2v5Q 23:52.6, AhTcvQ-lQQQ
  12:52.0).
- **Choosing what an entering permanent copies.** When an entering card may copy
  a permanent, the picker says "Select object to copy." on the table. Eligible
  permanents are marked where they stand. The spell stays on the stack. The
  choice draws no target arrow. Submit 0 stays disabled until the player picks a
  permanent. Decline lets the card enter as itself when copying is optional. The
  player across the table sees the spell resolve and the copied face enter. The
  copied face adds any new subtype after those printed, and a permanent that
  gains flying shows its flying mark. At 11:26.5 Sculpting Steel waits behind a
  Paradox Engine trigger. At 11:32 the eligible artifacts glow and the spell
  remains visible. At 19:03.7 the same picker offers Decline and a disabled
  Submit 0. After Mockingbird's X and mana are paid, its spell stays on the
  stack while the player picks a creature. The five eligible creatures at 20:12
  are marked across both rows. At 20:13.5 the copied Orcish Bowmasters reads
  Creature — Orc Archer Bird and has flying. In the other recording the opponent
  sees the spell on the stack without the picker (Q-Hlet3WXig 11:26.5,
  Q-Hlet3WXig 11:32.0, Q-Hlet3WXig 19:03.7, \_IBqPx0gcag 20:12.0, \_IBqPx0gcag
  20:13.5, \_IBqPx0gcag 26:31.0, GMOLhMTuijg 19:27.5).
- **Collect evidence.** A card whose cost collects evidence wears a number
  badge, the total mana value of its player's graveyard over the number it
  needs, at the left edge of the card in hand, on its faces in the chooser and
  on the inspected card. Only its player sees it. A spell that may collect
  evidence is chosen under “Choose options.” between a copy without that line
  and a copy with it and the badge, with nothing written above either, and each
  shows its own cost. The pick says “Exile any number of cards with total mana
  value N or greater.” and Submit counts the total mana value picked. It is
  enabled once the total reaches N. When an effect offers the choice, submitting
  nothing declines. A spell that can't collect evidence now is cast by a click,
  with no chooser. Arena puts the two numbers at the card's left edge, one over
  the other. The chooser has the spell without the evidence line at the left and
  the spell with it at the right, which has no outline when the graveyard is too
  small. The pick is headed “Choose Option”, with “Submit 4” and Cancel
  (vYdcbVfqAvQ 29:46.0, vYdcbVfqAvQ 58:54.0, vYdcbVfqAvQ 1:08:25.0, VBLoMG5n7uQ
  46:45.0, VBLoMG5n7uQ 46:49.0).
- **Costed modes.** A modal chooser whose modes cost mana shows each mode's
  additional mana above the option with a plus sign, as "+ {1}{U}". The player
  selects options by pressing them, and a selected option is highlighted.
  Options that cannot be afforded are dim and disabled. The confirming button
  reflects the total of the selected modes before the payment prompt opens.
  Three Steps Ahead's Spree chooser says "Choose one or more additional costs"
  and displays the additional mana above each mode. It dims unavailable choices,
  highlights the selected ones and enables Pay when a mode is selected, before
  the payment prompt (iRr-GeSF0lI 24:13.0, iRr-GeSF0lI 36:28.5).
- **Counters and their names.** A permanent's counters appear as round discs
  down the card's right edge just below the name bar, green for +1/+1, red for
  -1/-1, and neutral grey for every other kind. A permanent with a station
  symbol shows its charge counters on the station plate and not on a disc.
  Hovering the permanent lists each counter in the inspector by count and kind,
  singular or plural, such as "1 Burden Counter" or "2 Burden Counters". A round
  badge stands at the card's upper right edge just below the name bar (grey for
  burden and charge counters, blue for +1/+1 counters and red for -1/-1
  counters). Moonshadow lands with a red disc numbered 6 and a 1/1 plaque. When
  its next trigger resolves, the disc flashes and reads 5 and the plaque reads
  2/2. The hovered card's side panel names the count and kind: "1 Burden
  Counter", "2 Charge Counters" (uzg_P976qhc 42:19.0, FHDdnadkX70 7:31.0,
  G-0349Izc0U 13:52.0, 6aai5sMxV1o 25:00.17, 6aai5sMxV1o 25:06.90).
- **Counters on cards in exile.** The top card of the exile pile and each card
  in its browser keep their counter discs. An effect that chooses among exiled
  cards opens a browser of eligible cards, with their counter discs and a
  counting Submit button. Inspecting an exiled card names its counters. When a
  player is permitted to cast the card they chose, it moves to the right end of
  their hand fan and gets the castable exile effect. Dauthi Voidwalker's
  activation opens Choose One with Submit 0 and a counter disc on the eligible
  exiled cards. The hovered candidate's inspector names the Void counter. The
  chosen card moves to the hand fan (RwKoGGUmw2k 32:13.5, bJQDi6NIrZA 31:03.5,
  bJQDi6NIrZA 42:14.5, bJQDi6NIrZA 61:07.5).
- **Craft's materials.** A craft asks for all of its materials in one pick,
  after its mana is paid and the craft permanent is exiled. With a permanent
  among them, the pick is made on the table under one sentence, "Exile a
  creature." or "Exile one or more Dinosaurs.", over "Cancel" and a "Submit"
  that counts, and nothing dims. Each permanent is outlined where it stands. The
  player's graveyard is outlined when it holds a material, and a click on it
  opens the pile viewer, where the materials are outlined, a click picks one and
  "Done" closes it. The picks stay when it closes, and "Submit" answers. With
  every material in the graveyard, they are laid out in a browser, "Choose
  Option" over the same sentence. A card that is no material can't be selected.
  "Exile an artifact." stands across the table over "Cancel" and "Submit 0". The
  artifacts that can be taken have a blue outline where they stand, and so do
  those in the graveyard, whose pile spreads into a small fan. A click on the
  pile opens a browser of the whole graveyard with "Done", and after a pick the
  pile shows the chosen card in an orange outline and the button says "Submit
  1". Saheeli's Lattice, with Dinosaurs in the graveyard alone, opens a browser
  titled "Choose Option" over "Exile one or more Dinosaurs.", with "Submit 1"
  and "Cancel" (92KeSu_ByBg 21:33, 92KeSu_ByBg 1:12:08, dozRqzCdFbc 25:38).
- **Day and night.** Once a card makes it day or night, one badge for the whole
  game stands at the end of the viewer's row of designation badges: a dark plate
  with a sun or a moon behind a line of trees. Its tip reads "Day" or "Night".
  When it becomes day or night, the badge changes and the same picture opens
  large over the middle of the table, the sun with rays around it and the moon
  with stars. It grows in, stays about 2 s while the game goes on under it, and
  fades. It waits for a turn banner to go, and it stands down where it would
  cover a prompt's words. A game opened or restored shows only the badge. A
  small picture stands at the left edge of the viewer's half of the table for as
  long as it is day or night: a sunrise over a town, or a full moon in a red
  sky. As The Celestus makes it day, a dome of yellow sky grows in over the
  middle of the table, trees and a sun rise in it, rays open around it, and it
  fades about 2 s after it began. As it becomes night the small picture flashes
  blue and changes, and about 0.2 s later a blue dome opens the same way with a
  moon, trees and stars. The trigger's question and buttons appear while it is
  up. The recordings show no daybound creature transforming (woCWwYZ7hcs
  36:45.0, woCWwYZ7hcs 40:11.5).
- **Defender line.** Inspecting a battlefield permanent with defender shows "A
  creature with defender can't attack." beside its other keyword lines. It is
  not offered as an attacker, and pressing it says "Can't attack". The Defender
  keyword panel reads "A creature with defender can't attack." A creature with
  defender gets no attack glow when attackers are chosen (pE4XSNi-nZc 0:17.0,
  qF4GF-vfc8Y 0:47.5, XYkigNjhINU 22:34.0).
- **Disguised and cloaked permanents.** A card in hand with disguise opens
  "Choose One" with its face-up cast at the left, whose text leaves out the
  disguise line, and at the right, under "Cast With" and "Disguise", a card of
  Vellum's own for the face-down cast: "Face Down Card", "Creature", "Ward {2}",
  2/2 and the cost {3}, in Vellum's frame around the art of the card back. A way
  that cannot be paid for is dimmed. The spell is that same card on the stack,
  without the cost, for both players. On the battlefield the permanent is a card
  back with the line "Ward {2}" near its top, and no name. Inspecting it shows
  its controller the real card, with the note "Disguise" and its reminder under
  a card with disguise, and shows the other player "Face Down Card". Its ward
  trigger is an ability of "Face Down Card" for both players. A turn-face-up
  action that can pay its mana cost or its morph cost offers two buttons, "Pay
  mana cost" and "Pay morph cost", each followed by the cost it pays; one that
  has a single route shows that route's cost on its button. Morph and megamorph
  follow disguise, with "Morph" or "Megamorph" in the caption and no ward. They
  are still not seen in Arena. "Choose One" shows the card without its disguise
  line at the left and "Face Down Card" at the right, a gray 2/2 creature with
  "Ward {2}", the cost {3} and a yellow mask badge. "Cast With" and "Disguise"
  appear over it a moment later. A way that cannot be paid for has no outline.
  The spell crosses to the stack as the real card and turns into "Face Down
  Card" there. The permanent is a small card named "Face Down Card" with a ward
  badge, in dark smoke with a purple glow, for both players. Its controller,
  hovering it, sees the real card with the note "Disguise" beside it. Its ward
  trigger is titled "Face Down Card", with a blue ring round the permanent. A
  cloaked permanent looks the same (VBLoMG5n7uQ 17:13.5, VBLoMG5n7uQ 23:23.5,
  VBLoMG5n7uQ 31:05.7, VBLoMG5n7uQ 17:15.5, VBLoMG5n7uQ 18:24.0, VBLoMG5n7uQ
  18:25.0, VBLoMG5n7uQ 16:03.0).
- **Dividing among targets.** Each target wears its share on its card, between a
  step that raises it and a step that lowers it, under the arrow to it; "Submit"
  answers once everything is given out. The prompt says after what it asks how
  much is still to give, as a cost paid with permanents says what is left. Fire
  Covenant's damage: an arrow from the spell to each target, a count on each
  between an arrow up and an arrow down, Submit and Cancel (3sEoP_s4DQE 28:32.5,
  bJQDi6NIrZA 21:42.5, rjPyWNcNT_Y 17:40.0).
- **Endure and fabricate.** The controller of the permanent that endures or
  fabricates chooses in the chooser a modal ability uses. The heading is the
  keyword with its number, as "Endure 1". Two ability faces stand side by side,
  both with the art and name of that permanent and an outline: "Put 1 +1/+1
  counter on Fortress Kin-Guard." at left and "Create a 1/1 white Spirit
  creature token." at right. Fabricate 2 says "Put 2 +1/+1 counters on Visionary
  Augmenter." and "Create 2 1/1 colorless Servo artifact creature tokens." One
  press on a face answers. There is no Cancel, no Done and no face put forward.
  View Battlefield puts the chooser aside and shows the permanent with the
  outline of a chosen object. It need not be the source of the ability: with
  Warden of the Grove another creature endures. The other player sees the
  ability on the stack and then the counters or the tokens, never the question.
  Two words differ from Arena's: one counter is singular under Endure, and the
  name is that of the permanent that endures. The table dims under "Endure 1"
  and two outlined ability faces with the source's art, "Put 1 +1/+1 counters on
  Descendant of Storms" and "Create a 1/1 white Spirit creature token". The face
  under the pointer grows, and one click on it closes the chooser. View
  Battlefield lights the table again and becomes View Browser. Krumar Initiate
  shows the same with 4. For Warden of the Grove both faces show the Warden, and
  the first says "Put 1 +1/+1 counters on {CardName}", with its placeholder
  unfilled, while an orange outline marks the creature that endures. Fabricate 1
  says "Put a +1/+1 counter on Marionette Apprentice" and "Create a 1/1
  colorless Servo artifact creature token" (nvFECVD1Sfg 21:05.5, nvFECVD1Sfg
  24:24, 4_5h98ZoL50 25:26.5, SsXhLYvN2gk 34:18.5, HZqIS7wFshc 9:03.5).
- **Equipment.** Equipment rises from its row when it first attaches, slides
  between hosts when it is moved, and settles upright behind the left edge of
  the creature from either seat. When the creature leaves, the Equipment slides
  from where the creature stood back to its controller's row. An Aura settles
  behind the left edge of the permanent it enchants, a land included, in the
  same way. The first equip takes about half a second. Moving between hosts and
  returning to the artifact row each take about a sixth of a second. A narrow
  left strip stays visible when the host turns. Animate Dead settles behind the
  left edge of the creature it returned, both on the streamer's side (Fallen
  Shinobi) and on the opponent's (Atraxa, Grand Unifier). The opponent's Utopia
  Sprawl flies from the stack onto their tapped Forest and settles behind its
  left edge in the lands row (Qrd11-wXZrk 16:00.80, krskVfn2v5Q 45:41.84,
  IHPV6yRaFlk 37:43.70, WCknTZNbraE 29:26.00, krskVfn2v5Q 24:58.00, 0VsYGs88NXA
  18:31.00, gh2t8ZP9wXM 30:39.33).
- **Exerting an attacker.** Clicking an attacker with exert under "Choose
  attackers." offers "Attack" and "Exert" with "View Battlefield" to cancel.
  Clicking Glorybringer in "Choose attackers." opens "Attack" and "Exert" above
  the creature, with "Cancel" in the action corner (3sEoP_s4DQE 26:19.0,
  3sEoP_s4DQE 42:17.5, 5UHzpVvUkfI 26:53.5).
- **Exhaust.** A permanent with an exhaust ability that has not been activated
  wears a gold battery badge in the tiles at the lower left of its card, and
  first of them. With two or more such abilities the tile also says how many are
  left. The number falls, or the badge goes, as the ability is put on the stack
  or its mana is made. The inspected card has the badge too, larger, at its
  upper left. Both players see it. A permanent whose exhaust ability is unused
  has a gold badge among the keyword badges at the lower left of its card, and a
  larger one at the upper left of the enlarged card. The badge goes as the
  ability's card, which reads "Exhaust — {4}{U}: Put two +1/+1 counters on this
  creature.", lands on the stack, and it does not come back. Both players see it
  (4KQXE9AfCUs 28:50.0, 4KQXE9AfCUs 51:21.0, 4KQXE9AfCUs 1:11:55.0, 4KQXE9AfCUs
  1:13:23.0, J4uabWq757Y 24:58.0).
- **Exiled and returned transformed.** A permanent that exiles itself and
  returns transformed vanishes from the battlefield when exiled (0.42 s on your
  turn, 0.21 s on the opponent's) and returns to its new battlefield row from
  exile (0.8 s on your turn, 0.4 s on the opponent's). Inspecting a transformed
  permanent on the battlefield shows its front face beside it under "Transformed
  From". Inspecting a face that can transform shows its back face beside it
  under "Transforms Into"; beside a card in the hand fan, which rises to be
  read, the back face stands alone. A modal double-faced card does not transform
  and shows one face. The ability of Jace, Vryn's Prodigy stays on the stack
  while his controller sees "Discard a card." over the battlefield. After the
  discard, a dark swirl covers Jace in the creature row. Tamiyo's draw trigger
  appears separately. From the other seat, inspecting Jace, Telepath Unbound
  shows Vryn's Prodigy under "Transformed From" before the −3 ability goes on
  the stack. Tamiyo, Inquisitive Student (the opponent's) is swallowed by a dark
  vortex on the battlefield, a wisp flies to exile, and about 2.6 s later
  Tamiyo, Seasoned Scholar appears in the planeswalker row with a transform
  flare. Fable of the Mirror-Breaker dissolves in golden pixels and Reflection
  of Kiki-Jiki appears in the creature row about 0.4 s later. Hovering
  Reflection of Kiki-Jiki shows a second panel headed "Transformed From" with
  the Saga. Clive exiles himself with his own ability: it stands on the stack,
  mana streaks to it, a dark swirl closes over the card for about 0.5 s and a
  light flies to the exile pile. About 2 s later Ifrit, Warden of Inferno, a
  Saga, enters the creature row with his first lore counter, and his chapter I
  goes on the stack at once with its scroll, before its target is chosen
  (SN9QFe2kM4Y 29:27.5, WCknTZNbraE 1:22:09.5, lWgUE2pJg7o 26:44.5, FGsR_FGChOU
  33:52.2, GMOLhMTuijg 7:27.8, Jid9FrYiQSs 12:33.5, SN9QFe2kM4Y 37:19.0).
- **Firebending.** Firebending is its own ability on the stack, apart from the
  creature's other attack triggers, and its plate reads only "Firebending 2". As
  it resolves, a fireball leaves the attacking creature and flies to its
  controller's mana pool beside the portrait, where it bursts ("fire-burst") and
  leaves that many {R}. Flames flare round the ability on the stack as the fire
  lands ("fire-ring") and die down as the stack moves on. Vellum draws this mana
  in gold while it lasts until end of combat, and it is lost as combat ends.
  Mana that a rule keeps, or turns into another color instead, is gold too.
  Arena shows no such mark. The ability stands on the stack as a plate reading
  "Firebending 2" beside Azula's other attack trigger. As it resolves, a
  fireball leaves Azula, trails flame to the pool beside the portrait in about
  0.3 s and bursts there in embers, and the symbol stands with a small 2. Flames
  ring the plate's place on the stack for about 0.9 s, over whichever ability is
  next (Z7v8MeRXmR0 9:25.5, Z7v8MeRXmR0 9:27.0, Z7v8MeRXmR0 9:52.0, Z7v8MeRXmR0
  10:42.5, Z7v8MeRXmR0 10:43.9).
- **Forage.** Forage is one question on a line over the table, and nothing dims.
  An effect asks "Forage a Food you control or three cards from your graveyard?"
  over "Decline", and a cost says "Forage: Exile three cards from your graveyard
  or sacrifice a Food." over "Cancel". The Foods, and the player's graveyard
  when it holds three cards, are outlined. A click on a Food picks it, another
  takes it back, and the second button turns from "Submit 0" to "Submit Food". A
  click on the graveyard opens its cards as "Choose 3" over "Exile three cards
  or sacrifice a Food", with "Submit 0" to "Submit 3" and "Cancel", which goes
  back to the line with nothing picked. A way that can't be paid is not
  outlined. The opponent does not see the question. The line stands across the
  middle of the table. The Food glows and the graveyard at the lower left is
  outlined in blue. A click on the Food turns the disabled "Submit 0" into an
  orange "Submit Food" under "Cancel". A click on the graveyard dims the table
  and lays its cards in a fan, and a card picked turns from a blue outline to an
  orange one. The three cards then leave the graveyard one after another. The
  question of a cost comes after its mana is paid (yL8aHeztXdY 27:08.7,
  yL8aHeztXdY 55:39.0, fsCskc9PJC4 25:55.5, fsCskc9PJC4 33:15.0, fsCskc9PJC4
  55:37.0).
- **Gift.** A spell with gift opens "Choose One" over "Choose options." with two
  copies of the spell side by side. The left copy has no caption, and its text
  box leaves out the gift line. The right copy has its whole text, under a
  caption in the card's own words, such as "Gift a Food". A click on a copy
  casts it. When only the cast without the gift is possible, a click on the card
  casts it with no choice. When only the cast with the gift is possible, the
  choice still opens, with the left copy dimmed. On the stack, a spell whose
  gift was promised shows its whole text, has a blue glow round its edge, and
  wears a golden parcel badge in its top-left corner. One whose gift was not
  promised has the gift line of its text dimmed. Both players see the same. The
  opponent gets the gift before the spell does anything else. Nocturnal Hunger,
  Crumb and Get It and Consumed by Greed open the choice. The gift caption
  stands alone, without "Cast With" over it. The copy with the gift is ringed in
  blue light with food, or for a card with purple light and ribbons, and so is
  the spell on the stack after it is chosen. A golden badge of a gift stands at
  the top-left corner of the right copy and of the spell on the stack, promised
  or not. Nocturnal Hunger cast without the gift shows "Gift a Food" in faint
  grey, and its caster loses 2 life. As Crumb and Get It resolves, the
  opponent's Food appears about 0.1 s after the spell leaves the stack, while
  the creature's new power and toughness are still changing. In each case the
  player on the near side casts the spell (yL8aHeztXdY 20:15.7, yL8aHeztXdY
  20:17.0, sPb-ekv9d1c 21:07.0, sPb-ekv9d1c 21:09.0, sPb-ekv9d1c 21:10.0,
  fsCskc9PJC4 20:16.5).
- **Hover inspection.** A hovered card in hand rises upright and grows in place,
  with no inspector beside it: about 0.3 of the table's height wide, its foot on
  the bottom edge, less where it would cover a card a prompt asks you to pick.
  It may cover your own life orb. It eases up in a tenth of a second and back
  down into the fan in about a sixth when the pointer leaves. A hovered
  permanent gets a separate copy about three times its size, away from the
  cursor, with its keywords explained. A card on the stack gets none. A card a
  prompt holds up in its tray, such as a card put back from the hand, is already
  shown large: hovered, it only turns upright and lifts a little in its place,
  and dragged, it keeps its size and faces the camera. A card of the opening
  hand, hovered, turns upright and grows by a quarter where it stands, over its
  neighbours, without rising off the row or over the screen's title (by-jxo1,
  by-q2hn). The raised hand card is 0.29 to 0.31 of the table's height wide (1.8
  times a card at rest in its hand), its top 0.58 of the way down, its foot just
  inside the bottom edge, over the avatar where it lies there, and no preview
  shows beside it; the permanent's copy is estimated from stills. The hand
  card's rise (70 to 130 ms) and drop (130 to 200 ms) were filmed at 30 frames a
  second; each covers about half its way in the first frame and slows as it
  arrives. In the "Order Cards" screen a hovered card turns upright and rises
  about 0.015 of the table's height within a frame, about its size at rest, and
  a dragged card stays upright at about its size there while its neighbors make
  room. In the opening hand a hovered card turns upright and grows about 1.25
  times over its neighbours, its foot about where it rested, within a frame; no
  other card moves (jD7VqaT8VC8 45:26.77, 0VsYGs88NXA 17:00.5, SswBO8aOOgc
  21:02.75, IEXcjBn3BXk 18:06.62, jD7VqaT8VC8 45:27.5, SswBO8aOOgc 21:02.0,
  pE4XSNi-nZc 34:21.0, jD7VqaT8VC8 17:34.0, IT6nwh6HtYk 9:17.93, IT6nwh6HtYk
  9:18.2).
- **Job select.** A Job select Equipment attaches to the Hero Warrior token it
  creates as it enters, with no prompt. The trigger on the stack reads "Job
  select". The Hero token appears and the Equipment slides onto it, with no
  prompt (9NBkUDWlVXc 28:27.5, 9NBkUDWlVXc 28:31.5).
- **Keyword counters.** A keyword counter, such as a flying or a trample
  counter, is a grey disc down the permanent's right edge with the keyword's
  icon before its count. The icon is the one the light blue tile of a gained
  ability shows at the card's lower left. The inspector names the counter, as in
  "1 Flying Counter". The permanent has a light blue square tile with the count
  at its upper right and a light blue tile with the keyword's icon at its lower
  left. Hovering it names "Flying Counter: A creature with flying can't be
  blocked except by creatures with flying or reach." (0f6xcsv1cA8 16:20.5,
  0f6xcsv1cA8 16:31.5).
- **Looking at the table during a prompt.** View Battlefield puts the prompt's
  cards aside and uncovers the table. View Browser restores the prompt with its
  picks. Answer controls stay in the browser. The instruction for picking cards
  to exile as a cost remains at mid-table. The upper-right button switches
  between View Battlefield and View Browser as the shade changes. The cards
  return to their zone or rise back into the chooser in about 150 ms. Submit,
  Decline and Cancel leave with the chooser. Psychic Frog's exile cost keeps its
  instruction over the table (0VsYGs88NXA 26:48.0, 3SEgIYXJgdQ 8:40.9,
  9-iWvWANENU 34:27.7, 9-iWvWANENU 34:30.1, 6aai5sMxV1o 4:33.4).
- **Mana into what it pays for.** Each tapped land bursts in the color of its
  mana ("mana-birth") and sends one streak of that color straight to the spell
  on the stack, which flares as they land ("mana-hit"), in about 0.3 s. Mana
  does not stop at a pool. A spell that counts the colors spent (Prismatic
  Ending) shows no count of them: the player chooses the colors by which lands
  they tap, and Auto Pay proposes the plan that spends the most colors (by-p1j).
  Seen for casts paid with lands (TbrYIs2juCw 33:32.45, 3sEoP_s4DQE 45:30.85,
  GMOLhMTuijg 10:13.0, FHDdnadkX70 19:33, SN9QFe2kM4Y 22:53.0, 0VsYGs88NXA
  20:43.0).
- **Mana spent from a pool.** Mana added to a pool streaks from its source to
  the pool. Mana spent from a pool streaks from beside its player's life total
  to the spell or ability it pays for. The source flashes and the destination
  flares in the mana's color. Mana that empties as a step ends clears from the
  pool. A resolving mana spell flashes, sends a trail that flares at the pool
  beside its player's avatar, then moves to the graveyard. When the player
  spends mana, a flash on the avatar sends a trail in that color to the spell,
  which flares. The pool loses the amount paid (2VW6ZzmS8U4 1:39.2, 2VW6ZzmS8U4
  1:42.8, IACoyoys7w8 37:31.8, IACoyoys7w8 37:35.9).
- **Mentor.** As attackers are declared, each mentor trigger goes on the stack
  with a line to its creature and a target arrow to the creature it grows. With
  one attacking creature of lesser power, that creature is the target and
  nothing is asked. With several, the usual target prompt outlines the attacking
  creatures with lesser power. The counter lands on the target as the trigger
  resolves, before blockers are declared. The trigger's card, whose text is
  Mentor alone, comes out of the attacking creature to the stack. An arrow runs
  from it to the creature it targets, and as it resolves that creature's counter
  and power and toughness change. The opponent's mentor looks the same. No
  recording shows a choice between several creatures (Tg8DchnuSjE 50:41.5,
  Tg8DchnuSjE 1:04:24.5).
- **Milled cards.** Each card turns face up as it leaves the library, arcs
  inward over that pile, and drops onto the graveyard. Each flight lasts about
  0.5 s, with starts about 0.4 s apart. The library glows through the group and
  flashes when the last card lands. A mill of many cards, such as a whole
  library, keeps that rhythm only up to 1.5 s from first start to last, so the
  starts come closer together as the cards grow in number. The card rises into
  the table toward the land row and grows by about a fifth before it settles.
  The effect stays on the milling player's library from the first card to the
  last, even when the opponent mills (6aai5sMxV1o 4:28.07, EyXrltZ1IBE 3:03.13,
  tovCPHl-gOM 14:55.15, tovCPHl-gOM 26:20.0, bJQDi6NIrZA 19:02.10, G-0349Izc0U
  10:23.60).
- **Modes that cost pawprints.** A spell that says "Choose up to five {P} worth
  of modes" opens the modal chooser as "Choose Modes" over "You may choose the
  same option more than once." Each mode's pawprints stand above its card. A
  press on a mode adds a copy of it to a pile at the lower left, in printed
  order, and a mode that costs more pawprints than are left, or has no legal
  target, is dimmed. A button shows five pawprints and no word, as many of them
  bright as are spent. It is an ordinary button until one is spent, then the
  highlighted one, and a press on it at any time goes on with the modes picked.
  Cancel takes the cast back. The spell on the stack shows the line of each
  chosen mode, once for each time it was chosen, to both players. The opponent
  never sees the chooser. Season of the Burrow shows three cards under one, two
  and three pawprints, with a button of five dark pawprints beside Cancel. After
  the mode of three is picked, the button turns orange with three bright
  pawprints, a gold-edged copy lies at the lower left and the mode of three is
  dimmed. Two picks of the mode of one follow, lie to the left of that copy and
  dim every mode, and the button's press opens the target prompt. Season of Loss
  is cast with one mode five times, and its card on the stack repeats that line
  five times. The opponent's Season of the Bold appears on the stack with the
  modes chosen for it and no chooser (sPb-ekv9d1c 1:12:42.0, sPb-ekv9d1c
  1:12:43.0, sPb-ekv9d1c 1:12:44.0, yL8aHeztXdY 47:21.5, yL8aHeztXdY 47:23.5,
  sPb-ekv9d1c 32:59.0).
- **Naming a card for a spell cost increase.** As the permanent enters, the
  player naming a card uses the same searchable card-name catalog as Pithing
  Needle. On the battlefield the permanent uses the usual chosen-value display.
  In its owner’s hand the named spell uses the updated cost corner, as other
  spells whose casting cost changes do. Disruptor Flute stays on the stack next
  to "(Disruptor Flute) Choose a card name." The catalog has a Filter field and
  a Done button, and View Battlefield lets that player set the catalog aside
  (4NAmeM3Eoj4 17:27.0, uzg_P976qhc 36:44.5).
- **Omen.** A click on an Omen card that can be cast both ways opens the chooser
  under the title "Omen", with the line "You may cast this card as an Omen.
  After you do, shuffle this card into its owner's library." The Omen stands at
  the left and the creature at the right, each as a card of its own with its own
  name, cost, type line and text around the card's art. A click on one casts it.
  When only one of the two can be cast, a click on the card casts that one with
  no choice. On the stack the whole card is shown to both players with the
  creature's text dimmed and a golden badge of a Dragon's head in its top-left
  corner. As the Omen resolves, the card flies face up to its owner's library,
  lands on it and turns face down as the library shuffles, and the log says that
  it was shuffled in. The table dims behind the chooser. The Omen is at the left
  and the creature at the right, ringed in the spines of its Dragon frame, with
  "Cancel" below and "View Battlefield" at the upper right. A hovered face
  grows, and a click on it casts it. On the stack the card keeps its whole
  frame, with Skimming Strike's box lit, the Dragon's text dimmed and a golden
  Dragon's head at the top-left corner. It resolves after its card is drawn: the
  card crosses to the library face up in about a quarter of a second, lies there
  face up for a moment, and is then listed under "Revealed Cards" (4_5h98ZoL50
  27:57.5, SsXhLYvN2gk 43:19.2, SsXhLYvN2gk 43:22.0, SsXhLYvN2gk 43:27.15,
  SsXhLYvN2gk 43:27.5).
- **Opening hand actions.** After the mulligans, a player whose opening hand
  holds cards that can act from it, such as Gemstone Caverns, Devourer of
  Destiny and Leyline of the Void, sees "Opening Hand Actions" over "You will
  take all available opening hand actions unless you deselect them." on the
  dimmed table. Only those cards are laid out, large and side by side, and each
  opens picked with the selected outline. A click on a card unpicks it or picks
  it again, and "Submit" takes the actions still picked, in the order the cards
  were offered. Nothing else is asked first, and the hand's other cards stay out
  of sight under the screen. Submit stands in the prompt bar, as Keep 7 does,
  where Arena puts it under the cards. After Submit the table shows again: a
  card that begins the game on the battlefield flies there from the hand, and a
  question its action asks, such as Gemstone Caverns' "Exile a card.", is asked
  over the table with the hand at its foot. A card revealed from the hand stays
  in its owner's hand, and the opponent sees it in the Revealed Cards pile at
  the upper left. Leyline of the Void's use from an opening hand is not in the
  recordings: it is composed from the same screen. A dark screen titled "Opening
  Hand Actions" over that line, with the one card that can act in the middle,
  outlined in gold, an orange Submit under it and View Battlefield at the top
  right. After Submit the table shows again. Gemstone Caverns lands at the left
  of its owner's side, and "(Gemstone Caverns) Exile a card." is asked over the
  table with the hand glowing and "Submit 0" at the lower right. An opponent's
  revealed Devourer of Destiny stands in the Revealed Cards pile at the upper
  left of the table until its trigger at their first upkeep. The revealing
  player's own table shows no pile (FHDdnadkX70 4:51.5, Jid9FrYiQSs 23:25.0,
  Jid9FrYiQSs 23:28.0, tovCPHl-gOM 7:24.0).
- **Ordering cards on a library.** Cards a player puts back on their library in
  an order of their choice (Halimar Depths, and the cards a look leaves on top
  or on the bottom) lie in one row under "Order Cards", the library's top card
  at the right: "Bottom" is written under the row's left end and "Top" under its
  right. A card dragged along the row goes where it is let go. A scry lays its
  cards in the same kind of row, with the library among them, and cards put back
  from the hand keep their own screen (exception 8). Ponder's "Order Cards",
  over "Drag cards to order them on top of your library.", has the three cards
  in a row with Bottom under its left end and Top under its right; Brainstorm's
  has the same ends (Qrd11-wXZrk 8:04.0, AhTcvQ-lQQQ 4:59.0, AhTcvQ-lQQQ 3:28.0,
  XQi0k3X_Zu0 17:10.5, AhTcvQ-lQQQ 2:01.0).
- **Other numbers.** Each kind of unspent mana appears to the left of its
  player's life total as a small symbol with its count, including one. A
  permanent's power and toughness update in its badge. Each raised number is
  tinted against its printed value. The pool shows one colored symbol and count
  per kind. The opponent's pool also shows the count. A permanent's power and
  toughness box flashes as its numbers change. Urza's Saga's Construct tokens
  grow from 5/5 to 6/6 on their plaques as another artifact enters. With It That
  Heralds the End on the battlefield, Glaring Fleshraker shows 3/3 and Eldrazi
  Linebreaker and Sowing Mycospawn show 4/4. Both raised numbers use blue ink
  (2VW6ZzmS8U4 1:39.75, tovCPHl-gOM 44:02.8, IACoyoys7w8 37:32.6, FHDdnadkX70
  7:00.05, IEXcjBn3BXk 42:34.4, mO8wiR8IHXU 38:51.5, FHDdnadkX70 8:22.0,
  pA-b71DMGcs 32:14.0).
- **Passing to the end step.** "End Turn" passes until the end step, or the
  player's next stop where the end step is not one, through every spell and
  ability the opponent puts on the stack meanwhile. It stops sooner only for a
  decision other than priority, such as declaring blockers; "Resolve" beside it
  is the way to stop at the opponent's next spell (by-sqo, by-xuku). The button
  reads "End Turn" over "To End", and goes blank while it passes (SswBO8aOOgc
  21:00, WQiYBv23buw 37:52, jD7VqaT8VC8 45:29).
- **Paying with snow mana.** The payment of a spell that asks whether, or how
  much, {S} was spent to cast it names the snow mana its default spends: "Pay
  With" and an {S} for each snow permanent it taps, in place of "Auto Pay". Any
  other payment, and one whose default taps no snow permanent, keeps "Auto Pay".
  Berg Strider asks "Pay {4}{U}." with Cancel and "Pay With {S}", and Blood on
  the Snow shows "Pay With" and five {S}. The lands that can pay are outlined,
  and those the button would tap turn orange under the pointer. Once the spell
  is paid for, a blue "Spent:" and the {S} spent stand over its rules text on
  the stack (ZHtP28qXqKs 39:49.0, ZHtP28qXqKs 42:20.0, ZHtP28qXqKs 31:06.5,
  ZHtP28qXqKs 31:08.5).
- **Permanents that leave.** A permanent that is not a token dissolves where it
  is: destroyed, it breaks into ash at its slot; exiled, it becomes a vortex
  there. Nothing flies to the pile. What it leaves room for closes up only once
  it has gone (by-1ug). A destroyed creature glows and falls to ash over about 1
  s; the spell then goes to its graveyard. The row closes up after the permanent
  is gone (RwKoGGUmw2k 27:36.4, bJQDi6NIrZA 51:46, TbrYIs2juCw 30:37,
  5UHzpVvUkfI 58:17.0, 3sEoP_s4DQE 24:49.6).
- **Phyrexian mana.** A cost with Phyrexian symbols draws each as the Phyrexian
  symbol on its color's disc wherever a cost is drawn: the card, the stack card
  and the payment. Casting such a spell first opens "Select Cost" over "Φ
  represents a cost of 2 life.", with the cost drawn symbol by symbol: a symbol
  only mana pays is drawn as itself, and each Phyrexian symbol is a button
  showing its color's symbol while it is paid with mana and the Phyrexian symbol
  while it is paid with 2 life. A press switches that symbol. A symbol whose
  switch would leave a cost the player cannot pay, such as more life than they
  have, cannot be pressed. "Done" answers with how many are paid with life, and
  "Cancel" takes the cast back. The target comes next, then the payment of the
  mana left, and the life is lost as the cost is paid. Dismember's cast opens a
  full-screen "Select Cost" browser over "Φ represents a cost of 2 life." about
  1 s after the card reaches the stack. The cost row sits in the middle: the
  generic "1", then each Phyrexian symbol as its color's symbol with a small up
  arrow above it and a down arrow below. Clicking an arrow flips that one symbol
  to Φ. "Done" (orange) and "Cancel" (blue) sit under the row, and "View
  Battlefield" at the upper right. After "Done" comes "Target a creature.", and
  the life total drops by 2 for each symbol paid with life, with a red "2"
  beside it each time (g_Oit-lEcs4 10:48.0, g_Oit-lEcs4 10:49.0, g_Oit-lEcs4
  10:52.5).
- **Plot.** Pressing a hand card with plot opens "Choose One" over "Click an
  option below to select it.", with the spell as its full card at the left and
  the plot action at the right, as an ability's card with the card's name above
  it and "Plot" and its cost as its text. The way that is not possible now is
  dimmed. Choosing plot taps the lands, puts nothing on the stack, and flies the
  card to the right end of its owner's hand fan, or for an opponent face up to
  their exile pile. For both players a plotted card wears the spiked wheel of a
  spur in its top-left corner, however it became plotted. Its owner sees a cost
  of 0 on it from the turn it was plotted, plus what an effect adds, and the
  opponent sees no cost. It has no playable outline until a turn on which it can
  be cast. Hovering it shows "Plotted" over "This card may be cast as a sorcery
  on a later turn without paying its mana cost.", and "Entered Exile this turn."
  in the turn it was plotted. Arena's third note, "Cost Modified", is left out,
  since the badge and the note say why the cost is 0. Dragging Dust Animus or
  Highway Robbery out of the hand opens "Choose One", the full card at the left
  and a card rounded at the bottom at the right, with "Ability" as its type
  line, "Plot {1}{W}" as its text and the card's name above it. The lands tap
  and nothing goes on the stack. The card breaks up into dark smoke where it lay
  in the hand, and a burst of flame and smoke sweeps past the player's portrait
  to the right of the hand, where the card appears about a second later. It
  waits there face up, apart from the hand, with a cost of 0 and a gold sunburst
  badge at its left edge, and hovering it shows "Cost Modified", "Plotted" and
  "Entered Exile this turn." From the next turn it has the outline of a playable
  card. Seething Song, plotted by the opponent's Aven Interrupter, goes to the
  end of its owner's hand row in the same flames (KjeB9GiU-3c 1:02:14.0,
  KjeB9GiU-3c 1:04:45.0, KjeB9GiU-3c 1:04:46.4, KjeB9GiU-3c 1:04:54.0,
  KjeB9GiU-3c 1:21:23.33, nBj2ikeYCtk 25:54.0).
- **Reminder text on an ability's card.** The card of an ability on the stack,
  and of an activated ability in a chooser, leaves out the ability's reminder
  text, so a keyword ability says only its keyword and cost. A choice between
  two abilities that say the same words keeps it. The inspected card shows its
  whole text. The stack says "Swampcycling {1}", "Eternalize {2}{G}{G}" and
  "Cycling {X}{1}{U}", which the chooser says too, and the exert trigger of
  Glorybringer ends at "an opponent controls." (3sEoP_s4DQE 16:51.0, Qy_lGXCxs2w
  29:15.0, ESfG6j5tDn8 27:07.17, 3sEoP_s4DQE 26:22.5).
- **Revolt.** Revolt uses the usual spell and target presentation. The ability
  word appears on the card, and the spell on the stack has a gold arch over a
  disc at its top-left corner for both players, whether or not a permanent has
  left. The players' areas have no Revolt badge. Fatal Push shows the ability
  word in its rules text and points to the targeted creature from the stack,
  with a gold arch over a disc on a dark tile at its top-left corner. Nothing by
  the life totals says that revolt is on (9-iWvWANENU 9:24.5, 5UHzpVvUkfI
  48:42.0, 4NAmeM3Eoj4 17:24.0).
- **Role tokens.** A Role token is created already attached: it appears behind
  the left edge of its creature, as an Aura settles ("Equipment"), from either
  seat, and the creature's power, toughness and keyword badges (including ward)
  update in the same moment. Hovering the creature lists what the Role grants
  below its card face, and a Cursed Role's 1/1 numbers tint against the printed
  ones ("Other numbers"). A second Role of the same player on that creature
  appears behind it the same way, the creature's numbers change once from the
  old value to the final one, and then the first leaves as a token leaves the
  battlefield. When Redtooth Genealogist's trigger resolves, the creature's
  power and toughness turn 2/2 in blue ink with the ward badge at its lower left
  corner, the Royal Role strip stands behind its left edge a tenth of a second
  later without flying, and hovering the creature shows Ward {1} in blue in its
  text. The opponent's Monster Role sits upright behind the left edge of the
  creature it was created on, and goes with it when it attacks. A creature with
  several attachments shifts them one behind another to the left. No recording
  shows a Role replaced by a second one (Ex72dU81FNg 20:41.0, IT6nwh6HtYk
  30:26.0, T83EnnSBzLA 5:22.0).
- **Rooms and unlocking a door.** A Room lies on its side among the other
  permanents, so that its halves read from left to right, and stands upright
  while it is tapped. Each locked half is dimmed under a large keyhole, for both
  players. A click on a Room with a door you can pay for opens "Unlock" over it,
  with the Room and the lit lands that would pay in view, and spends nothing
  until that is pressed. A click elsewhere or Cancel closes it. The mana streaks
  to the half, which lights up once while its keyhole fades, in about 0.3 s, and
  then its ability rises. On the stack a Room spell, and the ability of a door,
  show that half alone and upright. The inspector shows the whole card on its
  side. "Choose One" shows the two halves of a Room side by side as upright
  cards, and the spell on the stack is the half that was chosen. The permanent
  lies on its side in the back row, its locked half with a pale keyhole over a
  dimmed text box. A click on it opens one button over it, "Unlock", and the
  lands that will pay glow orange. After the press, streaks of mana run from the
  lands to the Room, the half flashes, the keyhole is gone and the ability named
  after that half rises to the stack. Hovering the Room shows the whole card on
  its side (0f6xcsv1cA8 16:27.0, 0f6xcsv1cA8 16:34.0, 0f6xcsv1cA8 17:09.0,
  0f6xcsv1cA8 17:14.7, 0f6xcsv1cA8 43:00.0, 0f6xcsv1cA8 43:02.7, 0f6xcsv1cA8
  30:49.0).
- **Sacrificing something attached.** A Role, an Aura or an Equipment behind a
  permanent is picked by itself when it can be sacrificed. On desktop the strip
  that shows beside its host has the outline, a press on the strip selects it,
  and the whole card is shown while the pointer is over the strip. A host that
  can't be sacrificed has no outline and can't be selected. On the phone a
  permanent and what is attached to it are one touch target, so the host shows
  the outline for what lies behind it, and a press opens the viewer with the
  host and its attachments. Only what can be sacrificed has an outline there and
  can be selected. The press opens the viewer also when the host can be
  sacrificed itself. When the viewer closes, the host shows the outline of a
  selected card if it or something behind it is selected. A cast with bargain
  asks "Sacrifice an artifact, enchantment, or token." after the mana is paid,
  even when only one permanent can be given up, and a cast with casualty asks
  "Sacrifice a creature with power 1 or greater." the same way. Any other
  sacrifice cost with one candidate is paid without a question. Hamlet Glutton
  is bargained with a Royal Role behind Rootrider Faun as the only permanent
  that can be given up. The question appears all the same. The strip of the Role
  has a cyan outline and the Faun in front of it has none. The whole Role is
  shown while the pointer is over the strip, and the outline turns orange once
  the Role is selected. The Role leaves from behind the Faun before the spell
  resolves (Ex72dU81FNg 1:12:32).
- **Saddle.** Activating a saddle ability opens crew's creature pick under the
  title "Saddle {count}", with Auto Pay and Submit. Activating Caustic Bronco's
  Saddle 3 titles the creature pick "Saddle 3" (3sEoP_s4DQE 54:04.0, 3sEoP_s4DQE
  54:08.0).
- **Separating cards into piles.** A player who separates cards into piles, as
  Curator of Destinies has its controller do, sees "Divide Cards Into Piles"
  over two boxes, one over the other. All the cards start face up in the lower
  one. A drag or a click moves a card between them, and a card moved to the
  upper box turns to its card back on the way. The pointer over it shows its
  face with "Private Information". "Done" confirms, also with a pile empty. The
  player who chooses sees "Select a pile": the face-down cards as card backs
  over "Pile 1", and the face-up cards over "Pile 2", side by side, or one over
  the other on a phone. Each pile has its own "Choose" button under it, or at
  its left on a phone with no height for that, and no key chooses a pile.
  Nothing on screen names a face-down card to the player who chooses. Cards
  revealed to every player first, as Intrude on the Mind reveals them, use the
  same two prompts with both piles face up. Those are not seen in Arena. "Divide
  Cards Into Piles" stands over "Drag cards to move them between piles. The top
  pile will be face-down.", with the cards face up in a lower row and one "Done"
  button. A card dragged to the upper row turns to its owner's card back. The
  opponent's Curator of Destinies shows "Select a pile" over "Choose a pile.": a
  tight fan of two card backs over "Pile 1" at the left, and one of three faces
  over "Pile 2" at the right, each over a blue "Choose" button. The card on the
  stack is hidden meanwhile, and "View Battlefield" is at the upper right. The
  chosen pile then flies to its owner's hand and the other to the graveyard
  (QPaMM489gGE 1:02:40.0, QPaMM489gGE 1:01:24.0).
- **Spectacle.** A spell cast for its spectacle cost wears a golden badge of a
  horned mask in its top-left corner while it is on the stack, for both players.
  One cast for its mana cost has no badge. When an opponent casts Skewer the
  Critics for its spectacle cost, the card on the stack has a golden mask, split
  down the middle, on a dark tile at its top left. Spawn of Mayhem has the same
  tile, and there the word "Spectacle" in its text is faint grey (AhTcvQ-lQQQ
  11:55.0, LnC4VDdzG6E 24:55.8).
- **Speed.** A player with a speed has a tile at the left edge of the table, on
  the side of their lands that faces the middle: a plate with the number on a
  black disc, and right of it four chevrons that point away from the player. As
  many are filled as the speed, counted from the tip: blue, green, yellow and
  red. The others are outlines, and a glow runs through the filled ones toward
  the tip. A player with no speed has no tile, and the tile comes with nothing
  on the stack. The rise of a speed is an ability card on the stack titled
  "Start Your Engines!" with the new number on its picture. It leaves the tile
  and a line joins the two. As it resolves the number changes and the next
  chevron fills with a flash. When a speed falls the chevron empties with no
  flash. The rows of cards beside the tiles keep clear of them. A painted
  landscape rectangle about 6% of the window's width stands with its middle at
  about 5% of the width, and at 26% of the height for the opponent and 59% for
  the player, with the speed on a black disc. Four chevrons in a column on its
  right point up for the player and down for the opponent, filled from the tip
  in blue, green, yellow and red, the rest in outline; the filled ones pulse one
  after the other. When an opponent has lost life a small card leaves the tile
  and lands on the stack as "Start Your Engines!", with the new number on the
  disc and a thin line hanging from it to the tile. The number on the tile
  changes and the chevrons brighten as the ability resolves (4KQXE9AfCUs
  24:36.0, 4KQXE9AfCUs 24:38.0, 4KQXE9AfCUs 24:38.5, 4KQXE9AfCUs 24:40.5,
  4KQXE9AfCUs 1:04:52.0, 4KQXE9AfCUs 1:07:15.0, LlEZQipqraI 33:27.0).
- **Split cards and aftermath.** A split card is the whole card in the hand and
  in the piles. On the stack, and in the choice of ways to cast it, each half is
  an upright card of its own, with its own name, cost, art and text. A card in
  the graveyard whose half with aftermath is all its owner may cast shows that
  half alone in the hand row, for both players. If an effect lets them cast the
  other half from there too, the whole card is shown. Commit // Memory lies in
  the hand as Commit, and the raised card shows both halves side by side.
  "Choose One" shows Commit, then Memory and the whole card dimmed, and the
  spell on the stack is Commit alone. When it resolves, Memory alone stands in
  the hand row with its own cost in violet wisps. No recording shows Memory
  being cast (E5Hzcz9AWLk 11:45.5, E5Hzcz9AWLk 11:46.5, E5Hzcz9AWLk 11:47.0,
  E5Hzcz9AWLk 11:50.5).
- **Station and the station threshold.** A station ability goes on the stack at
  once, dimmed until its cost is paid, under "Tap a creature to add charge
  counters equal to its power." Every other untapped creature the player
  controls has the usual outline, summoning-sick ones and those with power 0
  included, and one click taps it and pays, with no Submit. Cancel takes the
  activation back. As the ability leaves the permanent, cyan light flares round
  it and three sheets of a blueprint open over it and fade. From then until the
  ability leaves the stack the permanent stands in a blue hexagon of light,
  which sends out a thin ring every two seconds. As the ability resolves the
  card and the hexagon flash cyan, short streaks fall into its upper right
  corner and the count changes, in about 0.7 s. Both players see all of it. The
  permanent's charge counters, 0 included, are on a small square plate at the
  lower left of the card, before its other labels: dark until its first station
  symbol is reached and brown from then on. Hovering the card lists its station
  symbols, those reached at full strength and the others dimmed. A Spacecraft
  that becomes a creature joins the creatures' row with its power and toughness,
  and a Planet stays among the lands. Not seen in Arena, and built from what it
  shows: an ability that is countered leaves no flash and its hexagon fades,
  several abilities of one permanent share one hexagon, and a permanent that
  falls below its threshold goes back to its row with no light. The Baseline
  tier and reduced motion show a still blue outline in place of the hexagon and
  no sheets or streaks. The prompt reads "Tap a creature to add charge counters
  equal to its power." over cyan outlines, with Cancel, and one creature pays.
  The Seriema's ability lifts from it to the stack, where its plate reads
  "Station". Cyan light and three sheets of a blueprint play over the card for
  about a second, and it stands in a blue hexagon that sends out a ring every
  two seconds. When it resolves the card flashes cyan, streaks fall into its
  upper right corner and the plate changes from 1 to 5. The next one brings The
  Seriema to 7 and it moves to the creatures' row. A Planet, Adagia, stays among
  the lands. The plate is black with a grey edge at 0 and 1, black with a tan
  edge at 4 and 5 of The Seriema's 7, and brown on Wedgelight Rammer at its 9
  (lD1ugQMKlDo 1:01:17.0, lD1ugQMKlDo 1:04:15.2, lD1ugQMKlDo 1:04:16.6,
  lD1ugQMKlDo 1:06:13.0, T3rHEyTB-xw 5:20.3, T3rHEyTB-xw 5:21.6, T3rHEyTB-xw
  5:33.1, T3rHEyTB-xw 25:41.0, T3rHEyTB-xw 28:19.5).
- **Stun counters.** A stun counter is a grey disc down the permanent's right
  edge with a snowflake before its count, named "Stun Counter" in the inspector.
  A tapped permanent with a stun counter also wears the lock in its top corner
  until the counters are gone. The stunned permanent is tapped and carries a
  round counter badge with its count at the upper right; blue chains are wrapped
  across it while it stays tapped. Hovering it names "Stun Counter: If a
  permanent with a stun counter would become untapped, remove one from it
  instead." (5UHzpVvUkfI 27:56.0, 5UHzpVvUkfI 28:08.0, 0VsYGs88NXA 31:14.0).
- **Summoning sickness on the battlefield.** From the moment a summoning-sick
  creature lands on the battlefield, a slate-blue effect orbits over its art.
  Enhanced draws two tapered strokes of mist. Baseline draws a softly shaded
  oval ring. The effect follows the card when it taps and disappears when the
  creature loses summoning sickness. The opponent's Magus of the Moon has dark
  smoke circling over its art after it lands. The smoke continues after the turn
  passes to the other player (AhTcvQ-lQQQ 15:35.0).
- **Suspected creatures.** A suspected creature wears a small badge with a
  hatted face in the row of badges at the lower left of its card, until it
  leaves the battlefield or is no longer suspected. The badge comes with the
  light that plays on a permanent an effect changes. Both players see it. Under
  the inspected card are the abilities it has for as long as it is suspected,
  "Menace" and "This creature can't block." A small yellow badge with a face in
  a hat appears at the foot of the card, at the left, and the card gets a purple
  glow, as the ability resolves and before its next instruction (vYdcbVfqAvQ
  43:18.0, vYdcbVfqAvQ 1:08:00.0, VBLoMG5n7uQ 15:37.0).
- **Taking cards from a private look.** A private look that puts cards into the
  hand and the rest on the bottom of the library shows Choose One or Choose Two
  over the instruction to put that many into the hand. The cards share one tray
  and Submit counts the selected cards. Flow State shows three cards and says
  Choose One over Put one of them into your hand. or Choose Two over Put two of
  them into your hand. The Submit button counts the selection (SN9QFe2kM4Y
  54:07.5, y1U1ASq94mY 18:59.0, y1U1ASq94mY 19:00.5).
- **Taking cards onto the battlefield from a private look.** The player sees all
  the cards in one fan. Only eligible cards glow. Choose Up To Two appears over
  the instruction without the words from among them. Submit counts the picks and
  can submit zero. Collected Company shows six cards under Choose Up To Two and
  Put up to two creature cards with mana value 3 or less onto the battlefield.
  The button reads Submit 0 before a pick and Submit 1 after the first
  (nBj2ikeYCtk 0:06.5, nBj2ikeYCtk 4:02.5, nBj2ikeYCtk 20:18.0).
- **Targeting a permanent.** A spell or ability that asks for one permanent
  names the kind of permanent in its targeting instruction, which stands across
  the middle of the table with Cancel and Submit at the lower right. Only the
  eligible permanents are marked to pick. The confirmed arrow connects the stack
  item to the chosen permanent. Karakas asks "Target a legendary creature."
  before the ability returns the creature to its owner's hand. The opponent sees
  the ability and its arrow, then the card move away from the battlefield
  (UrGalw_f35w 44:59.0, iRr-GeSF0lI 28:50.0, UrGalw_f35w 40:26.0, IACoyoys7w8
  6:43.5, IACoyoys7w8 6:55.1).
- **Targeting a spell.** With one spell on the stack, a spell that targets a
  spell takes it with no prompt and no Confirm. With more, a "Choose One"
  browser of the stack, "Target a spell.", opens with nothing preselected,
  Submit and Cancel (by-2lwc, by-69ps). Counterspell and Mana Leak at a lone
  spell go straight onto the stack; Spell Pierce over two spells opens the
  browser at "Submit 0" (vPdoSA5H5xU 21:36.5, qF4GF-vfc8Y 23:58.5, jD7VqaT8VC8
  17:54.5, SN9QFe2kM4Y 26:54.0, pE4XSNi-nZc 40:55.0).
- **The city's blessing.** A player with the city's blessing has a badge of the
  monarch's kind, a dark plate with a gold city, in their designation badges'
  place, after the monarch's and the initiative's when they hold those. It grows
  in as it fades in when the player gets the blessing. Both players can have it
  at once, and each then has a badge of their own, named "Your City's Blessing"
  or "Opponent's City's Blessing". It never changes hands, so it never glides to
  the other half. Arena's recordings show only one player at a time with the
  blessing. When a player gets the city's blessing, a shield-shaped plate with a
  picture of a golden city pops in with a flash at the left edge of the table in
  their half, where the monarch's badge stands, and stays there for the rest of
  the game (uzg_P976qhc 55:27.5, uzg_P976qhc 55:31.0).
- **The hand's fan.** Your hand's cards lie along one circle over the near edge,
  about 14 card widths across, on the desktop and the phone. A card's turn and
  how far it sinks follow its distance from the fan's middle, so a crowded hand
  lies nearly flat and a spread one curves, and no card turns or drops further
  than its neighbors. the client shows the printed cost on the card face.
  Inspecting a card reveals its printed cost when a neighbor covers it. Measured
  from whole-table frames: a card's turn grows by about 0.0275° for each pixel
  it lies from the middle, with cards 180 pixels wide on a table 1920 wide, at
  5, 6, 7, 8, 10 and 18 cards. Its outer cards turn about 11° at 8 cards and 14°
  to 15° at 10 and 18. Cards sit about one card's width apart until the hand
  reaches the turn button, then close up. Each card's mana cost floats above its
  top right corner, over the card beside it, so that every cost shows at 10
  cards (nBj2ikeYCtk 1:07.0, sybcO8S7x6A 24:27.0, FGsR_FGChOU 2:25.0,
  kvVLJ_cS_KE 6:24.0, uzg_P976qhc 17:20.0, \_IBqPx0gcag 12:00.0, sybcO8S7x6A
  51:04.0).
- **The Incubator token.** An Incubator token enters among its controller's
  noncreature permanents with its +1/+1 counters on a counter disc. When it
  transforms it turns over and becomes a Phyrexian artifact creature in the
  creature row, keeping its counters. After Sunfall the streamer's Incubator
  sits on the table with a disc showing 3. Activating "2: Transform this token."
  turns it over where it lies into a red Phyrexian 3/3 that keeps the disc, and
  it then moves into the creature row about a second later (UrGalw_f35w 49:04.5,
  UrGalw_f35w 49:06.5, UrGalw_f35w 49:07.5).
- **The kept opening hand.** When the opening closes, the screen over the table
  goes at once, and the hand it showed drops from there into the hand at the
  near edge in about an eighth of a second, slowing as it lands. On the phone
  the cards drop from the opening's rows. Nothing appears in the hand from
  nowhere (by-qmbe). Arena's opening screen vanishes in one frame, and the hand,
  still fanned in the middle of the screen, falls into the hand at the bottom,
  most of the way in two frames of 30 and at rest after four (3SEgIYXJgdQ
  13:33.95, 2VW6ZzmS8U4 6:56.25, 2VW6ZzmS8U4 14:07.75).
- **The local player's scry.** The shaded table shows Scry over "Drag cards to
  put them on the top or bottom of your library.", one box holding the face-up
  cards and a card back for the library in one overlapping row, BOTTOM under the
  box's left end and TOP under its right, and Done. On the desktop the heading
  is centered above the box and Done is centered below it, as for a surveil
  (E5Hzcz9AWLk 9:03.0, E5Hzcz9AWLk 27:23.5). A phone narrows the cards by up to
  a third where that shows every card, as for a scry of five, and scrolls a
  longer one. The cards left of the card back go to the bottom of the library
  and those right of it stay on top, the rightmost on top of all; a card dragged
  across the card back changes pile (SN9QFe2kM4Y 29:18.5, IHPV6yRaFlk 19:58.0,
  Q-Hlet3WXig 15:53.5, FHDdnadkX70 6:24.5, HZqIS7wFshc 34:54.5). Surveil shows
  Graveyard and Library boxes, with a card back behind the face-up cards in the
  Library box. Explore asks about its one card in the same two boxes, and the
  card starts in the Library box (dozRqzCdFbc 30:03.5). Done closes the tray and
  returns the cards to their piles at pile size. A scry result pill can read
  “Scry: 1 top, 1 bottom.” (by-8qq, by-2wn7, by-kyig, by-1mrh). Surveil has the
  heading “Surveil” above a line explaining how to drag the cards, a Graveyard
  box on the left, a Library box in the middle, the resolving trigger on the
  right and Done below the boxes. The Library box retains a card back when the
  player moves every viewed card to the Graveyard box (SN9QFe2kM4Y 14:50.5,
  SN9QFe2kM4Y 14:52.7, SN9QFe2kM4Y 13:08.5, iRr-GeSF0lI 21:16.5, 3SEgIYXJgdQ
  7:04.7, 2VW6ZzmS8U4 12:47.5).
- **The monarch.** The monarch has a badge, a dark plate with a gold crown, in
  its holder's half of the table. On the desktop it stands at the left edge: in
  the viewer's half beside their creatures, in the opponent's half beside their
  lands. On the phone it stands right of the middle of its holder's side of the
  table, under the menu button for the opponent. While the viewer has a prompt,
  their badges move to the left of their life total, because the prompt's button
  at the right end of their strip widens with its label. A first monarch's badge
  grows in as it fades in. When the monarch changes hands, the badge glides to
  the other half in 0.27 s. Hovering the badge, or resting a finger on it, shows
  the card "The Monarch". The monarch's triggered abilities go on the stack as
  the card "The Monarch", each with only its own sentence. The badge moves as
  the ability that makes a new monarch resolves, before anything after it
  happens. A creature Palace Jailer exiles goes to its owner's exile like any
  other exiled card, not under the Jailer. A shield-shaped plate with a crown on
  a cushion stands at the left edge of the table, above the holder's avatar,
  while they are the monarch. A burst plays at the avatar when they take it.
  When the monarch changes hands, the plate glides straight along the edge to
  the other half in about a quarter of a second. Hovering it opens the card "The
  Monarch" with both of its sentences. Each of the monarch's triggers goes on
  the stack as that card with its one sentence (5UHzpVvUkfI 36:19.0, 5UHzpVvUkfI
  36:21.0, gIhJjyoJ0_M 38:23.0, gIhJjyoJ0_M 38:23.95, gIhJjyoJ0_M 38:28.5,
  RwKoGGUmw2k 1:00:11.0).
- **The opponent's turn.** Arena's "Opponent's Turn" label shows in the action
  button's place (exception 9 adds the thinking indicator beneath the opponent's
  orb while the AI is deciding) (by-58n, by-7ih, by-oyx).
- **The order of a cast's steps.** A cast asks its modes first, then the value
  of X, then each target, then the payment. Kozilek's Command asks Choose Two,
  then Select a value for X., then Target a player. (1 of 2). Chalice of the
  Void and Green Sun's Zenith ask X, then pay with Cancel and Auto Pay
  (FHDdnadkX70 6:12.5, GMOLhMTuijg 10:08.5, Qrd11-wXZrk 20:44.5).
- **The owner's madness offer.** When the madness trigger resolves, only the
  owner sees the exiled card under “Select Card to Cast” and “Cast for madness
  cost or put into graveyard.” Selecting the card starts the cast. Cancel
  returns to the offer. Decline puts the card into its owner’s graveyard. If no
  cast is possible, it goes there without an offer. The ability stays on the
  stack while the owner chooses. Decline sits below the card and View
  Battlefield at the upper right. Inspecting Voldaren Pariah shows its back
  beside the front. The opponent sees Fiery Temper’s ability and then the spell
  above Grab the Prize (rg0z2C27a5s 19:14.5, rg0z2C27a5s 19:17.0, rg0z2C27a5s
  22:01.5, rg0z2C27a5s 22:03.5, 2tqQUXqz5xs 33:04.5, 2tqQUXqz5xs 33:05.0,
  2tqQUXqz5xs 33:05.5, T83EnnSBzLA 33:40.5, T83EnnSBzLA 33:42.0, T83EnnSBzLA
  33:43.5).
- **The result of a game won or lost.** In the Enhanced tier, when the result
  shows for a win or a loss, a thin flare flashes across the dimmed table in the
  first 0.15 s, three concentric rings open out of it one after another by about
  0.5 s while the title fades in at their middle, and both hold until about 1.3
  s and are gone by 1.9 s. They are gold for a win and violet for a loss. A draw
  or a stopped game has none, and putting the result aside hides it. The
  Baseline tier draws one flat burst and three flat rings that open and fade
  over the same times. Arena raises a spiked emblem where Vellum draws the
  rings, because Vellum shows no Wizards of the Coast mark, and the title does
  not yet move up as Arena's does after about 2 s. Arena flashes a flare, raises
  a spiked emblem behind the title and fades both as the title moves up and the
  rank panel arrives (`Bucket_Prefab.VictoryMatchEndDisplayPrefab`). The defeat
  display has the same shape in violet (UrGalw_f35w 51:13.0, UrGalw_f35w
  1:03:20.0, UrGalw_f35w 38:07.0, XQi0k3X_Zu0 15:11.5, XQi0k3X_Zu0 8:01.5).
- **The Revealed Cards between reveals.** The opponent's reveals appear in a
  small pile at the upper left. The pile lists the effect's revealed library
  cards together, including cards that will move to the graveyard. Opening the
  pile shows a centered viewer headed Revealed Cards. Done closes the viewer and
  leaves the small pile available. The game shows one effect's reveal at a time.
  A card revealed and then put where its face shows (a graveyard, exile, the
  battlefield, the stack) is not held up. A card chosen in secret and put onto
  the battlefield, as Show and Tell does, was never revealed and is not held up.
  The face of a card put into a library leaves the pile as the card goes.
  Nothing clears the pile after a time: it stays, across turns, until the player
  closes it with the cross on its pill or another effect's reveal takes its
  place. An opposing hand the player picks a card from is shown in that chooser
  and is not held up in the pile. An opposing hand revealed with no pick, as
  Cabal Therapy reveals it, is not held up either: the cards that stay in it are
  shown face up in its owner's hand row, as Arena shows a hand Grief revealed
  once the pick is made. The opponent's four revealed cards appear in one pile.
  Done returns from the centered viewer to the same pile. The pile stays with no
  input for over 20 seconds and through the turn's end, and each time it leaves,
  the cursor has just pressed the cross on its pill. A card the opponent puts
  onto the battlefield from their hand with Show and Tell also appears in the
  pile. After Grief's pick, the opponent's remaining cards show face up along
  the top edge in their hand, and no pile is drawn (krskVfn2v5Q 22:36.75,
  IHPV6yRaFlk 20:23.0, IHPV6yRaFlk 20:25.5, I3Te0m1bBFw 22:08.8, I3Te0m1bBFw
  29:45.5, tovCPHl-gOM 26:30.0, AhTcvQ-lQQQ 29:11.4, krskVfn2v5Q 45:42.0,
  3SEgIYXJgdQ 8:52.0, krskVfn2v5Q 46:21.25, IHPV6yRaFlk 47:19.0).
- **The Ring and Ring-bearer.** When the Ring tempts a player, their Ring badge
  appears in their designation badges' row with the Ring's emblem and its
  current level (1 to 4). While they control at least one creature, the prompt
  asks "Choose a creature to be your Ring-bearer." with each creature they
  control highlighted. The chosen creature wears the "Ring-Bearer" tag on its
  card. When Boromir, Warden of the Tower's ability resolves, Arena asks
  "(Boromir, Warden of the Tower) Choose a creature to be your Ring-bearer."
  with "Submit 0" and highlights every creature the player controls. Once
  chosen, The Ring emblem sits above the player's avatar and the creature shows
  "Ring-Bearer" when inspected (vh8OpGnYC1U 35:12.0, vh8OpGnYC1U 35:15.5).
- **The table's ambient light.** In the Enhanced tier the table always has slow
  ambient motion under the cards. Three soft warm light shafts fan in from past
  the window's top left corner, each swaying and brightening and dimming on its
  own 11 to 17 s period, with faint dust drifting outward along them. They are
  faint: where they are brightest they add about a quarter of a warm white to
  the cloth. Twelve small warm motes drift over the cloth at a third to four
  fifths of a card width a second. Each lives 5 to 8 s, fades in, twinkles
  twice, shrinks to half its size and fades out, and the next one appears
  somewhere else. Cards cover both the shafts and the motes. The Baseline tier
  draws none of this, so a Baseline table at rest needs no new frames. There is
  one default layer, not one per battlefield as in Arena. Each Arena battlefield
  is a lit 3D scene with slow ambient motion under the cards: light shafts
  slanting in from one corner, and particle systems of fireflies or dust motes
  (`Scene_Battlefield_FDN` keeps about 13 alive, each living 5 to 8 s;
  `Scene_Battlefield_DSK` about 10). The default scene,
  `Scene_Battlefield_Fallback`, has lights but no particles (IACoyoys7w8 1:07.0,
  kvVLJ_cS_KE 1:20.0).
- **The top card a player may look at any time.** While a permanent lets a
  player look at the top card of their library any time (Augur of Autumn), that
  card lies face up on top of their library for them. The other player sees a
  card back. With Mystic Forge, Bolas's Citadel or The Reality Chip on the
  streamer's side, the top card of their library at the bottom left shows its
  face, on top of the pile (Q-Hlet3WXig 8:05.0, gIhJjyoJ0_M 1:06:12.0,
  sybcO8S7x6A 13:52.0).
- **Tiered modes.** The spell goes to the stack and a card chooser opens with
  one face for each tier, which shows that tier's words alone. The tier's name
  and its cost with a plus sign, "+ {0}" included, stand above the face. One
  press on a face chooses the tier, and the target or payment prompt follows.
  There is no Submit. A tier that cannot be paid or has no legal target is dim
  and disabled, and the chooser opens even with one tier left, because the
  player may want to cancel. An instruction that every tier shares stands once
  under the heading. On the stack the words of the tiers that were not chosen
  are dimmed for both players. Fire Magic goes to the stack, the table and the
  stack card dim, and one face for each tier shows that tier's text, with its
  name over "+ {0}", "+ {2}" or "+ {5}". The face under the pointer grows. One
  click chooses it and the payment prompt follows. Cancel and View Battlefield
  are the only buttons. The stack card then prints the other tiers in pale ink.
  Ice Magic asks for its target after the tier and before the payment
  (9NBkUDWlVXc 32:15.7, 9NBkUDWlVXc 32:16.7, SKdweFR8E9s 1:13:03.3, SKdweFR8E9s
  1:13:05.7).
- **Tokens.** They appear at their slot; they do not fly out of their source
  (by-kgc, by-81h). Arena's appears whole with a short glow, about 0.1 s after
  its ability leaves the stack; a batch appears as one group (UrGalw_f35w
  17:38.4, WQiYBv23buw 23:57.0, iRr-GeSF0lI 21:58.3, SN9QFe2kM4Y 14:15.0).
- **Two creatures fighting.** A fight plays as a strike: the first creature
  lunges at the other as an attacker does at its blocker, and the other strikes
  back to meet it half way at the same time, as two creatures that strike each
  other in combat do. Each creature's damage shows as the blow lands. No streak
  leaves the spell or ability that made them fight. After Take Action, Kraul
  Harpooner (power 4) lunges with Arena's attack spline: it rears back and tilts
  from 1:56.8, hangs until 1:57.1, slams onto the flier at 1:57.3 as the table
  flashes and shakes, and drifts home by 1:58.7, about 1.9 s in all. The flier
  does not move. Both creatures' damage marks appear as the blow lands, and the
  flier is destroyed at 1:59.2 (kvVLJ_cS_KE 1:57.3, kvVLJ_cS_KE 1:58.7).
- **Two items on the stack.** Only the top item draws its target arrows. Each
  item beneath peeks out to the left of the one over it, and slightly above it,
  by a third of a card's width while the stack is short. All the items beneath
  share a fifth of the window's height of room to the left of the top item (216
  points on a window 1080 points tall), so from five items on the step narrows:
  at nine items each one shows a strip 27 points wide on such a window. From
  four items on, the stack displays its total count at the upper edge. When the
  strips would become too narrow to press, the items stand in rows instead
  (by-i88). A cyan arc runs from the top item to its target. Spell Pierce's arc
  at Mind Twist goes as Force of Will lands on it. The top card sits right of
  the one beneath, which shows about a third of its width beside it. A longer
  stack fans out to the left within a fixed width: each item beneath is turned a
  little further counter-clockwise, and its exposed strip narrows as items
  arrive, about 44 pixels of a 1080-pixel table at five items, 38 at seven, 27
  at nine (3SEgIYXJgdQ 44:58.5) and 25 at ten (tovCPHl-gOM 15:54.0), so the
  items beneath span about 220 pixels. Storm's stack first shows a count at four
  items. It rises as the copies arrive and falls as they resolve (3SEgIYXJgdQ
  44:53.5, 3SEgIYXJgdQ 44:58.5, tovCPHl-gOM 15:54.0, I3Te0m1bBFw 39:49.4,
  IEXcjBn3BXk 51:34.5, IEXcjBn3BXk 51:35.3, MnhyzykajXw 36:19.5, 5UHzpVvUkfI
  58:15, 3sEoP_s4DQE 46:55.5, EyXrltZ1IBE 34:26.5, IHPV6yRaFlk 56:44.3).
- **Undergrowth.** A card with an undergrowth ability wears a number badge, the
  creature cards in its player's graveyard, at the left edge of the card in
  hand, on a spell that waits on the stack for a player to respond and on the
  inspected card. In hand only its player sees it. The permanent has no badge.
  Kraul Harpooner has a symbol with the number 1 at its left edge while it is
  held over the table, on the stack and on its trigger's card there. The
  creature on the battlefield has none (kvVLJ_cS_KE 1:49.0, kvVLJ_cS_KE 1:50.3,
  kvVLJ_cS_KE 1:52.7).
- **Void.** Void uses the usual spell, ability and target presentation. The
  ability word appears on the card and in the ability's text, and the table has
  no separate Void mark. A void ability goes on the stack as any other does,
  with the ability word in its text: Hylderblade's trigger attaches it this way.
  Arena's card frame draws a small struck-through circle at the card's left
  edge, which is part of its frame artwork and which Vellum's own frames do not
  have (lD1ugQMKlDo 1:12:52.0, lD1ugQMKlDo 1:15:08.0).
- **Web-slinging.** As a web-slinging cost is paid, a white web is at once over
  the tapped creature that is returned. The creature whitens and flies out of
  the web to its owner's hand, and the web stays where the creature was until
  its threads come apart, about a second later. A double-faced creature shows
  its front face as it leaves. A token fades out under the web, and nothing
  flies. The spell is on the stack before that, and wears a golden web badge in
  its top-left corner until it leaves the stack. It is the same from both seats.
  Baseline graphics have the glow of any other return to a hand in place of the
  web. The spell is on the stack with a golden web badge at its top left while
  the opponent's mana flies to it. Then the tapped Leyline Weaver turns white, a
  web wider than the card appears around its middle within a few frames, and the
  whole card flies up to its owner's hand in about 0.5 s. The web stays, partly
  under the neighboring creature, and fades about 0.9 s after it appeared
  (VXnx3DA7NkQ 23:54.2, VXnx3DA7NkQ 30:01.53).
- **Whose turn it is and who must decide.** In the Enhanced tier the active
  player's life orb glows for the whole turn: a hot rim round the orb and a
  streak along its arms, orange on the viewer's orb and blue on the opponent's.
  From the beginning of combat to its end the glow's rim brightens, and a band
  of light runs round it once every two seconds, with no spikes (exception 10).
  While a player must decide, pale gold rays fan up from behind their orb,
  flaring as they come on and shimmering until the player acts; the opponent's
  thinking indicator (exception 9) still shows beneath their orb. Each glow
  comes up in 0.18 s and goes in 0.25 s. The Baseline tier keeps the orb's own
  orange flare for the active player and draws a pale gold burst of rays behind
  the orb of whoever must decide, with no combat mark. An extra turn has no mark
  of its own: the turn banner is shown again for the same player, as "OPPONENT'S
  TURN" is when Emrakul, the Aeons Torn's extra turn follows the opponent's
  turn, with no "YOUR TURN" between them. The white "3 >>" at the top right of
  those frames stays the same across the extra turn and is not a count of turns
  to come, so it is not drawn. Arena's avatar frame glows orange for the
  viewer's turn and blue for the opponent's (`Player_TurnFrame`,
  `Opponent_TurnFill`), grows spikes in combat (`Player_CombatFrame`), and fans
  pale gold rays from behind the avatar of the player who must act
  (`Player_DecisionGlow`, the prefab's `DecisionIndicator`). A second
  "OPPONENT'S TURN" banner opens an extra turn with no banner for the player in
  between, and no other mark (UrGalw_f35w 19:24.5, UrGalw_f35w 19:57.5,
  UrGalw_f35w 20:53.5, FGsR_FGChOU 39:29.5).
- **Wording.** Arena's exactly, case and punctuation too: "All Attack", "Choose
  attackers." Every prompt's title and buttons are one table in the session
  (`engine/crates/vellum_view/src/prompt/wording.rs`), each entry beside the
  recording moments that show it. A browser can show a heading above its
  instruction, as Choose Two does above Put two of them into your hand. A pick
  is confirmed by "Submit" and the number picked, an arrangement by "Done", a
  "may" by "Take Action" or "Decline". One mode uses "Choose One" over "Choose
  options." (gIhJjyoJ0_M 25:26.5). Repeated picks use "Choose 3" over "You may
  choose the same option more than once, 3 options remaining", with "Done" and
  "Cancel". Numbered targets say "Target a creature. (1 of 2)" (iRr-GeSF0lI
  1:04:36.83–1:04:38). On the receiving side of the edict, "Sacrifice a nontoken
  creature." appears with a disabled "Submit 0" (IT6nwh6HtYk 14:59.5). An
  annihilator trigger asks the defender "Sacrifice 6 permanents." with the
  digit, not the word, and with no Decline: every permanent is outlined, the
  button reads "Submit" and the number picked so far, and the permanents picked
  leave together (FGsR_FGChOU 39:32–39:37). Settings wording follows Arena where
  Arena's recordings show it: the Options menu names the Gameplay, Graphics and
  Audio sections (HZqIS7wFshc 19:14), which are headings in Vellum's one
  scrolling Settings card, and the Gameplay screen names Auto Tap (default on),
  Auto Order Triggered Abilities (default on), Auto Choose Replacement Effects
  (default on) and Full Control (Ctrl in the shortcuts table; HZqIS7wFshc 19:17)
  (by-u4g, by-a09o). Arena's Options menu lists Gameplay, Graphics and Audio;
  its Gameplay screen checks Auto Tap, Auto Order Triggered Abilities and Auto
  Choose Replacement Effects by default, and lists Full Control on Ctrl in the
  shortcuts table (HZqIS7wFshc 19:14, HZqIS7wFshc 19:17).
- **Words: connive's discard.** Connive's discard says what a nonland card gets:
  "Discard a card. (If you discard a nonland card, put a +1/+1 counter on the
  conniving creature.)", with Submit 0 until a card is picked. Arena words the
  discard with the reminder of connive, over Submit (\_IBqPx0gcag 7:59.5,
  \_IBqPx0gcag 8:40.5, \_IBqPx0gcag 9:31.5).
- **Words: discovering a card.** The card a player discovers is offered under
  "Select Card to Cast" over "Cast that card without paying its mana cost?", and
  the button that does not cast it says "Hand", because the card goes to the
  hand. A cascade's says "Decline". Arena shows the heading and the question
  over the card, with only Hand. The question starts with the name of the card
  that discovers, as "(Hidden Volcano)" (92KeSu_ByBg 23:32.5).
- **Words: landcycling's search.** Landcycling searches under "Choose Up To One"
  over "(Generous Ent) Search for a Forest card.", with Decline. Arena names the
  land type of the cycling card, in the opponent's turn too (krskVfn2v5Q
  41:43.0, FGsR_FGChOU 3:48.5, Qy_lGXCxs2w 5:50.0).
- **Words: modular's question.** Modular's dies trigger asks "Put +1/+1 counters
  on target creature?", answered Take Action or Decline, without its source's
  name in front (exception 14). Arena asks "(Arcbound Ravager) Put +1/+1
  counters on target creature?" in the opponent's turn, with Decline and Take
  Action (fCpA9w_6hI0 3:26.0, fCpA9w_6hI0 3:40.5, rjPyWNcNT_Y 15:08.5).
- **Words: playing a hidden card.** The play of the card hideaway exiled is
  headed "Select Card to Cast" over "Play the exiled card without paying its
  mana cost?", with Decline beside the card. Arena shows the heading and the
  question over the exiled card, with only Decline, in either player's turn
  (SN9QFe2kM4Y 28:26.0, SN9QFe2kM4Y 39:45.5, jD7VqaT8VC8 41:50.0).
- **Words: Tiered.** The Tiered chooser says "Tiered" over "Choose an additional
  cost." The heading reads "Tiered" over "Choose an additional cost."
  (9NBkUDWlVXc 32:15.7, SKdweFR8E9s 1:13:03.3).

## No Arena equivalent

- **A whole table leaving.** When a subgame begins or ends, or anything else
  takes cards from several zones at once with no event to say why, the cards
  leave zone by zone, and a new game's cards come to their zones the same way.
  The cards of one zone move together, and the next zone's begin 0.3 s later.
- **Chrome.** Round icon buttons; the log toggle top left; the bug button above
  undo with no gap kept for a missing button (by-kib, by-8g4).
- **Continuing a saved game.** After the player quits the desktop app with Quit
  Game, by closing its window or with Cmd+Q, the next launch opens the main menu
  rather than the game. When an unfinished game is saved, Continue is the menu's
  first button, with the focus ring on it, and it resumes that game. With no
  unfinished game, the menu shows no Continue. Starting a new game from Single
  Player concedes the saved one, as it concedes a game in progress. Every other
  launch resumes the unfinished game at once: one after a crash, after a lost
  graphics device, or on a phone, whose system can stop the app without the
  player quitting it.
- **Nothing overlaps.** The hand, the stack and their indicators never cover a
  control or each other. No layer of a library, graveyard or exile pile covers a
  card in play, for either seat, however long a row grows. The opponent's piles
  keep the band above their back row to themselves (by-biv, by-krxg).
- **Playground dock.** In a tools build, while a card's playground example is
  played, a button at the table's top edge, right of the log toggle, names the
  card, the example and its place among the card's examples. It opens a list of
  the examples, the one played now selected, with Back last. Choosing one ends
  the game and starts it. On the desktop \] and \[ start the next and the
  previous example, wrapping around, and R starts the current one again.
- **Suggestions are sensible.** The suggested untap targets and the auto-pay
  sources are the ones a player would pick (by-svq, by-ufmq).
- **The opponent's choice of top or bottom.** When the opponent puts a card on
  the top or the bottom of their library by their own choice (Subtlety's "their
  choice of the top or bottom"), a pill beside that library reads "Top" or
  "Bottom", or "Second from Top" where the card offers that place (Lost Days),
  as the card goes there, and fades as a scry's pill does. Your own choice gets
  none. Arena shows no words: the card only goes to the library (iRr-GeSF0lI
  1:01:07.5) (by-6dw5).
- **Undo.** Every answer can be undone, across turns and prompts, the cast and
  its payment together (by-2ml, by-96t, by-pwe).
- **Updating the app.** The Amethyst menu reserves a line inside the card for
  the spinner and "Updating". About shows the running version. A failure takes
  priority over the update line. The app switches versions when the main menu is
  on a page it can restore and no game, sheet, open list or edit is active. It
  then shows "Updated to v412" with the new release number for ten seconds.
  Matches and sheets never show update notices.
- **Why a click is refused.** An illegal click shows its reason at the permanent
  that forbids it (by-l2ez).

## Not seen in Arena

Built from motions and shapes Vellum already has. Arena has these, but the
recordings do not show them.

- **A battlefield row that scrolls.** A row with more cards than fit with a
  strip of each uncovered shows as many as fit and scrolls one group for each
  notch of the wheel or 48 points of a sideways drag. It shows no count of the
  cards off its ends: a row shrinks its cards far enough that it scrolls only on
  a board far larger than any game reaches. On a phone a crowded row collapses
  into one pile instead ("A crowded row on a phone").
- **A card returned face up or face down.** "You may return this card from your
  graveyard to the battlefield face up or face down" (Deathmist Raptor) asks its
  yes or no first. A yes opens "Choose One" with the card itself at the left and
  "Face Down Card" at the right, a 2/2 creature with no cost, as the chooser of
  a card with disguise shows it. Only the way up that was chosen is shown to the
  other player.
- **A card used instead of a mulligan.** While a player may mulligan with Serum
  Powder in hand, the mulligan prompt has a button with the card's name beside
  "Mulligan" and "Keep 7". Pressing it exiles the hand and deals as many new
  cards, and the prompt asks again. After a mulligan, the cards owed to the
  bottom are put there first, in the prompt that follows a keep.
- **A card whose art is still loading.** Arena downloads its art before a match,
  so its recordings never show a card waiting for it. Until a card's scan
  arrives, the card shows the stand-in picture with the opponent's thinking
  spinner turning in the middle of its art box, on a soft dark disc, over a slow
  pale light that sweeps across the art box (the Baseline tier shows a soft glow
  there that breathes instead of the light). A light alone was taken for the
  card's art, so the spinner is what says the art is loading. The spinner and
  the light fade out over 0.35 s as the scan appears. A card whose scan is
  already there shows none, in the hand, on the stack and on the battlefield
  alike. With Reduce Motion the spinner and the light stand still. A substitute
  card is never drawn in its place.
- **A choice made once for each opponent.** "For each opponent, tap up to one
  untapped creature you control" (Nihiloor) asks its controller once for each
  opponent, under "Choose One". With two or more opponents the line below says
  which one the pick is for, as "For Opponent 2". With one opponent there is no
  line.
- **A coin to ignore.** When Krark's Thumb has a player flip two coins for one
  and the coins differ, the bar asks "Keep one flip" with the buttons "Won" and
  "Lost", or "Heads" and "Tails" for a flip that nobody wins or loses. Two coins
  that agree ask nothing. The table then shows the kept flip as any coin flip,
  and nothing of the ignored one.
- **A commander on the battlefield.** A commander on the battlefield wears a
  "Commander" label at the foot of its card, drawn like the label of a copy, on
  every player's screen. A face-down commander wears it only for a player who
  may look at it. Brawl shows no mark on the card in the recordings, only the
  commander's name on its player's nameplate.
- **A condition that allows an extra mode.** Flame of Anor uses the modal card
  chooser. With a Wizard, the first pick adds a thumbnail of the chosen mode and
  makes Done available. Done advances to targeting with that mode. Picking a
  second mode advances to targeting with both. Without a Wizard, choosing one
  mode advances to targeting.
- **A cost paid as a spell resolves.** Mana streaks from its sources into the
  resolving spell or ability, as into a spell being cast. No such payment is
  seen.
- **A cost that chooses a creature or a warped card.** A cost that only chooses
  an object, as Close Encounter's does, is the existing single pick under the
  card's own words, "Choose a creature you control or a warped creature card you
  own in exile." Each object is picked where it lies: a creature on the
  battlefield, and a warped card at the right end of the hand's fan with its
  warp badge. One click answers.
- **A counter put or removed.** As Sigurd's boast ability resolves over a Saga
  with a lore counter, its controller chooses in the chooser a modal ability
  uses, under "Choose One". Two ability faces stand side by side, both with the
  art and name of that Saga: "Put a lore counter" at left and "Remove a lore
  counter" at right. One press on a face answers, and the Saga has the outline
  of a chosen object. If the effect is optional, Decline appears below the
  choices. A Saga with no lore counter gets one with no question. The other
  player sees the ability on the stack and then the counter change, never the
  question.
- **A creature put onto the battlefield until the end step.** A creature that
  Sneak Attack puts onto the battlefield, and that is sacrificed at the
  beginning of the next end step, carries no mark of it. It arrives as any
  creature put onto the battlefield from the hand does, and the sacrifice shows
  as any other sacrifice. Living weapon is the same: the Germ arrives and the
  Equipment attaches as "Equipment" says. In the recordings both Sneak Attack
  games ended in concessions before an end step.
- **A crowded row on a phone.** On a phone, held upright or sideways, a
  battlefield row whose cards do not fit at its smallest size stands as one pile
  where its first card would stand, with its stacked edge, no count, and the
  eligible mark if any card of it is eligible. Pressing the pile opens the
  viewer, headed with the row's name ("Lands", "Opponent's Creatures"), which
  lists the row's cards; pressing one there does what pressing it on the table
  does. The viewer closes when dismissed or when the prompt it was opened under
  ends. Cards fly to the pile and fan back out with the motions a row already
  has. Arena's recordings show no row this crowded.
- **A die to ignore or change.** When Bamboozling Beeble has a player ignore one
  of the dice that a player rolled, the chooser asks "Choose One" over "Choose
  one of your opponent's rolls to ignore.", with one option for each die, two
  that show the same number included, and no Cancel. When Night Shift of the
  Living Dead or Xenosquirrels lets the player who rolled change a result, the
  same chooser asks "Pay 1 life to change which roll?" or "Remove a +1/+1
  counter to change which roll?" with the results as they stand, and Decline
  below them. Taking a result asks "Increase or decrease the roll." with
  "Increase to 6" and "Decrease to 4", and only that answer pays. The permanent
  that offers the choice is outlined while it is made, Bamboozling Beeble like
  one that offers a change. Vedalken Squirrel-Whacker asks "Exchange which roll
  with base power or toughness?" in the same way, and then "Exchange the roll
  with which?" with "Base power: 2" and "Base toughness: 5" as two buttons, one
  above the other. With several such permanents, "Change a roll?" has the player
  pick one where it lies first. The dice are then thrown on the table once, with
  the results that count. Results stored on Centaur of Attention stand on its
  tag and in the inspector, "6, 6, 4, 2, 1", for every player. Its reroll asks
  "Reroll which results?" in the same chooser, with one option for each stored
  die, whose presses toggle it, and one button that is Decline with none chosen
  and Done with some. The dice chosen are then thrown together.
- **A draw that does not happen.** A draw that a rule stops, such as an
  opponent's second card in a turn under Narset, Parter of Veils, shows nothing:
  only the cards really drawn fly to the hand, and the effect goes on. Arena's
  recordings show Narset's static ability stop no draw.
- **A dungeon.** A dungeon in a player's command zone gets a plate in the place
  of their designation badges, after their emblems. The plate shows the
  dungeon's card and, beside it, the number of the room their venture marker is
  on, from the top, as a Roman numeral on the gold plate a Saga's current
  chapter wears. The plate's tip shows that room's name on the same gold over
  the card at full size. A venture that can enter several dungeons opens "Choose
  a dungeon" in the existing modes chooser, with an option for each dungeon that
  shows its card and is named with how many rooms its venture marker passes
  through to complete it, such as "Tomb of Annihilation (3–4 rooms)". A venture
  into a room that leads to more than one asks "Choose a room" in the same
  chooser, each option the dungeon's card with the room's name over it, as a
  modal spell's tier wears its cost, and that room outlined on the card in the
  gold ring a picked option wears, so that the options differ at a glance. Where
  the cards would be too small for the room's name at the least readable size,
  as on a landscape phone, each option is instead a line of the room's name and
  text. A room's ability goes on the stack as the dungeon's card wearing a plate
  with the room's name and text. A completed dungeon's plate fades out as the
  dungeon leaves, and the inspection of its owner's life total then lists how
  many dungeons they have completed and their names, such as "1 dungeon
  completed: Tomb of Annihilation", so a player can see whether Acererak the
  Archlich will still return to hand. No recording shows a dungeon, a venture or
  Caves of Chaos Adventurer.
- **A flanking, bushido or frenzy trigger.** A flanking, bushido or frenzy
  trigger goes on the stack as its source's ability card with the plate text of
  the keyword alone, "Flanking", "Bushido 1" or "Frenzy 1", in the shape of
  Arena's "Exalted" and "Battle cry" plates. The blocker's -1/-1, or the +N/+N
  or +N/+0 of the creature with bushido or frenzy, shows with the existing
  change of power and toughness as it resolves.
- **A free mulligan.** In a shared-deck game, when a player's opening hand
  qualifies before a regular mulligan, the mode mulligan prompt shows "Free
  Mulligan" in place of "Mulligan" above the primary "Keep 7" button. Taking it
  reveals the hand to the opponent in the Revealed Cards pile (showcase), and
  the faces leave the pile as the hand goes back into the shared library with
  the mulligan's motion and a new seven-card hand is dealt, so the old hand is
  not left face up beside the new one. While the player who took it waits for
  the other player to declare, the other player's opening shows "Your opponent
  has taken a free mulligan" under the title, where Arena's opening says "Your
  opponent has taken 1 mulligan and may take another", so the revealed hand
  reads as the mulligan's reveal and not as hidden information shown by mistake.
- **A guess at a secret number.** As The Toymaker's Trap's ability resolves, its
  controller reads "Choose a number." in the number picker, which offers only
  the numbers not chosen before for that permanent. The opponent who guesses
  then reads "Guess the number." over the same numbers. No other player is shown
  the number until the guess is made, and then both numbers are announced, the
  guess first. With one number left neither player is asked.
- **A guess at the top card.** As Gollum, Scheming Guide's ability resolves, its
  controller answers "Choose land or nonland" in the bar with the buttons "Land"
  and "Nonland". The opponent who guesses then reads "Is the top card of their
  library a land?", or "a nonland card?", with the buttons "Yes" and "No", and
  the card is then revealed to both.
- **A hand ability that puts a land onto the battlefield.** A land with an
  ability that puts it from the hand onto the battlefield, such as Talon Gates
  of Madara's {4}, is pressed in the hand as any card with two legal plays is:
  when Play Land and the ability are both legal, it opens the existing "Choose
  One" chooser listing them, and when only one is legal it is done directly.
  While the ability is on the stack the card stays in its owner's hand, shown
  face up to the other seat as a revealed card, and on resolution it flies from
  the hand onto the battlefield as a land play does. The card's enters ability
  that phases out up to one target creature uses the existing "up to one" target
  prompt and the phased-out look. No recording shows a land with a hand ability.
- **A hand in two rows.** In the client, a hand with more cards than one fan
  across the window holds with a strip of each uncovered, such as 60 cards, is
  laid in two or more fans, one behind and above the other, in hand order from
  the back fan to the front. Each card keeps a strip to press, and raises under
  the pointer as in one fan. Arena's recordings show no hand that large.
- **A land that is always a creature.** A land whose printed types include
  creature, such as Dryad Arbor, stands in the creatures' row from the moment it
  enters, with its power and toughness in its lower-right corner, and shows
  summoning sickness as any creature does. It is placed by the rule for an
  animated land ("A land that is a creature"), with no mark of its own.
- **A land-count cast restriction and a free-spell counter.** An opposing
  noncreature spell that exceeds Lavinia, Azorius Renegade's land limit cannot
  be cast. If the opponent casts a spell without spending mana, both players see
  Lavinia's trigger on the stack and the spell moves to the graveyard when
  countered. The recording \_R14oAqrau4 shows Lavinia at 1:56.5, with neither
  ability in play.
- **A line under the bug report's description.** The bug report sheet shows
  "Sends this report to Vellum's developer." under the description field, in the
  sheet's hint type, because filing the report sends it whatever the analytics
  switches say. Arena's recordings show no bug report sheet.
- **A linked exile returning.** The exiled card returns as its source departs,
  moving with it. No exiling permanent is seen leaving with its card returning
  (by-esr2).
- **A modal blast that can target any color.** Pyroblast uses the modal chooser
  and the usual target prompts. It can target a spell or permanent of any color.
  On resolution it counters a blue spell or destroys a blue permanent with the
  existing animations.
- **A modal blast that targets only blue.** Red Elemental Blast uses the modal
  chooser with the counter and destroy modes available according to which blue
  targets are present. It uses the usual target prompts and counter or destroy
  animations.
- **A monstrous permanent.** A permanent that has become monstrous wears a
  claw-marks badge in its top-left corner, beside the lock when it has one, for
  as long as it stays on the battlefield, even after it loses its abilities. The
  badge is the corner badge the lock, the adventure book and the warp mark use.
  No monstrosity card is in the recordings.
- **A payment every player may join.** As a spell with join forces resolves, it
  stays on the stack and each player in turn order from its controller reads
  "Pay any amount of mana." over "X is 4", what all players have paid so far.
  They set a number from 0 to what they can pay with the stepper, and one button
  answers: Decline at 0, and Pay with the number above it. Nobody is asked
  twice, a player who can pay nothing is skipped, and nothing takes a payment
  back. Until a player answers, the other seats see only whose turn it is to pay
  and the total, "Opponent 2 is paying (X is 4)". After each answer every player
  sees the new total announced as a chosen value is, beside the life total of
  the player who answered, in place of the one before. The last total is shown
  as the spell's tokens or lands start to arrive.
- **A payment for each creature at upkeep.** Where a permanent grants every
  creature "At the beginning of your upkeep, destroy this creature unless you
  pay {1}.", each creature's trigger goes on the stack; the controller's
  triggers that are alike still ask "Order Triggers" as Arena does for alike
  Necropotence triggers. As each resolves, "Pay {1}." answered "Pay {1}" or
  "Decline" is asked with the creature it is for shown in the tray, as other
  questions about a card show it. A creature whose payment is declined or cannot
  be made is destroyed, and the other seat watches the payments and the
  destroyed creatures without being asked. Each creature's inspector adds the
  granted ability's words under its face. Arena's recordings of Static Prison
  ("sacrifice this enchantment unless you pay {E}") show only the opponent's
  trigger resolving, so how Arena asks its controller is not seen.
- **A payment offered to several players in turn.** Keep the resolving spell or
  ability visible on the stack. Ask each eligible player in turn order,
  including its controller when any player can pay, and skip players who cannot
  pay. The prompt is the usual one for a payment that keeps something from
  happening, with no line of its own about the consequence: the card on the
  stack, whose words say what happens when nobody pays, stays beside it. Waiting
  seats see whose decision it is from the glow on that player's portrait. The
  first payment ends the offers, and every seat sees it being made. If everyone
  declines, the effect plays out immediately.
- **A payment owed at upkeep.** A delayed trigger created as a spell resolves
  waits as its own ability on the stack at the beginning of its controller's
  next upkeep. Its controller is asked "Pay {cost}." with Pay and Decline, and
  the opponent sees the ability and then the result. A player who cannot pay is
  not asked, and the loss shows as any loss does. Arena's recording of an
  opponent's Pact of Negation shows the trigger on the stack but not the payment
  question.
- **A permanent cast as though it had flash.** A permanent that is sacrificed at
  the next cleanup step because its spell was cast at a time a sorcery couldn't
  have been cast carries no mark of it. While it waits, its inspector says
  "Sacrificed at the next cleanup step"; cast when a sorcery could have been, it
  says nothing. The sacrifice is a triggered ability on the stack like any
  other, and the next turn's banner comes after it.
- **A permanent changing sides.** It flies across the battlefield to its new
  controller's row. Seen only before and after its move (0VsYGs88NXA 27:39.5,
  gIhJjyoJ0_M 53:21.5).
- **A permanent made every creature type.** A creature that another card makes
  every creature type, as Maskwood Nexus does, shows the types it has by name
  and then "(All)", as Arena shows a changeling (1y3mXeCC8tw 21:53): "Creature —
  Bear (All)". An animated land with no creature type by name says "All creature
  types".
- **A player leaving a game of more than two.** Arena has no game of more than
  two players. When a player leaves, each object they own fades out where it
  lies, as a token does when it ceases to exist, and their avatar takes the
  defeat glow. Their region stays in place, so the table does not reflow. On the
  phone their badge greys out. When the viewer leaves while other players
  remain, the game-over screen shows "Defeat" with "Keep watching" and "Leave".
  "Keep watching" returns to the table without prompts while the other players'
  turns play on, and "Leave" concedes the session. When the game ends, the
  ordinary game-over screen names the winner.
- **A player protected from their opponents.** Protection from each of your
  opponents (Absolute Virtue) shows the gold shield that protection from
  everything does around the player's life orb. Inspecting the life total shows
  "Protection from Opponents" and a reminder that nothing their opponents
  control can target, damage or enchant the player.
- **A player waited for.** When a player's app loses its link to a game that
  several people's apps play, the game waits at that player's decisions, and
  every other player sees "Waiting for <name>" in a tooltip's label next to that
  player's orb: below an orb in the window's top half and above one in its
  bottom half, or across the middle band on the phone pager. On the host's app a
  "Let AI play" action button stands beside the label, which hands the seat to
  the AI until the player's app connects again, and the line goes once it is
  pressed. Arena has no game of several human players.
- **A player who can't gain life.** A player who can't gain life shows a
  designation badge by the life total, the same badge shape as the monarch's;
  its hover text reads 'Can't gain life'.
- **A process the player may repeat.** Each revealed card goes to both seats as
  it moves to the hand, and the life total falls with it. Between cards the
  player is asked "Repeat?" with Stop and Repeat, over the table with the
  running life total showing. Arena's repeated processes (Grist, Grindstone)
  repeat on their own with no question, and no recording shows an optional
  repeat.
- **A renowned creature.** A creature that has become renowned wears a
  "Renowned" label at the foot of its card, drawn like the label of a copy,
  until it leaves the battlefield. It appears when the creature becomes
  renowned. No recording shows renown.
- **A resolved effect's script cue.** An affect step identifies the permanent
  and the resolving spell or ability. The cue itself takes no time.
- **A sacrifice by total power.** "Sacrifice it unless you sacrifice any number
  of creatures with total power 12 or greater" is asked as one pick on the
  battlefield, titled "Sacrifice any number of creatures with total power 12 or
  greater?". Submit shows the total power picked, as crew's Submit does, and is
  dim until it reaches the number. Decline sacrifices none of them. A player
  whose creatures can't reach it is not asked. No recording shows it.
- **A spell cast for energy.** A card that a rule lets its player cast for
  energy, as Primal Prayers does, opens the chooser of "Choosing how to cast"
  where another way can be paid too, with "Pay {E}" over the face that pays
  energy and no "Cast With" heading. Where an ability offers the cast as it
  resolves, as Amped Raptor's does, the offer's card says "Pay {E}{E}", one
  symbol for each energy, and its question is the ability's own sentence. The
  energy streaks from the badge to the spell as any energy payment does. The
  words follow Arena's question "Pay {E}{E}?".
- **A spell that ends the turn.** When a resolving spell ends the turn, play
  goes on to the cleanup step with no banner of its own: the turn is cut short
  as any turn ends, and the spell goes to its owner's pile (a shared-deck game's
  shared exile pile) in the move it would make at any other time. Arena's
  recordings show no spell that ends the turn.
- **A target that moves.** An arrow or line ends before either of its ends
  moves, and an arrow is not drawn again at a card that changed zones while its
  spell or ability stays on the stack. No target is seen leaving in response
  (by-yfw, by-ad8, by-8uw, by-2wsl).
- **A thrown card's script cue.** A throw step comes before the steps of what
  the throw did. Players who watch see the thrower's mat, the same flight and an
  outline on each card touched. A player who threw the card by hand has already
  seen it land, so on their screen what the throw did follows at once. A player
  who used Auto-throw watches it as the others do.
- **A token that leaves.** It dissolves in place like any permanent. No token
  leaving the battlefield is seen (by-1ug).
- **A trigger from crewing a Vehicle.** A crew trigger (Veteran Motorist) goes
  on the stack above the crew ability with an arrow to the Vehicle it names.
- **A trigger from tapping a land for mana.** A trigger from tapping a land for
  mana while paying for a spell (Manabarbs) goes on the stack above that spell
  once it is cast.
- **A trigger whose cost cannot be paid.** A triggered ability that does nothing
  unless its controller pays mana as it resolves ("you may pay {1}{C}. If you
  do, gain control of target creature") asks for no target while that player
  can't pay the cost with the mana they can make. The engine picks a legal
  target, the ability goes on the stack, and it resolves doing nothing, with no
  payment asked. With the mana to pay, the target and then the payment are
  asked. Full control asks for the target, and so does any game with a card that
  reacts to being targeted or to a crime. The recordings show only reflexive
  triggers of this kind ("When you do", such as Guide of Souls and Lich's
  Relic), which choose their target after the payment.
- **A triggered ability granted by an Aura.** A triggered ability that an Aura
  grants (Sunbond) goes on the stack from the enchanted creature, with the usual
  trigger presentation.
- **A turn-long combat damage prevention.** A creature that Maze of Ith has
  untapped keeps its place in the combat row, and wears a shield badge in its
  corner, the corner badge the lock and the monstrous claw marks use, until the
  turn ends, whichever step the ability was used in, including Combat Damage and
  End of Combat. Maze of Ith, the source, wears the same badge while the
  prevention lasts. No recording shows Maze of Ith.
- **A vote.** As a spell or ability that has the players vote resolves, each
  player in turn order from its controller reads "Choose One" in the chooser of
  a modal spell, with a button for each word the card lists, such as "Past" and
  "Present". Nobody can decline their first vote. A player who may vote an
  additional time is asked again at once, over the same buttons and "Decline",
  or over the same players or creatures with "Submit 0". Each vote is announced
  to every player as a chosen value is, before the next player votes. Votes cast
  in secret are announced together once everyone has voted, and until then the
  other seats see only who must answer. A vote for a permanent is chosen on the
  table as any permanent an effect has a player choose is, and the permanent is
  marked for every player before the next one votes. Where a player chooses how
  each player votes (Illusion of Choice), that player reads the same question
  for each vote, with "Your opponent's vote" below the title, or "Opponent 2's
  vote" with several opponents, and a player with an additional vote is asked
  "Vote again?" with "Take Action" and "Decline".
- **A vote cast by another player.** The voter’s portrait lights up while
  another player chooses their vote. The chooser sees whose vote it is under the
  title. Everyone else sees who is choosing whose vote, with no voting controls.
  The chosen word appears over the voter’s portrait. The chooser carries a Votes
  badge while the effect lasts. The badge describes the effect on inspection.
- **A werewolf transforming at upkeep.** The upkeep trigger and the
  transformation use the usual trigger and transform animations. The table omits
  the previous turn’s spell count.
- **Abomination's destruction at end of combat.** Abomination's trigger as it
  blocks or becomes blocked by a green or white creature goes on the stack as
  its ability card with its own sentence, and the delayed trigger it sets up
  goes on the stack at end of combat as any delayed trigger does, then destroys
  the creature with the existing destruction.
- **About and Developer Tools.** About shows the build, credits and licenses in
  a scrolling menu page. The footer has a wrench button for Developer Tools and
  a gem button for the Amethyst gallery. Developer Tools opens the Gallery and
  offers Testing when recordings are available. It also opens Developer
  Settings, which has a switch that keeps multiplayer games on a relay and lists
  each connection to another player with its route and round trip. A story opens
  in a fitted preview. Testing opens a recording before choosing a seat or
  starting playback. The playground lists examples for the card a player
  chooses. Back restores the previous list and its filter.
- **Activating another player's permanent.** While priority offers the ability,
  the source has the same playable highlight as a permanent the viewer controls.
  A press activates the ability or opens the usual ability chooser. Either seat
  sees who activated the ability on its stack card. The activator pays its
  costs.
- **Amplify reveal.** Amplify reveals cards from the hand with the card chooser
  and the existing reveal motion.
- **An ability that triggers only once each turn.** A "Do this only once each
  turn" ability that was used this turn does not trigger again, so nothing is
  shown.
- **An ability with no source on the battlefield.** It emerges from the pile its
  source lies in, and appears on the stack when it has no source. No trigger
  from a graveyard is seen.
- **An ante pile.** Each player's anted cards lie face up beside their exile
  pile, or just behind their library where their part of a table of several
  players is too narrow for that. On a phone they take the place left free by
  exile under the graveyard. Press either pile to browse its cards. Empty piles
  disappear. Cards fly into and out of ante as they do for exile, without the
  exile effect. The opening antes fly before the hands are dealt. A card that
  lets a player ante asks "Ante the top card of your library?" with Take Action
  and Decline, as other optional effects do. A target among anted cards, as
  Darkpact's, holds every card it can take up in one tray, with a box for each
  player whose cards they are, headed "Your Ante" or "Opponent's Ante". No
  player's cards are hidden behind a tab, since an ante is usually only a card
  or two.
- **An Aura that takes control.** No Aura that gains control of what it enchants
  is in the recordings. Control Magic resolves as any Aura does: it flies from
  the stack to the creature and settles behind it in the creature's row. Then
  the creature slides, with the Aura, straight to its new controller's creature
  row, as a permanent changing sides does (Coveted Jewel, 0VsYGs88NXA 27:39.5).
  When the Aura leaves, the creature slides back the same way, after the spell
  that removed the Aura has gone.
- **An enduring story.** A player with an enduring story has a badge like the
  city's blessing's, with an open gold book on it, in their designation badges'
  place after the city's blessing's. It grows in as it fades in when the player
  gets the story. Each player who has one has a badge of their own, named "Your
  Enduring Story" or "Opponent's Enduring Story", and it never glides to the
  other half. No recording shows storied.
- **An exchange of life totals.** "You may exchange life totals" asks "Exchange
  life totals with your opponent?" over both totals, with Take Action and
  Decline, as other optional effects do. Nothing is asked when the totals are
  equal or can't be exchanged. Both totals change at the same time with the
  motion any life change has, and cards drawn for the life lost follow it.
- **An exile cost counted by card types.** A cost that exiles any number of
  cards from a graveyard with a number of card types among them, as Nethergoyf's
  escape, opens the graveyard chooser that Uro's escape opens, titled "Choose
  Cards", with the types counted so far as the line under it, "Card types 3/4",
  as the inspector counts Delirium. "Submit" stays dim until the cards picked
  have the types asked for. Until then a card that adds no type the picked cards
  lack is outlined as one that cannot be picked, because the engine takes the
  cards from the bottom up and offers a card that adds no type only after the
  types are met. Once they are met, any other card above may still be picked,
  and "Cancel" takes the cost back. No recording shows a cost counted by card
  types. Uro's escape opens a chooser of graveyard cards with "Choose 5" and a
  count on Submit, which this one is built from, and Delirium's count in the
  card preview is the model for the line (krskVfn2v5Q 40:37.0, 3SEgIYXJgdQ
  36:25.5).
- **An independent non-targeted choice mark.** The open sacrifice prompt in
  SswBO8aOOgc 46:22–46:37 shows eligibility outlines, but does not distinguish
  an independent looping choice mark from ordinary selection feedback. Vellum
  keeps its chooser marks.
- **An opponent's choice among your cards.** Where an opponent picks one of your
  revealed cards or one of the top cards of your graveyard, they pick it in the
  card chooser, and the instruction says what the pick does: "Choose a card to
  put into its owner's graveyard." (Thran Tome, Murmurs from Beyond) or "Choose
  a card to exile." (Phyrexian Grimoire). The printed words speak to the card's
  owner, so they are not shown. Where an opponent may take any number of their
  own creatures (Oracle en-Vec), the instruction reads "Choose any number of
  creatures."
- **An opponent's commander.** An opponent's commander in the command zone lies
  face up at the end of their hand row, among the backs of the cards in their
  hand, as your own lies in yours. On the phone in a game of more than two
  players, which hides opponents' hands, the focused opponent's command zone
  cards stand face up on their own, at touch size: on an upright phone in the
  badge strip right of the badges, and on a landscape phone, or where the badges
  fill the strip, below that opponent's library. Hovering or pressing an
  opponent's commander shows it whole in the inspector, as a permanent is shown.
  The recordings show the opponent's commander only by name on their nameplate.
- **Arranging a melded or merged permanent's cards.** When a melded or merged
  permanent is put into its owner's graveyard or library, the owner picks its
  cards one at a time, the bottom one first, in the ordinary pick prompt:
  "Choose the bottom card." The last card left goes on top. The recordings show
  no such move.
- **Artifact ability restrictions and spell cost modifiers.** Collector Ouphe
  and Null Rod use the usual handling of activated abilities a rule forbids.
  Damping Sphere uses the existing display of the spell’s current cost and the
  usual mana produced during payment.
- **Assigning creatures to sectors.** Only the chooser sees Choose One, with
  Alpha, Beta and Gamma above one another and View Battlefield available. The
  color choices in LegP5lqmrmY 26:03.0 and lWgUE2pJg7o 14:14.0 show this layout.
  Neither recording shows space sculptor. For each unassigned creature in turn,
  the chooser sees its name and outline and the name of the permanent with space
  sculptor. Both players see the sector on the creature and in its inspection
  panel, even after a change of control. A resolving ability stays on the stack
  while its controller chooses any sector, even an empty one. When blocking is
  restricted to the same sector, the usual outlines show legal blocks.
- **Assist.** The caster of a spell with assist announces X and its targets as
  usual, and then picks a portrait under "Choose a player to help pay.", as a
  chosen player is picked. Submit asks that player, Decline asks nobody and
  Cancel takes the cast back. The player chosen sets a number under "Pay how
  much?", with one button, Pay, between the steps, as the amount of a payment is
  set. 0 declines. The amount appears on the spell for every player once it is
  given, such as "Assist 3". A player who pays by hand is offered only their own
  permanents. If the caster can't pay the rest, the card flies back to where it
  was cast from for every player and the caster has priority again.
- **Attack triggers that count attackers.** Battalion and other abilities that
  count attackers go on the stack after attackers are declared. They use the
  usual trigger presentation without a separate attacker count.
- **Attacking and blocking with several players.** Arena has no free-for-all
  game, so choosing which of several players a creature attacks uses the flow
  for choosing between a player and a planeswalker: after a creature is picked,
  each opponent it can attack is marked, at their life total on the desktop and
  at their badge on the phone, and clicking one aims the creature at that
  player. In a game of more than two players each attacker has a line to the
  player it attacks, while it is being declared and after, which a two-player
  game draws only to a planeswalker; on the phone a line to an opponent whose
  board is not shown ends at their badge. Your blockers can block only the
  creatures attacking you or your planeswalkers, so only those are marked.
  Opponents who block declare one after another in turn order, each with the
  two-player block's motion.
- **Attractions and sticker sheets beside a deck.** Where a player's deck has a
  use for either, or a mode has players build decks from opened cards, the
  deck's setup and the player's own seat of a room have a button named
  "Attractions and stickers" that says how many of each they bring, such as "10
  Attractions · 12 sticker sheets", or "None". Every other deck's setup looks as
  it did. The button opens a page with a tab for each list. An Attraction opens
  on its printings, each a row of the numbers 1 to 6 with the lit ones on gold
  discs, and a sheet opens on its ten stickers by number with their ticket
  costs. Minus and plus change how many are brought. In a constructed deck,
  adding another printing of an Attraction takes the place of the one chosen.
  "Done" is disabled while the lists break a rule, with the reason above it, and
  closing the page keeps what was brought before. A player choosing from opened
  cards sees "Choose up to three sticker sheets." and can press "Done" with
  none. In a room the others see only how many cards a player brings, under that
  player's name.
- **Awaken.** Choose One shows Cast With above Awaken and the alternative price.
  Only that cast asks for a land you control. Use the existing target arc,
  counter update and land animation on the same permanent.
- **Banding.** When an attacker can start or join a band, the choice uses the
  existing option buttons. Attacking bands carry no extra mark on the table.
  Assign Damage uses the number control to assign a share to each creature in
  turn.
- **Batched stack entries.** When a stack entry represents more than one
  identical copy of a spell or triggered ability, its card on the stack wears
  the same `×N` badge as a battlefield pile, and the stack count badge above the
  stack sums the full count across every entry.
- **Bloodthirst.** A creature that enters with +1/+1 counters because of
  bloodthirst shows them in the counter badge, as any creature that enters with
  counters does. No recording shows bloodthirst.
- **Bolster.** Bolster puts its counters on the creature with the least
  toughness; a tie is the existing pick prompt, and the counters show in the
  counter badge. No recording shows bolster.
- **Both players revealing a card for one effect.** When one effect has both
  players each reveal the top card of their library, each library shows its card
  face up on its owner's side, and both cards join Revealed Cards together, the
  viewer's own included. Any life lost for them follows. In parley every player
  with a card left reveals it at once. A gold outline marks each nonland. The
  cards wait beside their libraries, or below their owners' badges on a phone,
  through the rewards. Each goes straight to its owner's hand, face down for the
  other players.
- **Cards a look returns.** Cards a look puts back into a library fly straight
  to it. The opponent's look at the top of their library that is not a scry
  lifts nothing: while they choose, their library lies as it was; each card it
  takes drops from the library into the table, deepest half way, and rises into
  their hand; the rest are never seen to move (Arena's Stock Up, 3sEoP_s4DQE
  46:04.0, 0VsYGs88NXA 1:13:06.3, WCknTZNbraE 1:22:28.2). Your own look's cards
  put back are not filmed (by-ubgt, by-o5fn).
- **Cards leaving a graveyard.** A card returned to your hand flies there from
  its pile. That return is not seen in the recordings. A card returned to the
  opponent's hand swings up to a readable apex beside the stack before gliding
  to their hand (jD7VqaT8VC8 46:23.2).
- **Cards moving to and from the shared piles.** A card drawn, milled, put back
  or looked at in a shared-deck game uses the `fly` and `lift` motions a
  per-player game uses, starting or ending at the shared pile. A draw rises off
  the shared library and comes down to where the drawing player's draw ends: the
  viewer's beside the stack, the opponent's into their hand. A milled card
  crosses the table from the shared library to the shared graveyard on the same
  rising path as a per-player mill. The cards a player looks at lie beside the
  shared library, toward the middle of the table and half a card toward that
  player.
- **Cards that changed owner, at the end of a game for ante.** Under the reason
  on the game over screen stands a line "You win" with the cards the viewer now
  owns, and under it a line "You lose" with the cards they no longer own, in the
  reason's style. A long line wraps. A line that would name no card is left out.
- **Cards under a merged permanent.** The other cards of a merged permanent
  (mutate) peek out from under it, as cards a permanent holds in exile do.
  Clicking one opens them all to read. On the phone they and the permanent are
  one touch target, as a permanent and its attachments are, so only a strip of
  each shows and the merged permanent alone shows power and toughness. When the
  permanent leaves the battlefield they leave in the same step, each from where
  it lies. A merged permanent with a commander among its cards wears the
  commander's label.
- **Carrying a card between piles with the keys.** In a split of two piles, such
  as a scry's top and bottom, Return on the focused card picks it up and it
  lifts as a dragged card does. Left and right carry it to the end of another
  pile that is not closed, Return drops it there as letting go of a drag does,
  and Escape puts it back. A change to the prompt puts it back too. On a card in
  your hand on the game screen, Return plays it as a click does.
- **Casting free by a rule.** A spell cast without paying its mana cost because
  a rule allows it, as Omniscience does for the spells in its controller's hand,
  is cast from the same click as any other: the click on the card casts it, and
  the spell goes on the stack with no payment step, where paying could change
  nothing because its cost has no {X} and it reads nothing about the mana spent
  on it (converge). Where paying could matter, the card opens the chooser of
  "Choosing how to cast", and the free way has "Cast With" over "Alternate
  Cost", as an alternative cost of the card does. The opponent sees an ordinary
  cast: Arena's recording of Omniscience shows the free spells on the stack like
  any other (hLEgbzXzmhM 22:13, 22:32), with no prompt and no cost on the card,
  and does not show the casting player's own prompt.
- **Casting from the graveyard for life.** A card in your graveyard that costs
  life beside its mana cost, as Noctis, Prince of Lucis lets you cast artifacts,
  shows both where its mana cost is: "{2}, 3 life".
- **Casting while searching a library.** When a library search offers a spell to
  cast, the candidate buttons offer the cast alongside the cards the search can
  find and Done. After the cast, the search continues.
- **Champion.** As the ability of a creature such as Lightning Crafter resolves,
  its player is asked "Exile a Goblin or Shaman?" as exploit asks which creature
  to sacrifice: the permanents that fit are lit, one is picked and submitted,
  and Decline sacrifices the creature that asks. The ability on the stack says
  so in the words of champion's reminder text, "When this enters, sacrifice it
  unless you exile another Goblin or Shaman you control.", instead of the
  keyword alone, and stays beside the prompt. A player with nothing to exile is
  asked nothing. The exiled card is shown under the creature that exiled it, as
  Fiend Hunter's is, until it returns. No recording shows champion.
- **Changes to declared blocks.** A blocker has a thin gold line to each
  attacker it blocks. When two blockers exchange attackers, the old lines end as
  the new ones appear. The blockers move to face their new attackers. The
  attackers stay still. A creature removed from combat loses its lines and
  crescent and returns to its row.
- **Changing a spell or permanent’s colors.** Both players see the new color in
  the status row on the spell or permanent while the change lasts. Several
  colors share the badge as letters in WUBRG order. The card keeps its frame and
  mana cost. Inspection shows the current colors as mana symbols. When a card
  refers to the most common color among all permanents, inspection shows each
  tied symbol and the number of permanents of that color. A multicolored
  permanent counts once for each of its colors. An ability that checks the
  colors spent to activate it shows those symbols on its stack entry. A colored
  increase to a spell’s cost appears in the usual current cost in hand.
- **Changing a target by force.** A spell or ability whose target must change to
  another legal target asks "Choose a target." with no Decline button, the
  existing target prompt. The spell's target arrow then moves to the new target.
- **Choosing a companion before the game.** Before the opening hands are drawn,
  a player whose deck fulfills a sideboard card's companion condition gets the
  sideboard catalog titled Choose Companion, listing each card they may reveal.
  Done reveals none. Arena reveals a companion without asking.
- **Choosing a counter to put.** An ability that puts one counter of a kind the
  player chooses, as "put a flying, lifelink, or +1/+1 counter on it", opens the
  choose-one chooser as it resolves, with one option per kind, each the kind's
  name. The heading is Choose One. The composed instruction is Put a counter.
- **Choosing a counter to remove.** Removing a counter whose kind the player
  chooses opens the choose-one chooser with one option per counter kind on the
  permanent or player, shown with its counter badge, and Done when the removal
  is 'up to'. A player whose counter is removed has the outline of a chosen
  target. The heading is Choose One. The composed instruction is Remove a
  counter. A counter that goes onto another permanent is chosen the same way,
  one counter at a time, with Done once the first is chosen where one or more
  may move. The composed instruction is then Move a counter.
- **Choosing a named card to copy.** An ability that has its controller choose
  one of several named cards to copy, as Garth One-Eye's does, opens the
  choose-one chooser as it resolves, with each card that is left side by side.
  The heading is Choose One, and one press on a card chooses it. The offer to
  cast the copy is the usual one, "Select Card to Cast" over "Cast the copy?",
  with the copy held up in the middle and Decline beside Cast. The copy is in no
  zone, so it is seen only while it is held up. The other player sees nothing
  until the copy is cast.
- **Choosing a replacement effect.** When a draw could be replaced by dredge,
  the player picks the card to dredge, or declines and draws, with the pick
  prompt Vellum uses for choosing up to a number of cards. The title reads
  Choose an effect to apply, and its Decline button lets the draw happen. No
  card on Arena has dredge. When one permanent made several effects that could
  replace the draw, as two activations of Words of War with different targets
  do, the player picks among their targets on the table under the same title,
  and the permanent is what the prompt is about. That question is asked even
  with Auto Choose Replacement Effects on, because the targets differ
  (by-bajq.3.2).
- **Choosing a sideboard card during a game.** The catalog shows eligible card
  names to the player making the choice. Done leaves every card in the
  sideboard. The chosen card is revealed and appears in its owner's hand.
- **Choosing a token to create.** An ability that creates the player's choice of
  several tokens, as "create your choice of a Blood token, a Clue token, or a
  Food token", opens the choose-one chooser as it resolves, with each token's
  own card side by side. The heading is Choose One. One press on a card creates
  that token. There is no Cancel, since the ability is resolving. The other
  player sees nothing until the token is created. An effect that lets a player
  create other tokens instead, as "you may instead create that many 2/2 green
  Cat creature tokens with haste or that many 3/1 green Dog creature tokens with
  vigilance", asks the same way, once for everything created at the same time.
  The first card is the token that would be created, which stands for all of
  them where there are several kinds, and pressing it keeps them.
- **Choosing among cards drawn this turn.** Sylvan Library's choice of two cards
  in your hand drawn this turn opens over the hand under "Choose Two": the cards
  drawn this turn are outlined as eligible and "Submit" counts the picks. Then
  each chosen card in turn is held up over the shaded table under "Pay 4 life?",
  answered "Pay 4 Life", which keeps it, or "Put on Top", which puts it back on
  top of your library. The other player sees the trigger on the stack with its
  line to its controller, the drawn cards arrive in their hand face down, a card
  put back flies face down to their library, and their life total falls by what
  they paid. Arena's recordings show only the opponent's Sylvan Library, whose
  questions are not on the other player's screen. The opponent's Sylvan Library
  trigger stands at the right edge with a line curving to its controller's
  avatar; the streamer sees no question while the opponent answers (pE4XSNi-nZc
  46:22.5, pE4XSNi-nZc 47:47.0, pE4XSNi-nZc 50:06.0).
- **Choosing cards to splice.** As a spell is cast, the caster picks cards to
  splice onto it from their hand in the pick prompt, headed "Splice" over
  "Choose cards to splice", with "Done" to cast with those picked or none. Each
  card picked is revealed to the opponent with the existing reveal. The
  recordings show splice only as text and Through the Breach cast without a
  splice.
- **Choosing how many counters lower a cost.** A spell that costs less for each
  counter removed as it is cast asks for the number first, with the stepper a
  replicate count has and Remove 2 on its button. It offers only the numbers the
  player can pay for the spell with, so it may start above 0. The permanents
  each counter comes from are then picked on the table, as for any cost that
  removes counters from among permanents. Cancel takes the cast back until the
  first counter is removed.
- **Choosing how often to pay an additional cost.** A spell with "you may pay
  {1}{G} any number of times" asks for the number as it is cast, with the
  stepper a replicate count has, "Pay {1}{G} any number of times." under the
  title and Pay × 2 on its button. A spell with two such costs asks about one
  after the other, and a cost that can't be paid even once is not asked about.
  The inspector then lists each cost with its number, {1}{G} × 2, for both
  players.
- **Choosing left or right.** An ability that asks left or right as it resolves
  uses the short catalog a color choice uses, titled "Choose Left or Right",
  with Left and Right as its entries. A spell that has its controller choose a
  direction as it resolves (Order of Succession) asks in the chooser of a modal
  spell, headed "Choose left or right.", with Left and Right buttons, each
  followed by the player it names, as in "Left (Opponent 1)". The focused button
  highlights that player's portrait, or their badge on a phone. The permanent
  then shows the direction chosen last to every player, as it shows any other
  chosen value.
- **Choosing new targets.** A spell whose targets may each be kept or changed
  asks "Choose a target." for each one, with Decline keeping that target, the
  existing target prompt. A changed target's arrow moves to the new target.
- **Choosing odd or even.** A spell that asks odd or even as it resolves uses
  the short catalog a color choice uses, titled "Choose Odd or Even". Each entry
  also counts the creatures that choice would destroy, the viewer's and everyone
  else's: "Even: 1 of yours, 2 of theirs".
- **Choosing the deck.** The deck screen of a Single Player format chooses each
  player's deck from a dropdown: Your Deck on the left and Opponent's Deck on
  the right, each a button showing the chosen deck that opens the list of decks
  under it, with the menu's look and a check mark on the chosen one. Both lists
  start with Random, a constructed deck the game's seed picks, so a seed replays
  the same decks, and both list only constructed decks. Dandân, whose players
  draw from one shared library, is a format of its own, so neither list offers
  it. The subtitle names the decks, as "Dimir Hogaak vs. Random". On a phone the
  dropdowns stand side by side in the row of the sound button. A press outside
  an open list, or Escape, closes it. Arena's play screen has no equivalent.
- **Choosing the form a creature enters in.** A creature that becomes one of
  several forms as it enters, as Corrupted Shapeshifter does, uses the chooser
  of a modal spell's modes: "Choose One" over "Choose options.", with one card
  for each form side by side. Each shows the creature's card with the form's
  power, toughness and keywords, as "3/3 with flying". One press answers. There
  is no Cancel, since the choice is not optional. A creature that enters as a
  copy of it shows the copied card. The creature enters already in its form.
- **Choosing what an entering attacker attacks.** A creature that enters
  attacking a player or planeswalker its controller chooses gets an explicit
  choice of what it attacks, and its line stays drawn throughout (by-l26,
  by-y3sp).
- **Choosing where a counter of each kind goes.** An instruction that puts one
  counter of each kind on permanents of the player's choice, as "for each kind
  of counter among creatures you control, put a counter of that kind on either
  of those tokens", asks for a permanent on the battlefield once for each kind,
  under a heading that names the kind: "Put a shield counter on a Fish." There
  is no Cancel. Two permanents that are still alike are one choice, so the first
  counter often asks nothing. All the counters go on together after the last
  choice.
- **Choosing which target to change.** Where an effect changes one of several
  targets to an object, "Choose a target to change." asks which one, over the
  existing target prompt. The chosen target's arrow moves to the new target.
- **Cipher.** No recording shows cipher. As the spell resolves, "Encode {card}
  on a creature you control?" highlights eligible creatures on the table and
  offers Decline. Both players see the exiled card tucked under the chosen
  creature. When the creature deals combat damage to a player, its controller
  gets the usual cast offer with "Cast a copy of {card} without paying its mana
  cost?" and may decline.
- **Clash.** Both revealed top cards use the existing reveal motion, and each
  player's choice to keep theirs on top or put it on the bottom is the existing
  top-or-bottom prompt. No recording shows clash.
- **Colorblind indicators.** Colorblind indicators are off by default so the
  default look matches Arena. When on, the table switches to a colorblind-safe
  palette that uses blue where the default uses green for a friendly target and
  orange where it uses red for an opposing target. A target arrow from you is a
  solid line and one from the opponent is dashed with a double-chevron head; a
  targeted card's outline matches its arrow, solid for your target and dashed
  for the opponent's. A selected card or life orb has two concentric outlines,
  while a creature that can attack and a card that can be played each have one
  outline. The number on a +1/+1 counter's disc has a plus sign and the number
  on a -1/-1 counter's disc a minus sign. On a creature's power/toughness
  plaque, a raised number has a bar above it and a lowered or damaged number has
  a bar below it.
- **Commander damage.** Each commander that has dealt a player combat damage
  gets a plate after that player's other badges, beside their life orb, showing
  the commander's card as a small picture and the total it has dealt. At 15 or
  more the plate's border and number take the red `color::STAT_DOWN` that marks
  lost life and -1/-1 counters; Vellum's life orb has no low-life tint to reuse.
  Hovering or pressing and holding the plate shows "Commander damage" over the
  commander's card. On the phone the opponents' totals are on their pager
  badges, so the plates are the viewer's own. Arena has no free-for-all
  multiplayer and no commander damage.
- **Commander keywords.** Partner, partner with, choose a Background, Doctor's
  companion and friends forever are text only. No recording shows them in play.
- **Commander tax.** A commander in the command zone whose next cast costs more
  wears the extra mana as a label in the style of a copy's label, such as "+2"
  after one cast. A commander with a chosen color also wears the usual color
  label. On your cards these labels stand under the mana cost because the hand
  row clips the foot. On an opponent's cards they stand at the foot, where they
  stay visible below the top edge of the window. Arena's Brawl has no commander
  tax: the commander's cost stays as printed after every cast.
- **Compact formatting for large quantities.** Quantities below 10,000 are shown
  as exact integers. Larger values on battlefield pile badges, batched stack
  badges, power/toughness plaques, counter discs, life totals, life-change
  callouts, floating mana pools, and the stack count badge use compact `K`, `M`,
  `B`, `T`, and `Q` suffixes (such as `10K`, `1.2M`, `3.4B`, `5.6T`, `9.2Q`) so
  64-bit numbers stay legible without clipping.
- **Constructed match setup and room settings.** Single Player offers Best of 1
  and Best of 3 beside the Constructed deck choices. Host game offers the same
  choices before opening a Constructed room. The labels come from 4NAmeM3Eoj4
  10:40. Both use the existing option buttons and default to Best of 1. The Ante
  toggle is off by default, and its caption explains that any deck changes last
  only for the match. In a Constructed room, the host and guests see the fixed
  match length and ante setting above the seats before anyone readies.
- **Controller play.** Desktop hosts support game controllers using a snapping
  focus highlight rather than a stick-driven cursor. The d-pad and left stick
  move focus, the bottom face button confirms, the right face button cancels,
  the left face button inspects, the top face button triggers the primary
  action, the shoulders cycle groups, the right stick scrolls, the left trigger
  undoes, the right trigger holds full control while held, and Start opens
  Settings (in a game, the game menu that holds it). Button prompts use Xbox
  positional names in Settings' Input section and are not drawn on the table.
  Arena has a few keyboard shortcuts and no controller support.
- **Controlling another player.** While the viewer controls the opponent's turn,
  each decision they make for the opponent says "For opponent" before what it
  asks; a priority says only that.
- **Copies.** A permanent that is a copy shows the copied card's face with a
  "Copy" label where a token shows "Token" (the phone, which shows neither
  label, shows the copied card's scan). Its inspection panel names the card it
  really is. Reflection of Kiki-Jiki copies a Goblin Shaman token. The new token
  is drawn like the original; the dark overlay and curved arrow icon are on the
  tapped Reflection (Jid9FrYiQSs 12:39.5).
- **Counters taken from among permanents.** A cost such as "Remove two +1/+1
  counters from among artifacts you control" is the pick of permanents, under
  the cost's own words. A click takes one counter from a permanent and a second
  click a second one, and Submit counts them. A permanent stays outlined while
  it has a counter left to give. With one way to pay, nothing is asked.
- **Creating X tokens and becoming the monarch.** Forth Eorlingas! uses the X
  control and the existing token creation animation. The monarch badge glides to
  its new holder using the same animation as other monarch changes. Both players
  see the change.
- **Creatures that assign no combat damage.** When an unblocked attacker's
  ability makes it assign no combat damage (Ophidian, Keeper of Tresserhorn),
  the ability goes on the stack as soon as blockers are declared. Once it
  resolves, inspecting the creature shows "This creature assigns no combat
  damage this turn." The creature stays forward with its attack line, and in the
  damage step it makes no strike and no 0 appears. Its power leaves the damage
  forecast beside the defending player's life total. It shares no pile with a
  copy that still deals damage.
- **Cumulative upkeep.** At the controller's upkeep the permanent gets an age
  counter, shown by the counter badge with its number, and one question asks for
  the whole cost: "Pay {count} life?" answered "Pay {count} Life" or "Decline"
  for a life cost, "Pay {cost}." for mana, with the permanent shown in the tray.
  The count is the cost multiplied by the age counters, so a second upkeep of
  Glacial Chasm asks for 4 life. A cost that is an action is asked in the card's
  words with the number of age counters, "Draw a card, 2 times?" or, with one
  counter, "Draw a card?", answered "Take Action" or "Decline". A decline
  sacrifices the permanent with the sacrifice animation. Arena's recordings have
  no cumulative upkeep.
- **Cycling by sacrificing a land.** Edge of Autumn cycles from the hand. When
  several lands can pay the cycling cost, the sacrifice prompt highlights the
  eligible lands. The land and the discarded card go to the graveyard as the
  cycling ability goes onto the stack. The draw follows when the ability
  resolves.
- **Cycling for life and Swampwalk.** Cycling Street Wraith from the hand pays 2
  life and discards it before the ability resolves and draws a card. On the
  battlefield its inspector shows Swampwalk. If the defender controls a Swamp,
  creatures are ineligible to block Street Wraith.
- **Cycling while a land play is available.** A land that can either be played
  or cycled opens "Choose One". In the recordings Triomes cycle straight to the
  stack. Whether the land could still be played is unknown (by-lzl, by-9fb).
  Arena shows no chooser before these cycles (RwKoGGUmw2k 19:23.5, WQiYBv23buw
  45:29.5).
- **Damage a player may take for a creature.** An effect that lets a player be
  dealt a creature's damage instead (Blood of the Martyr) asks that player
  before any of the damage is dealt, once for each creature, however many
  sources deal it. The creature is highlighted. The prompt reads "Take 3
  damage?" over "Instead of" and the creature's name, with the buttons of a
  question about preventing damage. After a yes the damage goes to the player
  from the start.
- **Damage dealt to a creature instead of its controller.** Damage that would be
  dealt to a player and is dealt to a creature instead flies or strikes at that
  creature from the start. It never goes to the player first.
- **Damage shared out to a shield.** Where more damage is dealt at one time than
  a shield of an amount can prevent (Divine Deflection), or than an effect can
  deal to something else (Harm's Way), its player says how much of it is before
  any of the damage is dealt. Each question sets a number for one source of the
  damage, or for one permanent that a single source would damage, and that
  object is highlighted. The prompt reads "Prevent how much of the 2 damage from
  Grizzly Bears?", or "Redirect how much", with the control of any other number
  and a "Submit" button. The last source or recipient gets what is left without
  a question.
- **Dealing a fair game.** Each deck screen of Single Player has a Fair deal row
  with an info button beside its label. Hovering or pressing the button shows
  one sentence about how Vellum chooses a deal. No seed is displayed. A game's
  seed comes from the command line or from an earlier version's handoff, and is
  otherwise dealt from the clock. With Fair deal checked, Single Player shows
  "Dealing…" while the session judges candidate deals. The game opens when its
  first view arrives. Arena has no fair deal.
- **Debug console.** Pressing the Backquote key, or typing \` or ~, opens the
  debug console from any screen, sheet or text field without sending the
  character to the field beneath. On desktop it drops down from the top over 40%
  of the window height with a 500-line scrollable transcript above the input
  field and a Tab-completion list below it; on phones it sits above the keyboard
  with a horizontal strip of tappable completions above the input field. While
  open it freezes the table clock, takes all keyboard input and ignores pointer
  input outside it. Arena has no debug console.
- **Debug console hint.** When recovery mode starts or a failure detector fires
  (repeated panic, AI silence or a soft-locked prompt), the failure notice tells
  the player how to open the debug console ("Something went wrong. Press \` for
  the debug console." on desktop, or "Hold three fingers for the debug console."
  on phones) and prefills a suggested recovery command as ghost text. Arena has
  no debug console hint.
- **Defeating a battle.** A battle whose last defense counter is removed goes to
  exile with the exile verb, then its controller is asked "Select Card to Cast"
  over "Cast it transformed without paying its mana cost?", answered Cast or
  Decline, and a cast back face resolves as any spell does. A battle whose
  protector is not an opponent of its controller wears the protector on its note
  line, "You protect" or "Opponent protects"; no two-player game with Sieges
  shows it.
- **Delve and convoke when mana cannot be spent.** Hogaak, Arisen Necropolis
  appears at the right end of the hand fan with the castable graveyard effect.
  Casting it opens Delve for the generic cost, then Tap creatures to Convoke for
  any remaining cost. The player selects eligible creatures and the last
  required pick completes payment. The prompt has no Auto Pay button because the
  spell cannot be paid with mana.
- **Devour.** Devour's choice is the existing multi-select sacrifice prompt (any
  number, ended by Submit 0), titled "Sacrifice any number of creatures". Devour
  of another quality, such as devour Food, is titled "Choose any number of
  Foods." and offers Submit 0 with no Decline. The devourer enters with its
  counters in the counter badge. No recording shows devour.
- **Disappear.** When a permanent has left the battlefield under your control
  this turn, both players see Putrid Pals enter as a 5/5 with two +1/+1 counters
  in the usual badge. Otherwise it enters as a 3/3. Neither case adds an ability
  to the stack or asks a question. When a Disappear ability triggers, its stack
  entry shows the source. If the condition is false, no ability appears.
- **Displaying the score in a best-of-three match.** The HUD shows the game
  number and the score, with the viewer's wins first. The result shows the score
  and names the match victory or defeat when a player reaches two wins. A
  stopped match reports that play stopped.
- **Distributing counters.** Distributing counters uses the distribute-damage
  prompt. A number badge appears on each target, and the title reads “Distribute
  counters among …” over a Submit button.
- **Dividing blockers into a left and a right pile.** Each defending player
  divides their creatures without flying with the prompt that separates
  permanents into two piles, where each creature stays in its place and wears
  Left or Right. All start as Right, a click moves one to the other pile, and
  Submit may leave either empty. The attacking player then picks from two piles
  once for each attacker, which is outlined and named, with the buttons Left and
  Right. Both players see Left or Right at the foot of each creature divided and
  each attacker until combat ends, and inspecting an attacker says which
  creatures can block it. The usual outlines show legal blocks.
- **Dividing blockers into random piles.** Where chance decides what blocks
  (Camouflage), no blockers are declared. Each defending player instead gets the
  prompt that separates permanents into two piles, once for each pile until one
  is left empty. Every creature that could block starts in pile two, a click
  moves it into pile one, which is the pile being made, and Submit ends it. No
  pile names an attacker. The blocks then appear as declared ones do.
- **Editing a deck after a game for ante.** Cards won enter the sideboard. Move
  a copy to the main deck if the sideboard overflows. When the whole pool falls
  short, choose exactly the missing basic lands in any mix beside the main
  count. These lands last for this match only. Both piles stay visible while
  editing, even when empty. View Battlefield and Return to Sideboard preserve
  the draft.
- **Encore.** Encore is offered from the graveyard as any graveyard ability is.
  The copies arrive as tokens, attack with the token and attack motion, and are
  sacrificed at the end step. No recording shows encore.
- **Enlist choice.** Enlist asks for a creature to tap right after attackers are
  declared, in the place of exert's question.
- **Entering as a copy of a card in a graveyard.** A permanent that may enter as
  a copy of a card in a graveyard asks "Choose a creature card to copy.", with
  "Decline". A land that is played asks it, as "Choose a land card to copy.",
  before it leaves the hand. The cards lie in the graveyard browser, with a tab
  for each graveyard when both hold a card to copy, as a target in either
  graveyard does. The permanent enters already as the copy. When the copy keeps
  a name of its own, as Superior Spider-Man does, that name is printed in the
  title of the copied card's face.
- **Entering as a copy of one of two exiled cards.** A permanent that may exile
  two cards from graveyards and enter as a copy of one of them, as The
  Mimeoplasm does, first asks over "Take Action" and "Decline", only while there
  are two such cards. The two are then picked in the graveyard browser, headed
  "Exile two cards.", with a tab for each graveyard when both hold some, and
  "Submit" confirms once both are picked. With exactly two such cards that pick
  is skipped. Once both lie in exile, a last chooser over those two asks which
  one to copy, with no "Decline". The permanent enters already as the copy, with
  its counters. The other players see the cards move to exile and the permanent
  enter.
- **Evasion and flanking keyword lines.** Inspecting a battlefield permanent
  with fear, intimidate, skulk, horsemanship or flanking, its own or granted,
  shows a line with the rule's words, built like the shadow line. Blockers that
  can't block an attacker are not offered for it, as with any ineligible
  blocker. Flanking's trigger plate is labelled "Flanking" alone.
- **Exchanging blockers.** When two attackers exchange blockers, the reassigned
  blockers slide together and their lines point to the new attackers. Idle
  creatures and blockers still facing the same attacker stay in place. An
  illegal exchange moves nothing.
- **Exiling a red or black permanent.** Celestial Purge uses the standard
  battlefield targeting prompt. Only eligible red and black permanents can be
  picked. Both players see the target move to exile on resolution.
- **Exiling drafted cards before the game.** After companions are revealed, a
  player whose deck has a card such as Arcane Savant is asked "Reveal {card} and
  exile cards you drafted?" with Take Action and Decline. Then the sideboard
  catalog titled Choose a Card lists the cards they may exile. A card that
  exiles three or more is asked about one card at a time, and Done ends it.
- **Exiling one of your own permanents or cards.** An effect that exiles "a
  permanent you control or a card from your hand or graveyard", as Lich's
  Mastery's does, asks for one object at a time. The browser that asks for cards
  in a graveyard lays out everything the player may exile, headed "Choose One"
  over "Exile a permanent or card.", with Submit and no way to decline. When
  only permanents are left, each is picked where it lies. Each chosen object
  goes to exile before the next is asked for. No recording shows such a choice.
- **Exiling permanents for an exact total mana value.** A cost that exiles
  permanents “with total mana value X” first asks for X in the number prompt,
  which offers only the totals the player's permanents can make. After the
  target, one prompt picks the permanents on the battlefield, titled with the
  cost's words and the X announced, as in “Exile one or more other artifacts you
  control with total mana value 5.” Submit counts what the picks come to over
  the total, as “Submit 2/5”, and works only at exactly the total. A permanent
  with which the total could no longer be made loses its outline, and one with
  mana value 0 may always be added.
- **Exploit.** Exploit asks the same sacrifice prompt for at most one creature,
  titled "Sacrifice a creature?". "When this creature exploits a creature" is
  the existing trigger presentation. No recording shows exploit.
- **Flashback with a cost that is not mana.** A card with flashback in the
  graveyard lies at the right end of the hand fan as a castable graveyard card.
  When a cast chooser opens, its caption says "Cast With" over "Flashback" and
  the cost in words when it is not mana. After targets are chosen, the sacrifice
  cost opens "Sacrifice a creature." or "Sacrifice three creatures." with
  "Cancel" and a counting "Submit". As the spell resolves, it is exiled from the
  stack.
- **Focus highlight.** While keyboard or controller navigation is active, one
  focus highlight is shown on the current target: a focused card uses its
  existing focused state, and every flat control (text buttons, sliders,
  toggles, tabs, list rows, icon buttons, and menu rows) uses the same focus
  ring. Moving the mouse hides the focus highlight and returns hover behavior to
  the pointer. Arena has a few keyboard shortcuts and no controller support.
- **Focus highlight on table targets.** While keyboard or controller navigation
  is in use, the focused card, stack ability or pile wears the hover-colored
  outline ring, and a focused player wears the hover-colored highlight on their
  life orb. Moving the mouse or touching the screen hides the highlight.
- **Font scale.** Font scale offers 100%, 115%, 130% and 150% (100% by default).
  It scales interface text and lets rows, buttons and press targets grow with
  their text, while the text on cards that Vellum draws itself stays unscaled.
- **Forage or pay mana.** A spell whose additional cost is to forage or pay
  mana, such as Feed the Cycle, first says "Choose an additional cost." on the
  line over the table, with the buttons "Forage.", "Pay {B}." and "Cancel".
  "Forage." then asks the question of a forage cost. A cost that can't be paid
  has no button, and with one left nothing is asked.
- **Foretold cards in exile.** A foretold card waits in its owner's exile as a
  card back for the opponent, who does not know its face, and as its face with a
  "Foretold" label at the foot of the card for its owner, in small text on a
  dark bar at the left, as the "Copy" label is drawn on a copy. The owner sees
  what each card will cost to cast, including {0}, from the turn it enters
  exile. A card given foretell shows its foretell cost in the choice of ways to
  use it, just as a card with printed foretell does. Foretell is seen only in a
  deck-builder hover, not on the table.
- **FPS monitor.** Settings can show a read-only panel at the top left of the
  native client. It reports current FPS, the lowest frame rate implied by a
  frame gap in the last minute, the app’s target, the display link’s rate when
  available, and the graphics tier being drawn, Enhanced or Baseline, in the
  words of Settings' Quality Level. When the renderer cannot draw Enhanced,
  Settings disables the choice and shows "Enhanced unavailable".
- **Friend or foe.** As a spell that says "for each player, choose friend or
  foe" resolves, its caster reads "Choose One" in the chooser of a modal spell
  for one player after another, in turn order from the caster, with the player’s
  name below the title and the buttons "Friend" and "Foe". That player’s
  portrait lights up and is not a button. Neither word is chosen beforehand,
  nobody can decline, and a click is final. Each answer is announced to every
  player as a vote is, with the word over that player’s life total, and is
  written to the log. The other seats see the spell on the stack and the wait,
  with no buttons. The friends’ instructions are then carried out before the
  foes’.
- **Hand cards put on the bottom.** The split prompt is headed "Put cards on the
  bottom." The player orders any cards they put on the bottom and can press Done
  with all their cards in hand. The opponent resolves the spell and draws cards.
  Their choice is hidden (kvVLJ_cS_KE 21:54.5).
- **Harnessed permanents.** A harnessed permanent wears a "Harnessed" label at
  the foot of its card, drawn like the label of a copy, until it leaves the
  battlefield. A label with no room beside the power and toughness stands in a
  row above them. The label comes with the light that plays on a permanent an
  effect changes. Both players see it. Under a permanent with an ∞ ability is
  that ability, dim until the permanent is harnessed and bright from then on. No
  recording shows harness.
- **Haunt.** MTG Arena has no card with haunt. The haunt ability asks for its
  target with the existing prompt for a target creature. Both players see the
  exiled card tucked under the creature it haunts, and several cards may lie
  under one creature. When that creature dies, the card goes to its owner's
  exile pile, and its ability appears on the stack with that card as its
  picture.
- **Heroic triggers.** A heroic trigger goes on the stack above the spell that
  caused it, with the usual trigger presentation.
- **Input section.** In regular-sized desktop windows, Settings ends with an
  Input section listing every action with two bindings, Keyboard and Controller.
  Choosing a binding waits for the next key chord or controller button and
  stores the override, warns before taking over a binding already used in the
  same context, and offers Reset to restore defaults. Arena has a few keyboard
  shortcuts and no controller support.
- **Inspired upkeep trigger.** An inspired trigger goes on the stack at the
  start of the upkeep, after the untap step, with the usual trigger
  presentation; the revealed card is shown with the existing reveal motion
  before it goes to the hand.
- **Jump-start and harmonize from the graveyard.** A spell with jump-start or
  harmonize in the graveyard is offered the way flashback is; harmonize then
  asks for up to one creature to tap.
- **Jumping between groups.** Tab and Shift+Tab (or the controller shoulder
  buttons) cycle focus between groups on the table and at the screen edge, and
  keys 1 through 5 jump directly to the player's hand, the player's battlefield,
  the stack, the opponent's battlefield, and the players. Arena has a few
  keyboard shortcuts and no controller support.
- **Junk tokens.** A Junk token joins the other artifacts. Activating it taps
  and sacrifices it. The token disappears after reaching the graveyard, and its
  ability stays on the stack. As the ability resolves, both players see the top
  card move to the right of the activating player's hand in exile wisps. The
  card stays there without a playable outline if the player cannot pay or has
  used the last land play. When the turn ends, an unplayed card returns to the
  exile pile without changing zones. Irascible Wolverine shows the same
  permission to play the top card this turn. The ability appears on the stack
  and the exiled card joins the opponent's hand row (KjeB9GiU-3c 51:22,
  KjeB9GiU-3c 52:19.5).
- **Keep one permanent by type.** Choose on the battlefield, one category at a
  time. The prompt names the types, as in "Choose an artifact to keep." and
  "Choose a creature or a planeswalker to keep." Confirm each pick with "Submit
  1".
- **Known cards in a library.** A known top card shows face up on its library.
  Clicking a library opens its browser, headed "Library" (or "Opponent's
  Library") and "N Cards": every card in library order, top first, each known
  card face up at its place and the rest as backs. No known card in the
  opponent's library is seen (by-nva, by-9es, by-dxx4). The player's own library
  stays a card back after their tutor puts a card on top, and after a look. Its
  "Library" browser ("9 Cards") lists the cards top first in a row, three
  unknown ones as backs and then the known ones face up (SN9QFe2kM4Y 38:16.5,
  gIhJjyoJ0_M 29:48, SswBO8aOOgc 20:15, TbrYIs2juCw 35:43.0).
- **Learn.** Learn opens the chooser a modal spell's modes use, titled "Learn"
  over "Lesson", "Discard, draw" and "Nothing". Lesson opens the browser of
  cards outside the game that a wish uses. No recording shows learn.
- **Looking at the table during a prompt on a phone.** The browser toggle sits
  beside the menu in the opponent's strip, with a 40-point touch target. The
  desktop recordings do not show where the phone puts it or how a browser's
  existing picks look on the exposed table. Vellum keeps the picks in the
  browser.
- **Loss to poison.** A player with ten or more poison counters loses the game:
  the result screen's reason reads "Ten poison counters" and the log says the
  player lost the game with ten poison counters, built like the library loss.
- **Magecraft trigger from a copy.** A magecraft trigger from a copied spell
  goes on the stack above the copy with the usual trigger presentation.
- **Mana ability that reveals cards from the hand.** A mana ability that reveals
  any number of cards, activated by hand, asks for the cards with the card
  chooser amplify uses, titled "Choose cards to reveal", and shows them with the
  existing reveal motion. Auto Pay reveals only as many cards as the payment
  needs and does not ask.
- **Mana from a card in hand.** A card in hand that can be exiled for mana, such
  as Simian Spirit Guide, is a payment source marked as Auto Pay marks any
  source. As its mana pays, the card flies to exile as a card exiled from hand
  as a cost does, and the mana streaks to the spell as a land's does. No
  recording shows a card paying mana from hand.
- **Mayhem: the opponent, several cards and the turn's end.** Only the player's
  own mayhem is seen, one card at a time. A card the opponent discards with
  mayhem turns face up as it leaves their hand, pauses in the middle of the
  table and lies face up at the end of their hand row, with the outline, wisps,
  cost and badge the player's has, and never spins round on the way. Several
  such cards discarded at once fly together. As the turn ends, those that were
  not cast fly from the hand row to the graveyard together. In a shared
  graveyard only the player who discarded the card has it in their hand row.
- **Miracle.** A permanent that lets its controller reveal the first card they
  draw each turn uses the same tray and buttons as miracle. It asks "Reveal that
  card?" for each such ability. The first card a player draws in a turn, if it
  has miracle, is held up in the tray as it is drawn, over the yes-or-no "Reveal
  for miracle?" answered "Take Action" or "Decline". On yes it is revealed to
  both seats, as "The Revealed Cards between reveals" shows a revealed card, and
  its trigger goes on the stack. As the trigger resolves, "Cast that card?"
  shows the card as the ways chooser does, with "Cast With" over "Miracle" and
  its cost, and "Decline" in the bar. On no it joins the hand as any drawn card
  does, and the opponent sees an ordinary draw.
- **Mutagen tokens.** A Mutagen appears beside the other artifacts. At sorcery
  speed, choose the token and target a creature on either side of the table.
  Cancel backs out before payment. The token taps and is sacrificed for the
  ability. Both players see the target gain a +1/+1 counter and its power and
  toughness change together if the ability resolves.
- **Mutating over or under.** As a mutating creature spell resolves, its
  controller is asked as a top-or-bottom choice is: "Over or Under?" with OVER
  and UNDER, beside the creature and the spell. The recordings show only the
  opponent mutating, never the choice. The creature merges, and takes its new
  power and toughness, before an ability that triggers on it goes on the stack.
- **Myriad.** As the trigger resolves, its controller is asked "Create a token
  copy?" once for each opponent other than the defending player, in turn order,
  with that opponent below the title: "Attacking Opponent 2". Decline is the
  default answer. The tokens then enter together, tapped and attacking. A token
  whose opponent controls a planeswalker is aimed with the prompt of any token
  that enters attacking, which offers that player and their planeswalkers alone.
  The trigger's plate reads "Myriad", and the one that ends it "Exile the tokens
  at end of combat." With one opponent nothing is asked. No recording shows
  myriad.
- **Notes made during a draft.** A card that reads what its player noted as they
  drafted shows it on one line of the card, for every player, where a
  permanent's chosen value stands: the highest number noted, or the names or
  creature types. A list that doesn't fit ends with the number of values left
  out, as "Grizzly Bears, +2". The inspection panel shows "Noted:" and the whole
  list. The notes are those of the card's present controller, so the line
  changes with control; a controller without notes sees "Noted: 0" for a number
  and no line for names or types. A card in a hand or a spell on the stack
  carries the same line. The draft sentences stay in the card's text and offer
  no button.
- **Opening a dropdown.** A dropdown's list on the menu card, such as a deck on
  a format's deck screen or a setting in Settings, appears in the frame that
  answers the press, with no entrance, so that it never lags the click. It
  closes in 110 ms, fading as it slides 6 points back into the field, down from
  a field above it or up from a field below it, and takes no presses while it
  closes. The field's arrow fades from pointing down to pointing up as the list
  opens, and back as it closes. Nothing else moves. With reduced motion the list
  goes at once. Arena's menus have no such lists in the recordings.
- **Opening Attractions, their decks and junkyards.** Arena has no Attractions,
  so they use its nearest patterns. A player's Attraction deck lies face down
  past their exile pile, or on a phone, smaller, in the place exile leaves free
  under the graveyard, with the count badge of a group of identical permanents.
  Nobody can press it, because no view lists its cards. Their junkyard lies face
  up beside it and is browsed and counted like a graveyard. Each takes no room
  until it holds a card, except that a hand keeps clear of the junkyard's place
  while the deck has cards, so that the hand stays still when the first card
  goes there. In a game for ante both stand one place farther along. An opened
  Attraction flies from the deck and turns face up on the way, as a permanent
  put onto the battlefield from a library does, one after another. One that
  leaves play goes to its owner's junkyard as a card goes to the graveyard,
  whoever controlled it. The numbers lit up on an Attraction stand on small
  plates at the lower left of the card, so two printings never pile together.
  Inspecting it lists 1 to 6 under the face with the lit ones in gold.
- **Opponents on a phone in a game of more than two.** The bottom half of the
  table is your board and the top half one opponent's. A strip of badges above
  it holds one badge per opponent in turn order, with their life, their hand
  size and the commander damage they have dealt you. The shown opponent's badge
  is highlighted, and the active player's has a gold ring. Tapping a badge, or
  swiping across the top half, shows another opponent. The top half moves by
  itself to an opponent who begins their turn, attacks you, or puts a spell or
  ability that targets you or your permanents on the stack. It also moves when
  you are asked to choose among permanents that are all one opponent's, as Order
  of Succession asks. Otherwise it stays put while you answer a prompt, and for
  the rest of a turn in which you chose an opponent yourself. An arrow to a card
  of an opponent not shown ends at their badge, and a badge is a player target.
- **Ordering the copies of one spell.** When one effect copies a spell for each
  of several creatures, as Zada, Hedron Grinder does, the player who makes the
  copies puts them in order in the row that orders triggers. It is titled "Order
  Copies", and each copy is shown as the creature it targets. A copy that
  targets a player, as Radiate can make, is a plain tile with "You" or "Your
  opponent" on it, and those open at the right of the creatures. The row opens
  with the creature that entered the battlefield first at the right, over
  "First", which is the copy that resolves first, and any item can be dragged
  until Done is pressed. The copies then go on the stack with an arrow each. The
  question is not asked for one copy or for creatures that are all alike, and
  the opponent sees only the copies on the stack. No recording shows it.
- **Ordering the copies of several spells.** When one effect copies several
  spells, the player who makes the copies picks which spell to copy next in the
  ordinary pick prompt, "Choose which to copy next.", and then chooses that
  copy's targets. Each copy goes on the stack over the one before, so the last
  one made resolves first. The question ends once one spell is left to copy. An
  effect that copies several abilities asks the same of them, and each is picked
  where it lies on the stack. The recordings show copies of only one spell at a
  time.
- **Party and coven.** Each card that counts a party wears a badge with four
  diamonds and the size of its controller's party, or of its owner's for a card
  in hand. It is in the tiles at the lower left of a permanent, and at the upper
  left of a card in hand, of a spell or ability on the stack and of the
  inspected card. Both players see it on every card they can see. Under the
  inspected card are the size, what a party is and the creature types that would
  add to it. No player picks the members of a party. Coven is text only: its
  ability word is rendered as Landfall's is. No recording shows coven. Arena
  picks no party members either. It puts a gold badge with the size of its
  controller's party on each card that counts one, on the battlefield, on the
  stack and in the hand, and inspecting the card lists the types that would add
  to the party (5kkWu5BExSs 23:41.0, 5kkWu5BExSs 24:10.5, xroO6ofo5mk 23:54.5).
- **Paying both distinct kicker costs.** When the caster can pay both kickers,
  the fourth face in the casting chooser puts both Kicker captions and their own
  mana costs under one Cast With heading. Each face shows its total mana cost.
  On the stack both players see one Kicker marker naming the paid costs.
- **Paying echo.** At the upkeep of the turn after a permanent with echo enters,
  its controller is asked to pay the echo cost with the existing pay-or-not
  prompt, and declining sacrifices the permanent. No recording shows an echo
  payment.
- **Paying energy before choosing a counter.** When paying energy lets the
  player choose a kind of counter, the energy streak reaches the resolving
  ability and the badge shows the remaining energy before the Choose One prompt
  opens. Only the paying player sees the options. Declining or having too little
  energy skips the choice.
- **Paying from a large counter balance.** Above 128 counters, the counter
  payment stepper also offers five-counter steps. The single steps can reach
  every amount up to the balance.
- **Paying life for mana.** While an effect lets a player pay life for mana
  (Channel, of Yavimaya Bloomsage), their life total takes the payment at each
  of their priorities, and a "Pay 1 life" button stands beside Auto Pay while
  they pay a cost. Each press takes the life and adds the mana at once, with
  nothing on the stack. In a payment the lands stay the default, Cancel gives
  the life back, and the button goes away once the mana in the pool pays the
  cost. No other player sees the outline or the button.
- **Paying to end an effect, to stop a trigger or for mana with life.** No
  button stands above Pass for these. The card or life total that the action is
  on has the outline of a playable card, and one click takes the action where it
  is the only thing to do there; otherwise the click opens the choice among a
  card's ways, where each says its cost and what it does, as "{W} End this
  effect (Calming Licid)" or "Pay {U}: stop Quenchable Fire". Ending an effect
  is on the permanent that the effect is on, even across the table. Stopping a
  delayed trigger is on its source, wherever that lies in sight, else on what
  the trigger will act on, else on your life total. Paying life for mana is on
  your life total. Only the player who may pay sees the outline, nothing goes on
  the stack, and the option alone never interrupts automatic passing.
- **Paying untap and mill costs.** Paying {Q} untaps the permanent with the
  existing untap motion as the cost is paid. A mill cost moves the card with the
  existing mill motion after the other costs are paid.
- **Paying with permanents.** For crew, the question is "Tap any number of other
  creatures you control with total power {count} or more." Cancel takes back the
  activation. Submit counts the selected creatures' power. For waterbend, the
  title is "Pay {3}." with what is left to pay, so it counts down as permanents
  are picked. Cancel sits above Auto Pay and takes back the activation. A
  convoke or improvise payment has the same Cancel, which returns the spell to
  the hand and untaps what was picked. A spell with improvise has a gold wrench
  in a gear at its top-left corner on the stack, for both players. Waterbend,
  convoke and crew share the rest of the payment controls. Start with no payment
  highlights. Hover over Auto Pay on desktop or long-press it on mobile to see
  which permanents Vellum would use. Click or tap the button to accept. To pay
  manually, click or tap each permanent you want to contribute. For a
  three-creature Convoke, pick A, B and D directly even if Auto Pay would use A,
  B and C. After each manual pick, recalculate the proposal for the remaining
  cost and keep the player's picks. Let the player finish manually or accept
  Auto Pay for the remainder, and stop taking picks once the cost is covered. A
  question whose yes pays a cost at once (pay {1}, or the spell is countered)
  shows what that button would tap the same way, on hover or a long press, and
  nothing before. Arena documents the preview and acceptance gestures in its
  [May 23, 2019 patch notes](https://devtrackers.gg/magic-arena/p/3e5941f1-may-23-0-15-00-00-patch-notes).
  A selected permanent turns and carries a tap mark, and an outline means one
  thing at a time: at rest every permanent that can pay wears the outline of
  what may be picked, and while Auto Pay shows its proposal those it would tap
  alone show, in their ring. Once a pick has paid part of any other cost, the
  prompt says after what it asks how much is still to pay (by-1y4, by-uld,
  by-4hjm, by-z973, by-szrn, by-uq8, by-x45, by-hmfq, by-tyf). Metallic Rebuke
  has a gold wrench in a gear on a dark tile at its top-left corner on the
  stack. Crew shows Cancel and Submit. Selecting one 2/2 changes Submit 0 to
  Submit 2. Selecting a second changes it to Submit 4. The heading stays fixed.
  The chosen creature gains an outline and taps when submitted. A waterbend cost
  of {3} is asked as "Pay {3}." with Cancel above Auto Pay. Each permanent
  picked taps at once and the title counts down, to "Pay {2}." and "Pay {1}."
  (Q-Hlet3WXig 33:50.0, bJQDi6NIrZA 54:40.0, RwKoGGUmw2k 23:09.0, RwKoGGUmw2k
  23:09.5, Z7v8MeRXmR0 5:40.5, Z7v8MeRXmR0 6:40.0, Z7v8MeRXmR0 6:40.5,
  Z7v8MeRXmR0 7:25.5).
- **Permanents entering together.** When permanents a player controls enter the
  battlefield at the same time and the order of their timestamps could change
  what their abilities do, the player picks them one at a time, earliest first,
  in the ordinary pick prompt: "Choose which enters first." Arena orders them
  without asking, as far as the recordings show.
- **Pick-up mode.** Pressing Confirm on a card or item that must be dragged to a
  destination picks it up, lifting it as a drag does; directional moves then
  step only among valid drop targets, Confirm drops it, and Cancel puts it back.
  When arranging cards inside one pile or row, Confirm picks a card up, Left and
  Right move it one place, and Confirm sets it down. Arena has a few keyboard
  shortcuts and no controller support.
- **Picking a land on the phone.** A touch on a visible land reads it or uses it
  in the open prompt. A touch on a stack of lands opens the row's viewer so that
  its covered cards can be pressed, as in "A crowded row on a phone". A land
  pressed in the viewer behaves as it does on the table. The viewer closes when
  dismissed or when the prompt ends. Arena's recordings show no phone.
- **Playing a modal double-faced card.** A card that can be cast or played as a
  land opens "Choose One" over "Click an option below to select it.", with the
  land face at the left and the spell face at the right. Neither face has a
  label, as the two halves of an Adventure card have none. When only one face
  can be used, a click uses it without asking. The other player sees only the
  face that was chosen. The opponent's Boggart Trawler and the player's Sink
  into Stupor are on the stack as their spell faces. The choice between the
  faces is not seen (Qy_lGXCxs2w 33:11.0, Ho50lkx10Zc 47:05.5).
- **Playing a Plains Mountain.** Plateau enters through the ordinary land play
  animation. Its white and red mana abilities use the normal mana controls and
  payment animation.
- **Playing cards from an opponent's hand.** The cards of an opponent's hand
  that you may play (Sen Triplets) glide together to the end of your hand row as
  the ability resolves, face up and with the wisps of a card you may cast from
  exile, lands and spells alike, and glide back when the permission ends. A card
  drawn meanwhile joins them once it is in that hand. The opponent's hand count
  still counts them, and on the opponent's screen their hand stays where it is.
- **Populate.** Populate picks a creature token to copy with the existing target
  prompt, and the copy arrives as any token does. No recording shows populate.
- **Processing cards from exile.** A cost that puts cards opponents own from
  exile into their graveyards, as Processor Assault's does, asks for them in the
  chooser of an exile cost, after the targets. The chooser is headed "Choose
  One" over "Put a card an opponent owns from exile into that player’s
  graveyard.", or for two "Choose Two" over "Put two cards your opponents own
  from exile into their owners’ graveyards.", as Arena heads its pick of a card
  exiled with Currency Converter. It lays out every card in exile that an
  opponent owns, in a fan. When several opponents own some of them, each owner's
  cards stand in a labeled box instead, "Opponent's Exile" and "Opponent 2's
  Exile". Cards exiled face down together that the player may not look at are
  one card back, or as many as could be picked, and picking it takes one of them
  at random. "Submit" waits for the exact number, a pick can be taken back, and
  "Cancel" takes back the cast. With one way to pay nothing is asked. Each card
  then flies from exile to its owner's graveyard before the spell resolves, and
  one that a replacement keeps in exile stays there. The cost of an ability, as
  Cryptic Cruiser's, asks the same way. An effect that offers it, as Ulamog's
  Nullifier's, and a permanent that offers it as it enters, as Ulamog's
  Despoiler, first ask over "Take Action" and "Decline", only while there are
  enough cards, and Undo at the chooser goes back to that question. The other
  players see the spell and those moves alone.
- **Proliferate.** Proliferate is a pick of players and permanents with
  counters, built from the multi-pick that sacrifice and discard use: the
  players' avatars and the permanents with counters are highlighted, titled
  "Proliferate" over "Choose players and permanents", with Submit and the number
  picked or Submit 0. The counter badges on all chosen players and permanents
  update together. Each additional proliferation has its own choice and counter
  updates.
- **Provoke untap.** Provoke untaps its target with the existing untap motion
  before blockers are declared.
- **Radiation.** Everyone sees each player's rad count beside that player's life
  total. Energy stays closest to the orb. Inspecting the orb lists the counters
  by name. If the active player has rad counters as their precombat main phase
  begins, Radiation appears on the stack as an ability without a source arrow.
  Players can respond as usual. When it resolves, the milled cards move to their
  public destinations in one group. Then the life total and rad count change.
  Abilities triggered by milling go on the stack afterward.
- **Reading a card in a revealed hand.** While an opponent plays with their hand
  revealed (Telepathy, Stromgald Spy), or after an effect revealed some of its
  cards, hovering a face-up card in their hand row shows the whole card in the
  inspector, since only its lower edge shows on the table.
- **Reduced motion.** Reduce motion offers System (the default), On and Off,
  where System follows the operating system's reduce-motion preference. When
  reduced motion is on, looping and ambient effects hold still, one-shot effects
  (bursts, flares and particles) are not played while their sounds still play,
  and moving objects travel at the faster reduced script clock rate. Sheets,
  menus and screens appear and go with no transition, hover and press easing
  completes at once, and camera moves cut to their end.
- **Removing a permanent's counters as a payment.** A card that lets its
  controller remove counters from it as an ability resolves ("you may remove two
  oil counters from it", or "unless you remove two oil counters from it") asks a
  yes or no question about that permanent, "Remove two oil counters?", with
  "Take Action" and "Decline". A player whose permanent has too few counters is
  not asked.
- **Restricted mana.** Mana that may be spent only on some things, such as
  Eldrazi Temple's second ability, shows nothing apart from other mana: the land
  bursts and streaks as any land does, and Auto Pay and the payment never offer
  it for a spell it may not pay for. No recording shows restricted mana in a
  pool or a payment.
- **Revealed and shuffled instead of going to a graveyard.** A card that is
  revealed and shuffled into its owner's library instead of going to a graveyard
  is shown with the reveal presentation, then moves to the library with the
  move-to-library and shuffle motions.
- **Revealing a search result put on top.** Personal Tutor uses the filtered
  library browser. The chosen sorcery is revealed to the opponent and becomes
  the known top card after the library is shuffled.
- **Riot, unleash and tribute choices.** As a creature with riot resolves, its
  controller chooses in the chooser fabricate uses. The heading is "Riot", and
  the two ability faces have the art and name of the creature: "Put a +1/+1
  counter on Zhur-Taa Goblin." at left and "Zhur-Taa Goblin gains haste." at
  right. One press on a face answers, and a creature with two instances of riot
  asks twice. Unleash asks "Put a +1/+1 counter?" as the permanent resolves;
  tribute asks the chosen opponent.
- **Settings card.** Settings is one scrolling card, the same on the main menu
  and over a game, whose sections are Vellum's own: Gameplay, Graphics,
  Accessibility, Audio, and Language and Privacy. In regular-sized desktop
  windows, Settings also shows FPS Limit, Full Screen, Resolution, Mute in
  background, and the Input section. The (i) information cards on the two
  reporting settings and the Input section are Vellum's own too. Arena's
  Graphics, Audio and Account screens are never opened in the recordings, so the
  remaining settings and their defaults are composed from Vellum's controls:
  Quality Level (Automatic, Baseline, Enhanced), FPS Limit (Display, 60, 30),
  Full Screen, Resolution and FPS monitor under Graphics; Font Scale, Reduce
  Motion and Colorblind indicators under Accessibility; Master, Music, Effects,
  Mute and Mute in background under Audio; Card Language, Send crash reports and
  Send gameplay logs under Language and Privacy.
- **Settings explanations.** Only Send crash reports and Send gameplay logs have
  an information button. Its card says what the setting sends, where it goes and
  what it is used for, over an underlined Privacy Policy link that opens the
  website's policy in the browser and leaves the card open. The About page has
  the same link under the version. A press on the button opens the card over the
  rows beneath, without adding a row, until a second press, a press elsewhere or
  Escape. Opened from the keyboard or a controller, the card has the focus on
  its Privacy Policy link, and Escape closes it. Hovering does not open it,
  because a card shown on hover would cover the controls of the rows beneath
  while presses still reach them. The button accepts pointer, touch and keyboard
  input.
- **Settings input bindings.** The Input section groups actions by where they
  apply and shows each action's current keyboard and controller bindings in the
  scrolling card. Each binding has its own button, and Reset is at the end.
- **Shadow in combat.** When a creature with shadow attacks, the blocker prompt
  highlights eligible creatures with shadow. Inspecting a creature with shadow
  shows its reminder text in the card inspector. Arena shows the Shadow reminder
  when inspecting Dauthi Voidwalker. The recorded hover does not show a blocker
  declaration (RwKoGGUmw2k 32:07.0).
- **Shared piles.** A shared-deck table draws one shared library, one shared
  graveyard and one shared exile pile with the same card look, tilt and scale as
  per-player piles, placed from each profile's `shared_piles` data in one column
  at the table's left edge on every layout: the library on the seam between the
  two players' creature rows, the graveyard above it and the exile pile below
  it. The battlefield rows beside the column start right of it, and the phone's
  prompt pill keeps clear of it. The per-player pile places stay empty. The
  clockwork table reconfigures for a shared-deck game: the left side opens into
  a tall vertical stadium bay that encloses all three shared piles, holding a
  meshed vertical gear column with a brass library platter in the centre (with
  an amethyst toward each player), a steel-trimmed graveyard platter above it
  and a bronze-trimmed exile platter below it, linked directly on desktop and
  tablet layouts or through transfer pinions on tall phone layouts. The
  upper-left cutout is omitted, and the right side switches to a symmetric
  twin-satellite balance escapement with mirrored steel bridges and a brass
  pointer aimed along the centre seam. A table where each player has a library
  keeps the usual gear trains and upper-left cutout (BZ551, BP7WH).
- **Shield counters.** A shield counter is a grey disc down the permanent's
  right edge, placed like a stun counter, with a shield before its count. Damage
  it prevents uses the prevention motion, and the counter leaving uses the
  counter-removed motion. No recording has one.
- **Shortcut.** At a priority where a loop of your cards can repeat, the prompt
  bar shows one "Shortcut" button stacked over the pass button, however many
  loops it offers. It opens the Propose Shortcut modal, an Amethyst card over
  the table as the game menu is: its body lists each loop with its card and what
  one iteration does, and under the selected one a list for each choice the loop
  asks, with the alternatives that would not work disabled, a dropdown of
  opponents in a game of more than two, and the stepper that picks how many
  times it runs, or "Until you win". The body scrolls when they overflow it.
  "Propose" sends the proposal, and "Cancel" goes back to the priority. Pressing
  nothing leaves the loops to be offered again at the next priority. Each other
  human player is then asked, in turn order, even one who could only pass, in a
  responder modal of the same card style, titled "Opponent n proposes a
  shortcut" (n is the proposer's place in turn order). It shows the card, what
  one iteration does, the count ("Until they win" for a loop that runs until the
  game ends) and the alternatives the proposer chose. "Accept" takes the
  proposal as it is, and "Respond at" names the iteration, set with a stepper
  from 1 to the count, where that player will choose differently. It has no
  close button, so it cannot be dismissed without answering. The loop does not
  start until each has answered. While the others answer, the proposer's bar
  reads "Waiting for opponents" with a "Cancel" button over it, which takes the
  proposal back and returns to the same priority. The game log says "You will
  respond at iteration n" or "Opponent will respond at iteration n" for each
  player who named one, and one line with the card and the count once the loop
  has run. An agent's proposal reaches a human through the same responder modal.
  Arena has no shortcuts.
- **Single Player's format selector and Commander's opponent count.** Single
  Player opens a format selector with Draft, Dandân, Constructed and Commander,
  each a button that opens its own page. Draft has no game yet, so its page says
  it is coming. The deck screen of Dandân, Constructed or Commander holds its
  decks, the AI effort, Fair deal and, at its foot, Start, and Back returns to
  the format selector. Dandân offers no deck to choose. Commander lists the
  available decks in one dropdown. The Opponents buttons let you choose one to
  five opponents, with three selected by default. Start seats you and that many
  AI players, each playing another Commander deck. Arena has no free-for-all
  multiplayer, so the recordings show no such controls.
- **Sneak in the declare blockers step.** During the declare blockers step, a
  player casting a spell for its sneak cost picks an unblocked attacker as for
  ninjutsu. Cancel stays available until Submit 1. The attacker flies to its
  owner's hand, or disappears if it is a token. The spell waits on the stack for
  responses. A permanent enters tapped and attacking the same defender. A card
  in a graveyard that has sneak or is given it, and that its player may cast
  from there, is shown beside the hand and cast the same way, with one face in
  "Choose One" for each sneak cost.
- **Snow mana in a pool.** A pool that holds mana from snow sources ends in a
  small {S} and how much of its mana that is, for both players. That mana is in
  the counts of its colors too, so the {S} is drawn smaller than their symbols.
  {S} is a deep blue snowflake on an icy slate disc wherever it appears, cards
  included. No recording shows snow mana floating.
- **Soulbond.** The pairing is the existing single-pick prompt titled "Pair with
  a creature?", answered by a creature or Decline. Each creature of a pair wears
  a "Paired" label at the foot of its card while the pair holds, and hovering
  either outlines the other as hovering a card outlines it. The label leaves
  when the pair ends. No recording shows soulbond.
- **Soulshift.** Soulshift's trigger asks the existing may-return pick over
  Spirit cards in the graveyard. No recording shows soulshift.
- **Source-bound untap and control effects.** A permanent kept tapped or
  controlled by another permanent’s effect for as long as that source stays in
  place has no extra mark. The source explains the effect. Pointing at a tapped
  source outlines each permanent it holds while it stays tapped, and pointing at
  a held permanent outlines its source; a controller’s or keyboard’s focus and a
  press on a phone do the same. When it ends, a creature that changes
  controllers moves back to its controller’s side.
- **Special actions from the hand.** Pressing a hand card with foretell or
  suspend opens the choice of ways to use it, as plot does: its cast face as a
  card, dimmed when it cannot be cast now, beside one card for each special
  action, with the card's name above it and the card's own "Foretell" or
  "Suspend" line, without its reminder, as its text. Choosing one pays its cost,
  exiles the card at once and leaves priority with its player. No recording
  shows either taken from the hand.
- **Speed on a phone, and its tip.** The phone has no room at the table's left
  edge for a player's speed. It is a plate in the row of the player's badges,
  with the number and the four chevrons in small beside it, and on the badge of
  an opponent whose board is not shown it is a small number in the last filled
  chevron's color. The pointer or a finger resting on a speed names it, as on
  every other badge.
- **Split second.** The opponent is not stopped for priority while a
  split-second spell is on the stack; nothing new is drawn.
- **Squad payments and copies.** The caster chooses how many times to pay under
  "Choose options." The stepper starts at zero and stops at the highest
  affordable count. Its button says "Squad N", and Cancel takes back the whole
  cast. A cost paid by exiling or discarding cards opens the usual cost browser
  for the total due. A zero-only choice is skipped. Once the cast is committed,
  both players see the paid count on the spell. When the original enters, its
  trigger shows the same count on the stack. The token copies enter together
  when that trigger resolves. When the row has room, the creatures already in it
  stay in place as the copies appear beside them, and the row centres once the
  trigger has left the stack. This holds for any permanent whose own trigger
  copies it.
- **Sticker and reroll prompts.** The choices that stickers and paid rerolls ask
  use the shapes and buttons Vellum already has, under "Choose up to three
  sticker sheets.", "Choose dice to reroll.", "Choose an object to sticker.",
  "Choose a sticker.", "Choose a name.", "Choose which card keeps the stickers."
  and "Choose a letter.". Choosing sheets and declining a sticker end with
  "Done". A sole object that can take a sticker is not asked about. Every
  sticker of the player's sheets is a button, sheet by sheet: a name in
  quotation marks, a picture by its place on its sheet, or an ability or a power
  and toughness with its ticket cost. A sticker already on an object says
  "Used", and it and one that costs too many tickets are dimmed in their places.
  The line under the question says how many tickets the player has, or the
  highest cost where they pay none. Done puts no sticker on the object. Back,
  shown when the player chose the object, takes that choice back with Undo. The
  places for a name sticker are buttons with the whole name that each would
  make, two in a row on desktop and one on a phone, for the object's controller,
  and the letters are buttons in rows of nine, or of as many as fit a phone.
  Both choices are then told as any chosen value is. When Monitor Monitor lets a
  player reroll, the chooser asks "Choose dice to reroll." over "Pay {1}." right
  after the dice are rolled, with each number they show as an option, which can
  be taken once for each die that shows it. The button below says "Decline"
  until a die is taken and "Pay {1}" after that. The permanent that offers it is
  outlined, and with several, "Change a roll?" has the player pick one first.
  The dice are thrown on the table once, with the results that count. A creature
  spell that Wicker Picker lets you kick opens the way chooser with one copy for
  each number of sticker kickers paid, captioned "Cast With" and "Sticker
  Kicker", and each one paid then asks "Choose a sticker." about the spell on
  the stack, which Cancel still takes back whole. That spell wears the tag
  "Kicker". An object with a sticker wears the label "Stickered", and inspecting
  it lists its stickers. A player with sticker sheets has a plate with a pale
  sheet on it in the row of their emblems, for everyone to see. Its tip,
  "Sticker Sheets", lists each sheet's stickers, with the used ones dimmed. On a
  narrow phone each sheet has a plate of its own, "Sticker Sheet 1" and so on. A
  ticket counter wears the ticket symbol of the printed {TK}.
- **Strive.** A strive spell’s payment prompt shows the total cost including
  each target beyond the first. The target prompt offers only as many targets as
  the player can pay for.
- **Suspended cards and time counters.** A suspended card waits in its owner's
  exile face up with its time counters on the card's counter badge, as any
  counters on an exiled card are shown. Suspend is seen only when a cascade
  casts it, so no recording shows the counters ticking down.
- **Taking back a pawprint pick.** In the chooser of modes that cost pawprints,
  a press on a copy in the pile takes that pick back, and a number key adds the
  mode in that place. The recordings show picks being added and never one taken
  back. On an upright phone and in a narrower desktop window the pile lies
  between the modes and the buttons, and on a phone held sideways under the
  buttons. Each copy always shows an edge wide enough to press.
- **Taking back one mode.** The recordings only show cancelling the whole cast.
  Cancel discards the picks and returns the spell to hand.
- **Targets that share a creature type.** Each target picked takes the outline
  from every creature that shares no creature type with all of those picked, and
  unpicking it gives the outline back.
- **Targets with a limit on their total.** Targets with a limit on their total
  mana value or power are picked in one prompt. Submit counts what the picks
  come to over the limit, as “Submit 2/5”, the way it counts the selected power
  of a crew payment. A card that would take the total past the limit loses its
  outline.
- **Text-changed cards.** A spell or permanent whose text or type line was
  changed by a text-changing effect keeps its printed card's scan, unchanged, on
  the table and in the zoom view, and is never redrawn. It shows a "Text
  changed" tag on the table. Its new type line and rules text are shown outside
  the card: in the lines under the card in the inspector, and on the ability
  plate of any ability it puts on the stack.
- **Thassa's Oracle's look.** A look at the top cards of a library that may put
  one back on top and sends the rest to the bottom in a random order uses the
  look-and-take screen Vellum has: the cards fanned over the shaded table under
  "Put one of them on top of your library?", answered by "Submit" with the count
  or "Decline". The random order of the rest asks nothing. The recordings show
  Thassa's Oracle only when it wins at once, with no look on screen (XQi0k3X_Zu0
  15:08.0, Qrd11-wXZrk 26:57.5).
- **The Analytics prompt.** Before the opening hand of the first match an
  install plays, a panel over the shaded table asks "Is it ok if we collect
  anonymized crash reports and gameplay logs in order to help with debugging?
  You can change this at any time in the Settings." under the title "Analytics".
  The footer shows No Thanks on the left and the violet Sure button on the
  right. The opening hand and mulligan controls appear after either answer, and
  the panel never opens again. The words are the owner's. It is an Amethyst card
  that takes every press meant for the table.
- **The build at the game menu's foot.** The game menu footer shows the running
  build's serial version (for example, v21) and the first seven characters of
  its commit on one line in small, dim text. It shows each value when the host
  supplies it. The main menu's About page also shows the build.
- **The companion action button.** The player's companion line shows the
  three-mana cost. Press the line to inspect the card and open the action when
  the player can pay. The card flies from the line into the hand, then the line
  goes away. The player's companion also sits face up to the right of their hand
  with a three-mana badge. The player uses that card to take the action, then
  the card joins their hand. The companion line gives way to the player's
  ordinary title (\_IBqPx0gcag 5:05.0, \_IBqPx0gcag 5:07.0, WCknTZNbraE
  22:32.5).
- **The desktop table of three to six players.** Arena has no free-for-all game,
  so the desktop table divides itself into one region per player, in two rows,
  built from the two-player table's halves. Your region is in the bottom row:
  the whole row at three players, its left at four and six, its left two thirds
  at five. Turn order runs clockwise on the screen from you, up the left, along
  the top row and back along the bottom. The top row's regions face you as the
  two-player opponent's half does; the bottom row's face up as yours does. Each
  region holds its player's three rows, piles, life total, pool, step stops and
  badges where the two-player half holds them, squeezed across the table into
  the region's width, and its rows shrink their cards as a crowded row does. An
  opponent's hand is a small fan of card backs at the window's edge beside their
  region. The stack keeps its column at the right, which the regions beside it
  leave free, and the prompts and banners keep their places on the window. One
  camera frames the whole table.
- **The failure notice.** A failure stays visible until a player dismisses it or
  another failure replaces it. The Amethyst menu reserves space inside the card,
  where the player can press the message or its close button. During play a dark
  panel with a red rim sits at the top edge and has its own band on the phone.
  "The game stopped." offers Resume. Other messages include "A saved game could
  not be restored.", "Could not save. Check disk space.", "The game could not
  start." and "Settings were reset." The player can still use the rest of the
  screen.
- **The graphics device lost on the desktop.** When the GPU device is lost or
  fails, the desktop app stops drawing, shows the system's alert titled "Vellum"
  with "The graphics device was lost. Vellum will close; your game is saved."
  and one OK button, and closes. The game resumes from its save at the next
  start. A phone app stays open without drawing.
- **The initiative.** The player who has the initiative gets a badge of the
  monarch's kind, with a gold banner on it, in the place of their designation
  badges, after the monarch's when they hold both. It glides to the other
  player's half when the initiative changes hands, and its tip shows the card
  "The Initiative" at full size. No recording shows the initiative.
- **The Multiplayer page and the room.** The recordings show no Direct Challenge
  screen. Every page is built from Amethyst cards, buttons, text fields,
  dropdowns and icon buttons, and wording follows the rest of the menu. The
  Multiplayer page starts with a violet Host game button. Below it, a centered
  Have an invite? heading separates the button from the invite field and the
  Join game button. The three controls share the same width. Join game stays
  disabled until the player enters an invite. Rejoin and Resume follow when
  there is a game to go back to. When a past opponent is hosting, Open games
  appears below these actions. Each open room shows its host and format, the
  number of open seats for a room of more than two players, and a Join button.
  Host game opens a format picker laid out as Single player's, one button each
  for Dandân, Constructed and Commander, and picking one opens the room at once,
  with no Create button. The room is the setup page: its format over one row per
  seat. Commander opens with four seats and the others with two. The player's
  own row holds their name in a text field, which the other players see as they
  type it, and their deck dropdown (outside Dandân); other players' names are
  labels, and other players' decks are not shown. A ready guest's row is ticked,
  a guest not yet ready has no mark, and a disconnected guest's name is dimmed,
  with no words for either. The host gets an X icon button on each seat it may
  remove, which removes the seat, or empties it when the room is at its fewest
  seats. The first open seat shows Copy invite link (Share on a phone, whose
  label says Copied until the next press in the room, disabled and reading
  Connecting… until the room's connection has opened, and again while the room
  has been without its relay for five seconds, when the failure notice says once
  that other players can't reach the room yet) and Add AI, which has the AI play
  that open seat. Once every seat is filled by a guest or an AI, neither Copy
  invite link nor Add AI is shown for the host; removing a guest or AI reopens
  the seat and restores both. Formats that can grow (outside Dandân's two fixed
  seats) show Add seat under the seats, enabled while the room has fewer than
  its most seats; adding a seat opens a new vacant seat. A guest has a Ready
  toggle in its own row and an invite button under the seats. For the host,
  Start stays in the card footer and is enabled once every guest is connected
  and ready; Play again appears after the game. The card's close button leaves
  the room for a guest. A join the host refuses for another version offers
  Update in its notice while a newer version is downloaded. While a join is in
  progress, the pressed Join game, Rejoin or open game's Join reads Connecting…
  with a Cancel button under it, the page's other join and host buttons are
  disabled, and leaving the page cancels it. The main menu's Continue to a
  joined game opens the Multiplayer page in this state. A join that never
  reaches a host leaves the invite in its field and says in the failure notice
  that the invite isn't valid, that the player is offline, or that the host
  isn't answering.
- **The opponent's draws and discards.** A card the opponent draws flies face
  down from their library to their hand, as long as any card flies and never
  spinning round on the way. One they discard flies to their graveyard and turns
  face up on the way, as their spells do. Only the player's own are seen.
- **The opponent's opening hand actions.** While the opponent chooses their
  opening hand actions, the other player sees the table with their own hand at
  its foot. A card the opponent puts onto the battlefield then flies there from
  their hand, as a card put onto the battlefield from a hand does at any time.
  Arena's opponent seat is filmed only for a revealed Devourer of Destiny, which
  stands in the Revealed Cards pile.
- **The phone.** It plays what the desktop plays; its layout and gestures are
  Vellum's own. Every motion is one of the desktop's verbs between the phone's
  places. A card flies between your hand's fan, the stack at the right of the
  middle band and its row; the opponent's leaves and joins the card backs at the
  top edge. A draw leaves the library's pile in its player's strip, and a card
  put into a graveyard lands on that pile. An ability lifts out of its source to
  the stack, and a token appears in its row. The rows make room as the middle
  band grows for the stack, so a source glides aside while its ability lifts. An
  exiled card rests unseen under its owner's graveyard and is listed in that
  graveyard's sheet under exile's name, below the graveyard's cards. While the
  graveyard holds none, a button reading Exile stands in its place and opens the
  exiled cards. One held by a permanent remains tucked under it. A card that
  leaves the exile pile for that graveyard comes out beside the pile and lands
  on top of it. An emblem stands after its controller's other permanents, and
  its ability lifts from that card. Each player's permanents stand in three rows
  across the screen: creatures nearest the middle, then other permanents, then
  lands. The creatures' row takes most of the screen's width, and the other
  permanents' row runs to its right edge. Crowded rows shrink their cards to
  fit, as the desktop's do, and past that stand as one pile ("A crowded row on a
  phone"). Lands are at most 40px wide, less where a short phone has no room for
  them, and are read by pressing them. Every other card stays at least 40px
  square to press, and shrinks no further. A hand too large for one row takes
  further rows above it. Hand rows are centered. An upper row that would cover
  the viewer's own piles moves beside them so the piles can still be opened. The
  phone centers a board at most 430px wide and scales a 375px board to fit
  narrower screens. Sounds follow the same steps. What the desktop shows around
  its table is composed for the phone from the same pieces. On a phone, Home and
  its pages fit the same upright card within the safe area. Single Player's deck
  screens keep the deck choices, AI effort, Fair deal and Start in one scrolling
  column. When the keyboard opens, the focused field stays visible. The game
  result shows over the board with its reason and any culprit card centered, and
  the full-width result buttons stay above the bottom safe area when the result
  is shown or put aside. The opening shows the coin above two centered rows of
  cards, with bottom picks in slots beneath the hand and full-width actions
  above the bottom safe area. The menu button opens the game menu, a card that
  also holds Log and Report bug. Full control's mark stands at the end of the
  middle band. The phase icon stands under the menu button, unlit; a touch on it
  opens both players' stops in a panel under it. A touch outside the panel or on
  the phase icon closes it. Unspent mana lies beside its player's life total,
  and the combat damage on its way on the total's rim. A touch on a graveyard,
  or on a library with a known card, lists its cards; a touch on a card shows it
  whole, and a touch beside it puts it away. A finger resting on any card shows
  it whole until the finger lifts or carries the card away. The turn's banner
  crosses the middle band, a combat step's lies under the opponent's strip and
  stands down while it would cover what a prompt asks, and a scry's pill beside
  its player's lands, past the end of their row; a coin is tossed just above the
  middle band. A prompt picked on the table is the desktop's: the button it puts
  forward stands in the player's strip where the turn button is, with the one
  that passes on beside it; what it asks is a pill on the middle band's line, as
  Arena writes it across the middle of the table, or at the nearest height clear
  of every card where the stack lies on that line, and over the strip while the
  table is shaded under cards the prompt holds up; its other buttons are stacked
  over the turn button. A touch on a card the prompt can use uses it, and one it
  has no use for shows the card whole; a card in your hand is read by a touch
  and played by carrying it out of the hand. The Revealed Cards lie in the
  opponent's strip beside their graveyard, at a pile's size with no pill, and a
  touch opens them as it opens a pile. The bug reporter freezes the whole page
  and saves both that frame and the region the player selects. On a phone, the
  reporter opens from the menu, or on any screen and at any moment of a game
  with a double tap of two fingers anywhere; two fingers landing together press
  nothing. In the reporter, a touch or a second two-finger double tap selects
  the whole screen, and a one-finger drag selects a region. The description
  stays above the keyboard, and a saved report offers Share and Done. Android's
  Back closes the open sheet or bug reporter and otherwise leaves a game in
  place. The phone keeps dark system chrome in either system appearance. The
  bottom actions clear the gesture bar, and the game buttons rise above the
  keyboard.
- **Time travel.** Time travel is a pick of the player's permanents with a time
  counter and the suspended cards they own, built from the multi-pick that
  proliferate uses: titled "Time travel" over "Choose permanents and suspended
  cards", with Submit and the number picked or Submit 0. Then "Choose One" asks
  of each one picked whether to put a time counter or remove one, on the two
  faces that such a choice has elsewhere, and no counter changes until the last
  answer.
- **Two locked doors, and a door an effect locks.** A Room with both doors
  locked shows a keyhole on each half. With mana for either door, a click on it
  opens two buttons over it, side by side, each with the name of its half. When
  an effect locks a door, the dimming and the keyhole fade in over about 0.3 s,
  with no light.
- **Two piles exiled face down.** Turning one of two face-down piles face up is
  asked with the pile chooser, under "Choose a pile to turn face up." The
  opponent then chooses a pile with the same chooser, one pile face down and one
  face up.
- **Uninstalling the desktop app.** The About footer opens a confirmation with
  Cancel first. It explains which files the platform removes before the player
  chooses Uninstall.
- **Untapping creatures as a cost.** The cost that untaps creatures asks for
  them on the battlefield the way a sacrifice is asked for, under "Untap two
  tapped creatures you control.", which names how many are left. Only tapped
  creatures light up. Submit counts the picks, and Cancel takes the activation
  back.
- **Vanishing and time counters.** The time counters of a permanent with
  vanishing are the counter badge, as fade counters are. The upkeep removal and
  the sacrifice when the last counter goes are the existing trigger and
  sacrifice motion. No recording shows vanishing.
- **Villainous choices.** The player facing a villainous choice sees “Choose
  One” over both printed alternatives. One press chooses an alternative, even if
  it is impossible. There is no default or Cancel. A player who faces the choice
  an additional time sees the same chooser again once the first alternative has
  been carried out. If the player must then choose a creature to sacrifice, the
  battlefield highlights the eligible creatures. The other seats see the
  resolving ability and who must answer. No recording shows a villainous choice.
- **Visiting Attractions and claiming a prize.** A roll to visit Attractions is
  announced as any six-sided die is, "Rolled 6 (d6)", with the result that
  counts once a die has been ignored, rerolled or changed. The Attractions it
  visits then light up together with the glow of a permanent that an effect
  picks out, for every player, and only then do their abilities go on the stack
  in the usual order. A roll that visits nothing shows the die alone. There is
  no button to visit. When an ability claims a prize, the banner "Prize" stands
  before the prize's own steps, which are shown as any effect's are: what it
  makes, the Attraction it sacrifices, and the Attraction it opens. Attractions
  with the same name whose printings are lit on different numbers do not share a
  pile.
- **Ways to cast with a keyword Arena's recordings do not show.** Disturb, More
  Than Meets the Eye, retrace, foretell, madness, multikicker, buyback, entwine,
  freerunning, prowl, offering and teamwork each open the way chooser ("Choose
  options." over the options, or "Choose One" where they are alternatives) with
  the option captioned "Cast With" and the keyword's name, in the shape Arena
  shows for bestow, emerge, bargain, blitz and casualty. A retrace cast asks
  "Discard a land card." as Arena does after Six. A teamwork cost is paid as
  crew's is, under "Tap any number of creatures you control with total power
  {count} or more." No recording shows a cast with these keywords chosen from
  the chooser.
- **Which permanent's offer a cast uses.** Where several permanents each let one
  spell a turn be cast for another cost, as two copies of One with the
  Multiverse do, and more than one is unused, the cast first asks "Choose which
  permanent to use." The permanents are highlighted on the battlefield, apart
  where they lay in one pile, and a click on one picks it. Undo takes the cast
  back. With one unused permanent nothing is asked.
- **Why a creature can't attack.** During Choose attackers, clicking or tapping
  a creature you control that cannot attack plays the refusal sound and opens
  the inspector with the reason under its face: "Tapped", "Summoning sickness",
  "Defender needs <subtype>" (reflecting text-changing effects), or "Can't
  attack".
- **Words: any number of permanents, and mana paid with exiled cards.** An
  attack trigger's picks among other creatures: "Sacrifice any number of
  {what}." Equipment attached together: "Attach any number of {what}." A counter
  removed from each permanent picked: "Remove a {kind} counter from any number
  of {what}." Cards or creatures given up as a spell is cast, for a lower cost
  or as its additional cost: "Exile any number of {what}.", with the cards in a
  tray, and "Tap any number of {what}.", both with Cancel. Each is ended by
  Submit and the number picked, Submit 0 included. Mana paid and cards exiled as
  one cost while an ability resolves: "Pay {cost} and exile {most:words} cards
  to transform {source}?", or "Pay {cost} and exile {most:words} cards?" where
  it transforms nothing, over "Pay" and "Decline".
- **Words: assigning damage as though unblocked.** Before combat damage, the
  controller of a blocked creature that may assign damage as though it were
  unblocked sees "Assign damage as though unblocked?" with "Take Action" and
  "Decline". Arena asks "Untap Xander's Lounge?" with "Take Action" and
  "Decline" (qF4GF-vfc8Y 1:06:28.5).
- **Words: blight and Power-up.** Power-up is not seen: its reduced cost shows
  through the existing cost display of activated abilities, as other cost
  reductions do. Blight is not seen: its creature pick is the existing
  single-creature pick under the title "Blight {count}", and a cost with a
  blight or a mana alternative asks the "Choose One" option list that Arena
  shows for Lion Sash's two halves, whose options are the alternatives' costs as
  Oracle text writes them.
- **Words: choosing a basic land type.** The color chooser shows a mana symbol
  beside each basic land type. Under "Choose Basic Land Type" it asks "Choose a
  basic land type." A land that asks as it enters is not on the stack, so the
  prompt holds it up over one row of tiles, as a choice of a card type after a
  look at a hand does. A tile shows the mana symbol over the land type. A narrow
  phone window puts the row on two lines.
- **Words: choosing a card type.** The color chooser shows an icon beside each
  card type. Under "Choose Card Type" it asks "Choose a card type."
- **Words: choosing a card type after a look at a hand.** When a permanent has
  its controller look at an opponent's hand and then choose a card type, the
  prompt holds the hand up as a pick from a library holds its cards up, with the
  card types in one row of tiles under it. A tile shows the type's icon over its
  name. A narrow phone window puts the row on two lines. The words are those of
  any choice of a card type.
- **Words: choosing a nonbasic land type.** Under “Choose Nonbasic Land Type”
  the prompt asks “Choose a nonbasic land type.” The searchable list includes
  every nonbasic land type, even those absent from the game. Back clears the
  filter. No type starts selected. Choose a row and press “Submit 1” to confirm
  it. Both players see the chosen type as the spell resolves.
- **Words: choosing among opponents.** With several opponents, the avatar
  chooser offers only opponents. It asks "Choose an opponent." With one opponent
  the choice is automatic.
- **Words: choosing colorless or a color.** A spell that gives protection from
  colorless or from the color of your choice asks "Choose colorless or a color"
  over the color chooser. Colorless is a sixth entry after the five colors, with
  the colorless mana symbol beside it.
- **Words: choosing what an entering Aura enchants.** When an Aura enters the
  battlefield without being cast, as one returning from exile does, its
  controller picks what it enchants on the table. The title names the Aura:
  "Choose what {source} enchants.", or "Choose what to enchant." where the
  player may not see its name. Arena's Ring asks "Choose a creature to be your
  Ring-bearer." and the player picks it on the table (vh8OpGnYC1U 35:12.0).
- **Words: dividing combat damage and changing a creature type.** Before combat
  damage, the controller of an attacking creature that may divide its damage
  among the defending player and their creatures sees "Divide combat damage?"
  with "Take Action" and "Decline", and then chooses each creature's share as in
  a combat with banding. A spell that replaces one creature type with another in
  a text asks "Choose Type to Replace" and then "Choose New Type", each with the
  list that "Choose Creature Type" shows.
- **Words: keeping permanents tapped.** The active player picks which
  highlighted permanents to keep tapped on the battlefield under "Keep
  permanents tapped." The button says "Submit" and the number picked. "Submit 0"
  untaps all of them. No player gets priority in the untap step. Arena picks
  permanents to untap from the battlefield under "Untap up to two lands.", with
  Submit and the number picked (gIhJjyoJ0_M 20:07.0, iRr-GeSF0lI 25:17.5).
- **Words: optional counters and spell copies.** A player who may put counters
  on the permanent whose ability asks is asked "Put {what} on it?", where {what}
  reads, for example, a +1/+1 counter. A player who may copy the spell that
  triggered the ability is asked "Copy that spell?". Both are answered Take
  Action or Decline. Arena asks "(Arcbound Ravager) Put +1/+1 counters on target
  creature?" with Decline and Take Action (fCpA9w_6hI0 3:40.5).
- **Words: optional damage to a permanent.** A player who may have a card deal
  damage to a permanent is asked "Have {source} deal {count} damage to {card}?"
  with "Take Action" and "Decline", as Requiem Monolith asks the controller of
  its target. Where the player may not see a name: "Deal {count} damage to that
  permanent?" Arena asks "Have Kraul Harpooner fight that creature?" with "Take
  Action" and "Decline" (kvVLJ_cS_KE 1:56.0).
- **Words: prompts the recordings lack.** Each is composed from the nearest
  prompt Arena shows. One other card to exile as a cost: "Exile another card."
  For a return-to-hand cost, "Return a permanent you control to its owner's
  hand.", "Return {what} you control to their owners' hands.", and "Return
  {most:words} permanents you control to their owners' hands." use the Island
  prompt's wording. The subtitle for several distinct modes: "{most} options
  remaining". A discard to hand size: "Discard {most} cards." A mulligan of more
  than one card: "Return {most} Cards". Manifest dread: "Manifest one of them."
  Looked-at cards put on top of or on the bottom of a library, where Arena says
  the cards go into your library whichever end they go to: "Put {most:words} of
  them on top of your library.", "Put {most:words} of them on the bottom of your
  library." A wish's choice from outside the game: "Choose a Card". A venture
  into a room that leads to more than one: "Choose a room", each option a room's
  name and text. Soulbond's pairing: "Pair with a creature?", answered by a
  creature or Decline. Champion's question: "Exile {what}?", answered by a
  permanent or Decline. A gift offered as kicker is, under the caption "Gift".
  The chapter a Saga with read ahead starts on, each option a chapter's text in
  the chooser a modal spell's modes use: "Read Ahead" over "Choose a starting
  chapter." Learn's actions, in the chooser a modal spell's modes use: "Learn"
  over "Lesson", "Discard, draw" and "Nothing". Prompts that entries of their
  own describe: "Choose which enters first.", "Choose the bottom card.", "Choose
  an effect to apply.", "Choose Companion", "Put cards on the bottom.", and
  "Over or Under?" answered "OVER" or "UNDER". Cards put back from a hand: "Put
  a card on top.", "Put {most:words} cards on top." A card with miracle, the
  first its owner drew this turn: "Reveal for miracle?", and the caption over
  its cast, "Miracle". The caption over a flashback cast: "Flashback". A process
  its player may repeat: "Repeat?", answered "Repeat" or "Stop". A fateseal:
  "Top of Library", answered "BOTTOM" or "TOP" as a scry's piles are named. A
  fateseal of several cards, in a scry's prompt: "Fateseal" over "Drag cards to
  put them on the top or bottom of their library." A card that goes on top or
  bottom with no asker to name: "Top or Bottom?". Looked-at cards sent to a
  graveyard or the battlefield: "Put {most:words} of them into your graveyard.",
  "Put {most:words} of them onto the battlefield." One card a filter names,
  looked at and sent somewhere Arena's recordings do not show: "Put {what} into
  your hand.", "Put {what} into your hand?", "Exile {what}.", "Put {what} on top
  of your library.", "Put {what} on the bottom of your library.", "Put {what} on
  top of your library?", "Put {what} on the bottom of your library?", "Put
  {what} into your graveyard.", "Put {what} into your graveyard?", "Put {what}
  onto the battlefield." A look at a graveyard that may return a card, where the
  filter has no words: "Return a card to your hand?" A card found in a library
  whose finder chooses where it goes: "Put {card} into your hand or graveyard?",
  answered "Hand" or "Graveyard". An optional move of a card: "Exile
  {card}{from}?", "Put {card} into {whose} hand{from}?", "Put {card} into
  {whose} graveyard{from}?", "Put {card} onto the battlefield{from}?", "Put
  {card} on top of {whose} library{from}?", "Put {card} on the bottom of {whose}
  library{from}?", "Move {card}{from}?". In these, {card} is "that card", or
  "the top card of your library" for a card in a library, {whose} is "your", or
  "its owner's" for another player's card, and {from} then says the same, or
  names exile or the stack with no owner. A cost of no mana: "Pay {0}." A
  companion: "Put {name} into your hand". Optional energy: "Pay {cost}." with
  "Pay {cost}" and "Decline". Mana and life paid together so that an effect does
  not happen, as a ward of both asks: "Pay {cost} and {count} life?" answered
  Auto Pay or Decline. Life paid so that an effect does not happen, as
  cumulative upkeep asks: the land's question with Decline for its no, "Pay
  {count} life?" answered "Pay {count} Life". Where the no puts the card the
  question is about on an end of its library, as Sylvan Library's does, the no
  says so as the land's "Enters Tapped" does: "Put on Top", "Put on Bottom". The
  opening choices: "Play or draw?", answered Play or Draw, and "Keep or
  mulligan?" over Arena's own buttons. Catalogs: "Choose Creature Type", "Choose
  Planeswalker Type", "Choose Word to Replace", "Choose New Word". A defeated
  Siege's offer to cast its back face: "Cast it transformed without paying its
  mana cost?". Convoke: "Tap creatures to Convoke". Improvise: "Tap artifacts to
  Improvise". An artifact sacrificed for its mana while improvising: "Sacrifice:
  Add {mana}.". An exile cost counted by card types: "Choose Cards" over "Card
  types {have}/{need}". A sacrifice whose filter has no name: "Sacrifice a
  permanent.", "Sacrifice {most} permanents.", and, where it may be declined,
  "Sacrifice a permanent?" Exploit's pick of at most one creature: "Sacrifice a
  creature?", and devour's picks: "Sacrifice any number of creatures",
  "Sacrifice any number of artifacts", "Sacrifice any number of permanents",
  each ended by Submit 0. A station cost that can tap a creature which stations
  with its toughness, as Tapestry Warden allows: "Tap a creature to add charge
  counters." What a declared creature is aimed at: "Choose attack target",
  "Choose what to block". Piles of a split: "Hand", "Exile", "Battlefield". The
  pass button's captions for where Arena shows none: "To Untap", "To Upkeep",
  "To Main 1", "To Main 2", "To Cleanup", "Nothing to play" under a halt "To
  Opponent's Turn" under the player's own End Turn, "To My Turn" under their own
  End Turn before an extra turn of theirs, and "Pass" over "To Opponent's Turn"
  before an opponent's extra turn. The own-target warning (exception 7) asks
  Arena's question less its end, "Do you want to target {name}?", and a spell
  picked on the stack reads "Target {name}", or the warning's question where it
  is the player's own. A number of counters to put on a permanent, as Esper
  Terra asks for a Saga: "Put {counter} counters on {name}.", with the energy
  payment's Less and More, and a Submit that says the number, "Submit 2". Only
  the opponent's manifest dread, fateseal and put-back are seen, and games begin
  with the first player chosen (pE4XSNi-nZc 28:43.5, pE4XSNi-nZc 34:55.0,
  pE4XSNi-nZc 27:18.0, 0VsYGs88NXA 16:58.0).
- **Words: prompts Vellum folds.** Where Arena asks before a choice, Vellum
  opens the choice (exception 3) and words it from both screens. One discard in
  place of several: "Discard {what} or {most:words} cards." A look that may take
  nothing is its sentence as a question, with "Decline": "Put {most:words} of
  them into your hand?", "Exile {most:words} of them?", "Put {most:words} of
  them on top of your library?", "Put {most:words} of them on the bottom of your
  library?", "Put {most:words} of them into your graveyard?", "Put {most:words}
  of them onto the battlefield?". The other way about, Arena opens a payment
  that may be declined and Vellum asks first: "Pay {cost}." is answered "Pay
  {cost}" or "Decline". A card offered to cast is cast by its button, "Cast".
  Arena asks Discard a basic land card? and then Discard two cards.; a look that
  may take nothing is headed Choose One over a question, with Submit and
  Decline; a payment that may be declined has Decline beside Auto Pay
  (UrGalw_f35w 21:13.5, 5UHzpVvUkfI 27:36.5, IHPV6yRaFlk 28:19.5, 0VsYGs88NXA
  56:48.5).
- **Words: recruit's discard.** No recording shows recruit, the instruction to
  draw a card, then discard a card, and create a Human Soldier if the discarded
  card is a nonland card. Its discard says what a nonland card gets, in the
  words Arena uses for connive's: "Discard a card. (If you discard a nonland
  card, create a 1/1 white Human Soldier creature token.)", with Submit 0 until
  a card is picked.
- **Words: ripple.** As the ability resolves, the player is asked "Reveal the
  top {most:words} cards?" with "Take Action" and "Decline", even when no
  revealed card could be cast, because the reveal also changes the order of the
  library. The revealed cards are shown to every player. Those with the spell's
  name are then offered one after another in the usual offer to cast a card, and
  the rest go to the bottom of the library through "Order Cards".
- **Words: what a card's text would say.** A cost that exiles what the player
  beholds asks "Behold {what} and exile it." Arena words many prompts from the
  text of the card that asks, which a prompt's record does not carry. A look, a
  search or an optional search whose cards a filter of the asking spell or
  ability chose names one of them as the card does, as Arena does: "Search for
  {what}.", "Search your library for {what}?" (a search for several says how
  many, "Search for {most:words} {what}." or, where it may find fewer, "Search
  for up to {most:words} {what}.", with the cards in the plural, and "Search for
  up to {most:words} {what} with different names." for cards that share no
  name), where {what} reads, for example, an artifact card with mana value 1 or
  less, or, with X announced, a green creature card with mana value 3 or less
  for a card whose filter says mana value X or less. A choice of what to copy
  whose source cannot be named says "Select object to copy.". Otherwise Vellum
  says what Arena says of any card, or the same sentence less the card's part:
  "Choose any target.", "Search for a card.", "Search for {most:words} cards.",
  "Search for up to {most:words} cards.", "Search your library?", "Exile a
  card.", "Exile {most:words} cards.", "Distribute damage.", "Distribute
  counters.", "Draw {count} cards?" for an optional draw of several, "Choose
  One" over a card chosen for an effect, and an optional effect under its
  asker's name ("{source}", or "Take Action?" with none). Braces are the table's
  holes. Arena names the card's own: Target a creature., Search for a basic land
  card., Exile a blue card., Draw a card? (0VsYGs88NXA 25:33.5, I3Te0m1bBFw
  36:34.0, TbrYIs2juCw 32:00.5, XYkigNjhINU 1:17:11.0, Qrd11-wXZrk 20:44.5).
- **Words: which permission plays a card from the graveyard or library.** When
  permanents that differ in what they say of the card, or in what else they
  could still be used for, each let the player play it from the graveyard, such
  as Lurrus of the Dream-Den and Serra Paragon, the player first picks one of
  them on the battlefield under "Play it with which permanent?". Where something
  else lets them play it too, as Crucible of Worlds lets them play a land, the
  button "Another Effect" uses that. The same question is asked as the player
  casts a spell from the top of their library, where permanents that differ in
  what they could still be used for each let them cast one spell that way each
  turn, such as Assemble the Players and The Fourth Doctor. Permanents that are
  alike ask nothing.
- **Your own batch of cards discarded at random.** Your cards fly face up from
  your hand to your graveyard at the same interval as the opponent's random
  discard.
- **Your own spell returned to hand.** It glides from the stack to the hand,
  turning as it goes. Only the opponent's spells are seen returned (by-e0l).

## Verbs

Every change on the table is shown by one of these, applied to a card, an
ability or a player by a step of the script the session sends
(`engine/crates/vellum_protocol/src/script`, K23). The list is closed: what
Arena does not show is composed from these. A verb's duration, delay, stagger
and curve, and each case's, are the values below. The session reads them to time
each step of the script (`vellum_protocol/src/script/timing.rs`). the client
plays that timing. `just client check` checks the motion in a recording, and
`data/arena-motion.json` holds Arena's measured instances (K27).

- **fly.** A card travels from where it is to its new place, and flashes as it
  lands on the battlefield, unless it is a land played from a hand: a land
  played, a spell cast, a permanent spell resolving, a draw, a discard, an aura
  onto its permanent. A discarded card its owner may cast from the graveyard
  rises face up to the middle of the table, pauses there, and drops to the end
  of its owner's hand row. One whose face changes turns over on the way, top
  over bottom and seen in depth: a spell begins to tip away as it clears the
  hand, is edge-on about two fifths of the way along, leaning a little off
  level, lies flat with its face up about a sixth of a second after it began to
  tip, and flies the rest of its way face up, a drawn card turns over as it
  leaves the library and flies face up, and one that lay the other way up the
  table never spins round besides. A card you draw flies from the library across
  the table to a place beside the stack, where one drawn alone is held up large
  to be read, sinking a little, and then drops into the right end of the hand;
  each of several drawn together sweeps past that place without stopping and
  comes down into the hand, which has made room for them all as the first left.
  A card that comes to a hand joins its right end, and keeps its place there.
  The cards that stay in a hand as one joins or leaves it move to their new
  places in about a sixth of a second, slowing into them, as the change happens:
  as a drawn card leaves the library, and as a card cast or played leaves the
  hand. A card that lands face down the other way up the table, as the
  opponent's draw does, leaves the way up it will lie. A spell cast leaves the
  straight line in a shallow arc that bows toward its controller's edge of the
  table. A permanent resolving, either player's, is thrown up off the stack: it
  is smaller in its first frame, rises up the screen at once, crosses most of
  the way to its place at that height, half way across after a quarter of its
  time, and then drops onto its place, shrinking as it comes down. The player's
  own land glides straight to its place. The opponent's land leaves its slot
  face up, leans as it swings down and right past their life badge, then levels
  out and glides back into the land row. Its shadow separates during the swing
  and fades as the card settles. A permanent waits on the stack until the flare
  of the mana that paid for it has gone, and then leaves. An airbent card is
  held where it lies while wind circles it, turns up whole, lifts up the screen,
  tilts, and swings down to the right end of its owner's hand fan, or shrinks
  onto the opponent's exile pile, with a white streak behind it. A played land
  glides from where it is released to its slot in about 0.3 s, gathering speed,
  and lands with no flash. The opponent's land leaves their hand face up, leans
  as it moves down and right, and reaches about two thirds of the table's width
  and three tenths of its height after a quarter second. It levels out, and
  glides left and up into its slot about 0.6 s after it left, with no flash. The
  opponent's spell leaves their hand as a card back and is face up when it
  reaches the stack, about 0.4 s; the player's own flies from where it is
  released in about 0.35 s. A resolving permanent, either player's, is the
  smaller battlefield card one frame after it leaves the stack, rises up the
  screen by about a fifth of the table's height within 0.1 s, crosses to above
  its slot at that height and drops onto it, about 0.5 s in all, and the slot
  flashes. A drawn card leaves the library at the lower left leaning a little,
  turns face up within about 0.2 s at the size it had there, flies right across
  the table to a place beside the stack growing as it comes, holds there about
  0.2 s and drops into the right end of the hand, about 1.1 s in all; three
  drawn by one spell leave a quarter second apart and fly the same way with no
  hold, about 0.7 s each. A discard drops to the graveyard at hand size in about
  0.2 s (UrGalw_f35w 16:14.8, UrGalw_f35w 16:35.37, UrGalw_f35w 16:46.1,
  pE4XSNi-nZc 20:13.2, AhTcvQ-lQQQ 23:51.50, UrGalw_f35w 16:46.3, UrGalw_f35w
  16:47.15, pE4XSNi-nZc 22:00.0, pE4XSNi-nZc 23:23.5, UrGalw_f35w 17:01.3,
  UrGalw_f35w 16:15.8, WQiYBv23buw 29:14.3, vPdoSA5H5xU 17:46.2, 3sEoP_s4DQE
  39:04.3, 5UHzpVvUkfI 1:01:50.3, UrGalw_f35w 17:01.03). Vellum: 475 ms, 326 ms
  apart, ease-out. Effects: settle as it ends (into the battlefield) (but not
  land played, opponent land played, attachment returns to row), mill as it
  begins (mill) (on the library), mill-end as it ends (mill) (on the library),
  stack-enter as it ends (own spell cast), stack-enter as it ends (opponent
  spell cast), stack-enter as it ends (exile to stack), airbend as it begins
  (airbent), airbend-trail as it begins (airbent), airbend-cast as it begins
  (airbent card cast), stack-enter as it ends (airbent card cast), settle as it
  ends (permanent resolves) (into the battlefield), stack-exit as it begins
  (permanent resolves), escape as it begins (escape), web as it begins
  (web-slinging return).
- **appear.** A card comes to be at its place with no flight: a token, the
  opening hand, a card a look put in the graveyard, a permanent put into a
  library. Its row makes room in its delay, so it shows at a place already open.
  A permanent's own copies enter differently ("Squad payments and copies"). A
  token appears whole with a short glow, a batch as one group. The opening hand
  and a mulligan's new hand are there at once. A permanent put into a library is
  on the library face up within a frame, with nothing left where it was, and
  slips in 70 to 130 ms later (UrGalw_f35w 17:38.4, WQiYBv23buw 23:57.0,
  UrGalw_f35w 15:48, 0VsYGs88NXA 54:16.6, iRr-GeSF0lI 21:23.9, TbrYIs2juCw
  1:09:04.55, jD7VqaT8VC8 23:05.50). Vellum: 66 ms, 135 ms after its cause, 33
  ms apart, in place. Effects: glow as it begins (token), storm-pulse as it
  begins (spell copy).
- **vanish.** A card or an ability goes from where it is with no flight, and a
  card is at its new place as it is gone: destroyed, exiled, sacrificed,
  countered, returned to a hand (except for beam me up, sneak or web-slinging
  costs), or done resolving. Its step is its going alone; what it left room for
  closes up after, as one move even where the going is a cut, and where nothing
  does the next thing follows at once. A permanent that a resolving spell or
  ability targets and destroys is first struck by a bolt in that spell's colors,
  which flashes as it leaves the spell, flies to the permanent on a low arc with
  a trail of sparks, and flashes on it as it lands; the permanent then goes as a
  destroyed one does. A sweep dissolves the affected permanents in place
  together. In a run of more than two abilities resolving one after another,
  with no spell cast and no new step of the turn between them, every step after
  the second resolution plays faster, a quarter again faster with each
  resolution up to twice the usual pace (`chain`). An airbent token is held in
  the wind as a card is, lifts, and fades out in the air. A destroyed permanent
  falls to ash in about 1 s, an exiled one becomes a vortex, a sacrificed one
  flashes, and a returned one glows and is gone; none flies to a pile or a hand.
  A countered spell crumbles on the stack. A resolved instant darkens and
  dissolves there, or shrinks into its graveyard. A finished ability is gone
  between two frames. A spell that targets and destroys a permanent first fires
  a bolt in its colors from the stack: a flash on the spell, about 0.28 s of
  flight, and a white flash with sparks and licks of light on the permanent,
  which then breaks up. Wrath of the Skies clears the affected cards together
  after the energy payment. In a long run of resolutions the later ones go
  quicker: a lone Glaring Fleshraker trigger takes about 2 s from the stack to
  its damage, and each of ten storm copies of Tendrils of Agony in a row about
  1.2 to 1.5 s (RwKoGGUmw2k 27:36.4, IEXcjBn3BXk 22:25.4, 5UHzpVvUkfI 26:06.7,
  UrGalw_f35w 19:28.5, 3sEoP_s4DQE 24:49.4, I3Te0m1bBFw 39:50.0, WQiYBv23buw
  29:15.67, pE4XSNi-nZc 22:01.3, IHPV6yRaFlk 39:46.9, TbrYIs2juCw 20:07.67,
  Ho50lkx10Zc 40:50.3, FHDdnadkX70 12:00.0, 3SEgIYXJgdQ 18:25.0, \_R14oAqrau4
  4:32.0). Vellum: 395 ms, 260 ms after its cause, in place. Effects: dissolve
  as it begins (but not mulligan), dissolve as it begins (countered), death as
  it begins (countered), dissolve as it begins (destroyed), death as it begins
  (destroyed), dissolve as it begins (sacrificed), death as it begins
  (sacrificed), dim as it begins (resolved instant or sorcery), blanch as it
  begins (exiled), warp as it begins (warped), airbend as it begins (airbent),
  web as it begins (web-slinging token), glow as it begins (bounced), bounce as
  it begins (bounced), stack-exit as it begins (countered), stack-exit as it
  begins (resolved instant or sorcery), crew as it begins (crew resolves),
  water-wave as it begins (waterbend resolves), bolt-birth as it begins
  (destroyed by spell) (on the spell or ability it comes from), bolt-hit as its
  bolt lands (destroyed by spell) (in the colors of the spell or ability it
  comes from), dissolve as its bolt lands (destroyed by spell), death as its
  bolt lands (destroyed by spell).
- **emerge.** An ability lifts out of its source and goes on the stack: a small
  copy appears in the middle of its source and travels all but straight to the
  stack, sagging a little toward the middle of the table, and grows as it goes.
  The source stays as it is. A triggered ability shoots a beam of light toward
  the middle of the table about 0.1 s after it comes to rest, and the line to
  its source appears whole once the beam has gone. A small copy of the card
  appears in the middle of the source, about a quarter of its size on the stack,
  and travels to the stack, growing evenly with the way it has come, in 0.25 to
  0.35 s; an activated ability does the same. Filmed whole, the way is all but
  straight: it sags at most 0.025 of its length, toward the middle of the table,
  from either seat. A triggered ability flares white at the stack about 0.1 s
  after it comes to rest, for about 0.27 s, while gold sparks hang along the way
  it came. Two triggers of one event leave 0.3 s apart. A dies trigger leaves
  before its source breaks up (IEXcjBn3BXk 20:39.3, 5UHzpVvUkfI 19:48.5,
  5UHzpVvUkfI 19:58.25, krskVfn2v5Q 46:07.2, WQiYBv23buw 49:08.0, I3Te0m1bBFw
  26:56.75, 0VsYGs88NXA 19:39.5, 2VW6ZzmS8U4 32:15.3). Vellum: 300 ms, 190 ms
  after its cause, 300 ms apart, ease-in. Effects: beam as it ends (triggered
  ability) 100 ms later, station-unfold as it begins (station activated).
- **flip.** A card turns over where it lies: a double-faced card transforms, a
  face-down permanent turns face up (not seen: built as "A card turning face up"
  says). A transforming card is covered by an effect (a lava slab, a cocoon) for
  about 1.1 s and shows its new face as the effect clears; it neither turns nor
  grows (WCknTZNbraE 35:49.2, WCknTZNbraE 1:23:36.8, UrGalw_f35w 49:06.5).
  Vellum: 1130 ms, in place. Effects: cover as it begins.
- **tap.** A permanent turns a quarter as it taps or untaps, its whole card
  about its own middle where it lies. Its row then closes up or makes room, the
  tapped apart from the untapped. Arena tilts a tapped permanent's art crop 7 to
  8 degrees in about 0.2 s and dims it; an untap restores it in about 0.1 s
  (IEXcjBn3BXk 19:35.3, UrGalw_f35w 19:49.1, 0VsYGs88NXA 31:13.15). Exempt:
  exception 2.
- **strike.** A creature rears back, grows a little toward the eye and leans
  toward the side of what it deals combat damage to, hangs there a moment, then
  dashes onto it; what it strikes flashes and the whole table shakes as the blow
  lands; it stays on it a moment and drifts back, fast at first and slowing,
  leaning less as it goes. How it lunges depends on its power: a creature of 1
  or less barely rears and swoops on in a third of a second, one of 2 or 3 rears
  a little and dashes in 0.4 s, one of 4 to 7 rears about half a card, hangs and
  slams in half a second and drifts back over about 1.7 s, and one of 8 or more
  winds up and drifts back slower still. A player's life total changes on that
  blow. Two creatures that strike each other meet half way, at one time, in the
  attacker's band. A strike that would pass over a creature of an earlier strike
  still on its way out or back waits until that one is home. On something much
  smaller than itself it lands whole, shrinking as it goes. Each attacker rears
  back about half a card and leans about 15 degrees in about 0.1 s, hangs there
  about 0.3 s, dashes onto the player's avatar or its blocker in about 0.07 s,
  the table shakes for about 0.17 s, and it stays a moment and drifts back, 1.2
  to 1.4 s in all. A blocked attacker strikes about 0.4 s before an unblocked
  one. First strike is a strike of its own, seconds earlier. Arena picks the
  attack spline and its return by the attacker's power, in bands of 1 or less, 2
  to 3, 4 to 7 and 8 or more (ALT_Combat Spline and SplineReturn): the lunge
  takes 0.33, 0.4, 0.5 and 0.67 s and the return 0.67, 0.8, 1.67 and 2 s, and a
  creature of 4 or more rears back and rises about four times as far as one of 1
  and hangs before it slams (IEXcjBn3BXk 22:24.9, IEXcjBn3BXk 22:25.4,
  IEXcjBn3BXk 25:55.6, IEXcjBn3BXk 35:35.5, sMpAJ0HKDdg 54:54.0, sMpAJ0HKDdg
  54:57.5). Vellum: 285 ms apart, 1130 ms at power 1 or less, 1330 ms at power 2
  to 3, 2297 ms at power 4 to 7, 2797 ms at power 8 or more. Effects: impact as
  its blow lands (on what it strikes), shake as its blow lands (on what it
  strikes), trail as it dashes (on what it leaves).
- **streak.** A streak of light leaves one thing and lands on another, which
  flashes: mana from its source into the spell or ability it pays for, and
  damage from a spell or ability to what it hits. It rises out of its source's
  row toward the middle of the table on a low arc, a bright head with a tail
  behind it, a hot core down its middle and sparks shed behind its head,
  gathering as it leaves and quickening all the way, and its tail is drawn in as
  it lands. Energy streaks between the stack and the player counter badge in the
  direction of the transfer. Mana leaves as its source begins to turn, several
  into one spell together, and has left the row before the row closes up; the
  mana of a pile of lands fans out to either side. A source with no place left
  on the table sends none: what its mana pays for only flashes. Each tapped land
  sends one streak of its color to the spell on the stack in about 0.3 s. A burn
  spell or ability glows, and a streak of fire crosses to its target in about
  0.25 s, with a burst where it lands; the spell leaves after (TbrYIs2juCw
  33:32.45, 3sEoP_s4DQE 45:30.85, pE4XSNi-nZc 22:00.6, IEXcjBn3BXk 20:40.88,
  IEXcjBn3BXk 38:36.7, I3Te0m1bBFw 31:37.8). Vellum: 250 ms, 100 ms after its
  cause, ease-in. Effects: energy as it ends (energy) (on what it strikes),
  mana-birth as it begins (mana) (on what it leaves), mana-hit as it ends (mana)
  (on what it strikes), glow as it begins (damage) (on what it leaves), impact
  as it ends (damage) (on what it strikes), bolt-birth as it begins
  (firebending) (on what it leaves), fire-burst as it ends (firebending) (on
  what it strikes), fire-ring as it ends (firebending) (on the spell or ability
  it comes from).
- **count.** A number changes and shows that it did: a life total, a permanent
  or player counter, a power and toughness, a mana pool. A life total jumps to
  its new value in a burst of about 0.4 s; a loss's red number drifts down from
  the opponent's avatar, and a gain's green one rises for about 0.5 s. A
  counter's badge settles onto its permanent after a flash. A planeswalker's
  loyalty changes about a second after its ability reaches the stack
  (IEXcjBn3BXk 22:25.7, IEXcjBn3BXk 25:55.6, sMpAJ0HKDdg 54:54.5, 0VsYGs88NXA
  31:13.25, 5UHzpVvUkfI 19:59.25). Vellum: 400 ms, 125 ms after its cause,
  ease-out. Effects: pulse as it begins (but not life loss, life gain, amass,
  earthbend, earthbent land rises, counter add, counter add negative, counter
  remove, shield counter add, shield counter remove, creature row changes, stats
  change), pt-plump as it begins (stats change), counter-add as it begins
  (counter add), station-fill as it begins (station), amass as it begins
  (amass), earthbend as it begins (earthbend), counter-add as it begins
  (earthbend), earthbend-settle as it begins (earthbent land rises),
  counter-add-neg as it begins (counter add negative), counter-remove as it
  begins (counter remove), shield-add as it begins (shield counter add),
  shield-remove as it begins (shield counter remove), pulse as it begins
  (loyalty up), loyalty-up as it begins (loyalty up), pulse as it begins
  (loyalty down), loyalty-down as it begins (loyalty down), loss as it begins
  (life loss), gain as it begins (life gain).
- **set.** A step of the turn begins, a library is shuffled, or a permanent's
  record changes. A blocker assigned to a different attacker slides along its
  row with the other blockers whose assignments change, and the lines follow
  their new assignments. Nothing animates as a step begins; a library that is
  shuffled releases a dark puff of dust over the pile for about 0.7 s
  (IEXcjBn3BXk 19:36.5, IEXcjBn3BXk 28:10.5, XQi0k3X_Zu0 17:14.0, 3SEgIYXJgdQ
  15:34.0, TbrYIs2juCw 1:01:49.0). Vellum: 25 ms, in place. Effects: shuffle as
  it begins (library shuffled) (on the library).
- **showcase.** A card an effect reveals is held up for both players to read:
  its face joins the "Revealed Cards" pile at the top left, growing into its
  place there, and the card itself lies where it was. The face it holds up is on
  screen beside its card: the duplicate audit allows it. Revealed cards gather
  under a "Revealed Cards" pill at the top left, each growing into place in
  about 0.2 s. A click on the pile opens a browser of them under the same words,
  with a Done button, and the pile stays afterward until the cross on its pill
  puts it away (I3Te0m1bBFw 22:08.5, I3Te0m1bBFw 22:09.3, I3Te0m1bBFw 29:42.9,
  I3Te0m1bBFw 29:46.5). Vellum: 200 ms, ease-out.
- **dwell.** Nothing moves while something is read: the opponent's spell or
  ability, before it resolves unanswered, and the table as the game ends, before
  the result covers it, with the spell or ability that ended the game still on
  the stack and the loser's orb going dark. The opponent's spell sits on the
  stack for 0.7 to 1.9 s before it resolves. After the play that ends a game the
  table stays in view about 3 s, the loser's avatar bursting for the first half
  of it, before the result covers it (pE4XSNi-nZc 22:00.4, pE4XSNi-nZc 23:22.5,
  IEXcjBn3BXk 38:37.0). Vellum: 800 ms, in place. Effects: defeat as it begins
  (game's end), defeat-library as it begins (game's end).
- **announce.** A notice passes over the table: the turn banner, the pill that
  says what a scry did, the pill beside a library that names the end of it the
  opponent chose for a card, a coin tossed. Play goes on under the banner and
  the pill, which are drawn over the cards in flight and fade in, stand and fade
  out, the banner sinking toward its player as it goes. A coin is waited for,
  and has the table to itself: it is thrown only once the turn's banner has
  gone, mid-table, rises a diameter and a half turning fast, falls back to the
  same spot, and flares as it lands. Only then does a banner in its place say
  who won, or "You flipped heads" for a flip that nobody wins or loses, with
  "for" and the name of the permanent when an ability flips a coin for each of
  several. The banner stands for the rest of its step. When one ability flips
  one coin after another, each flip is shown whole before the next begins, and
  from the third flip each plays a quarter again faster than the one before, up
  to twice the usual pace (`chain`). A d20 is waited for too: it is thrown from
  its roller's life total, turning, lands beside the ability on the stack level
  with that player's creatures, shows its number large over it, and then lies
  still with the number on its front face until its step ends. "Your Turn" or
  "Opponent's Turn" glows at the centre for about a second while cards move
  under it. A pill above an avatar reads "Scry: 1 top, 1 bottom." for about 3 s.
  A coin a card flips is tossed mid-table and lands in about 1.2 s. A d20 is
  thrown from its roller's edge of the table and lands left of the ability on
  the stack, level with that player's creatures, in about 0.33 s. Its number
  stands large over it for about 0.5 s and it then lies still, gone about 1.9 s
  after it was thrown (IEXcjBn3BXk 19:35.7, WCknTZNbraE 16:39.7, 0VsYGs88NXA
  41:27.3, IHPV6yRaFlk 52:54.6, SN9QFe2kM4Y 14:52.7, WCknTZNbraE 16:42.0,
  QijTBGmUyTY 31:25.1, QijTBGmUyTY 47:46.2). Vellum: 1200 ms, 116 ms after its
  cause, in place.
- **point.** An arrow or line between two things, from the step that begins it
  to the step that ends it: to a target, from an ability to its source, from an
  attacker to the planeswalker it attacks, from a blocker to its attacker. An
  attacker at a player has no line, only its wedge. The wedge has a lit glow
  along the top edge of its card, brightest at the middle and fading toward the
  corners, with plasma scrolling along it. A blocker has a flat golden crescent
  floating a little past the edge of its card that faces its attacker, about a
  ninth wider than the card: a thin bright crest along its top, and under it
  gold smoke that is thickest in the middle, tapers to points at both ends and
  curls slowly sideways. Baseline draws the crescent as one flat gold sprite.
  Each is drawn as light, a ribbon with a hot core. An arrow at a target is a
  bowed arc, a thread at its spell that swells to a spear head, whole in the
  frame it begins once its spell or ability has landed on the stack, which lands
  with a flash and sparks and has light run along it toward its target while it
  stands. It comes onto a card from the open table in front of it, never along
  its row, and its head lies on the card's face; at a player it goes over the
  top onto their life total; between two things that all but touch it goes round
  their side. One at the stack item its own lies over leaves the side of its own
  item and comes round into the end of the other's strip, its head on the table
  beside the stack, pointing at that item's name. The line to a source has no
  head and appears whole in a frame, about 0.45 s after its ability leaves its
  source: it leaves the bottom of the source as a hairline, hangs low over the
  table, where it is widest, and comes up toward the bottom of its ability,
  fading out before it reaches it, from either seat. It hangs to about 0.9 of
  the table's height between ends far apart across it, and only a little below
  the lower end between ends close together across it, about a third as far
  below it as they lie apart (by-olby); to a source that lies right under its
  ability it goes down from the bottom of the ability into the top of the
  source, and to one above it whose hanging line would cross the ability (a
  planeswalker on the opponent's row over the stack) it goes up from the top of
  the ability into the bottom of the source, never over the ability's face
  (by-52mf); a phone's arcs across between them. A line of combat is a straight
  beam that narrows to a dart, from the middle of its creature to the middle of
  what it points at, over both. Each is one line for as long as it lasts, drawn
  every moment from where its two ends are, and each is cut whole in a frame as
  the step that ends it ends, never drained away from its tail, which left a
  stub of arrow on its target (by-2e5a), which waits until it has stood whole
  for its end's delay, so that one whose spell resolves at once is still read,
  and which what follows waits for, so that neither end moves under it. An
  ability and the line to its source stay a moment after what the ability did,
  and go in one tick. Every arrow and line is over everything at rest and under
  what flies. A browser with no WebGL draws each as a path instead. In the
  Enhanced tier a target arrow's body is layered as Arena's intention-line
  material is: a noise layer and a finer one drifting slowly at different speeds
  and directions along the line, over a static core, and its spear head is
  crowned with a slowly turning sunburst of thin rays at the tip. Attack, block
  and source lines have no sunburst. A cyan arc runs from a spell or ability to
  its target until it resolves. A thin line joins an ability to its source from
  the frame it lifts. A thin gold line runs from a blocker to its attacker until
  combat damage is done. An attacker has no line to the player, only its
  chevron, with a lit glow along the card's top edge. A blocker has a flat gold
  crescent floating just past its card on the attacker's side, a bright crest
  over curling gold smoke, a little wider than the card (UrGalw_f35w 20:55.8,
  I3Te0m1bBFw 31:35.05, bJQDi6NIrZA 55:08.5, IEXcjBn3BXk 20:39.3, IEXcjBn3BXk
  22:21.5, sMpAJ0HKDdg 54:50, IEXcjBn3BXk 25:52.5, UrGalw_f35w 19:13,
  UrGalw_f35w 19:16.5). Vellum: 66 ms, 0 ms after its cause, in place.
- **mark.** A mark from the list below on a card, an ability or a player, from
  the step that begins it to the step that ends it. The light of what may be
  picked comes up over a moment, on all of it at once. Every other mark is there
  in the tick its step begins, so that one which takes another's place on a card
  swaps with it, and each is gone as the step that ends it begins. Vellum: 0 ms,
  0 ms after its cause, 0 ms apart, in place.
- **lift.** Cards the opponent is handling come away from their pile, face down,
  from the step that begins the look to the step that ends it. Cards the
  player's own prompt holds up come away from where they lie into its tray, face
  up, as the prompt opens; lie as each click sorts them; and go back to where
  the table has them as the first steps of what the answer did begin. Cards the
  opponent scries come off their library face down at its size and lie beside it
  (IHPV6yRaFlk 52:54.6, qF4GF-vfc8Y 52:59.9). Vellum: 433 ms, 500 ms apart,
  ease-out.
- **affect.** A script identifies a permanent chosen or modified by a resolving
  spell or ability and gives the cue a helpful or harmful tone. Vellum: 0 ms, in
  place. Effects: choice-helpful as it begins (helpful), choice-harmful as it
  begins (harmful), cycle as it begins (cycling) (on the library).
- **throw.** A thrown card is shown to every player who did not throw it by
  hand. The mat of permanents it was thrown at fades in over the dimmed table,
  as its thrower saw it, with the card held above it where it was released.
  After half a second the card flies, turning over, comes to rest, and an
  outline shows each permanent it touched for 0.7 s. The mat then fades out and
  what the throw did follows. On the screen of the player who threw the card,
  who has just watched it land, the step takes no time. Vellum: 2000 ms, in
  place.

## Effects

An effect is light or a change of surface on one card or one player's life
total, begun by a step of a verb as it starts, as it ends or as its blow lands
and played on the client's script clock. Effects leave card placement and script
timing alone. The list is closed. Each effect has one look defined under
`data/client/effects/`, and a verb names the effects its steps begin. A mark
says what a player may do; an effect says what just happened, and is gone.

- **glow.** A halo of warm light around a card, bright at once, that spreads and
  fades: the card is new here, is leaving whole, or sends a streak. On the
  stack, where the spell that acts on a card lies over it, the light is a rim
  inside the card's own frame. Drawn under its card. Vellum: 300 ms, ease-out.
- **settle.** A permanent that lands flashes warm yellow-white with starburst
  rays (`MAT_CollisionFlash`), spreads a soft warm dust cloud and a wispy
  shockwave ring outward from under the card, and casts a dark ground shadow
  beneath it, scaled up for higher mana values (small up to 3, medium 4–5, large
  6+ with scrolling cloud and polar-distorted shockwave); flying creatures add
  wind-swirl wisps, and mythic rares add a wide soft glow, sharp starburst
  diamond flare, smoldering edge residue, and dual expanding rings tinted by
  `subject_colors` (`VFX_ETB_Mythic_Tier2_LUT`, `AhTcvQ-lQQQ` 29:13.5,
  `UrGalw_f35w` 17:34). Drawn over its card. Vellum: 470 ms, linear.
- **death.** Over a card that dissolves because it is destroyed, sacrificed or
  countered, for as long as its step: a white-hot flash with rays of energy is
  up at once and gone by about 0.25 s, two shockwave rings leave its outline,
  seven wisps in the card's colors curl round it over a dark blue-black flicker,
  and as it breaks up its edge burns with a char band and a hot rim in its
  colors while smoke, dark flakes and embers fly off it. In Baseline, a white
  flash, a burst and a ring in the card's colors. Drawn over its card. A
  destroyed card flashes white with rays, darkens and burns away in about 0.7 s
  along a noisy edge that glows as it eats in, while wisps in its colors curl
  round it and smoke, dark flakes and embers fly off (VFX_Death_Card_Remastered)
  (6aai5sMxV1o 17:24.0). Vellum: linear.
- **dissolve.** A card darkens, holds dark, and then breaks up along a stippled
  edge from the top down, for as long as its step: it is destroyed, countered or
  sacrificed. Drawn over its card. Vellum: linear.
- **dim.** A card darkens whole and fades where it lies, for as long as its
  step: a spell that has resolved is done. Drawn over its card. Vellum: linear.
- **blanch.** A card going to exile fades amid blue motes and pale wisps around
  a spinning blue-black wave, ending in a small ring and flash where it
  disappears (Arena 0VsYGs88NXA 19:45.3). Drawn over its card. Vellum: linear.
- **warp.** A warped permanent exiled by its end-step trigger opens a horizontal
  magenta-purple tear with jagged lightning cracks across the card and a dark
  cosmic vortex in the center, then pinches into a glowing horizontal slit and
  snaps shut in a white-violet flash over 1.0 s. Baseline uses a purple ring and
  white-violet burst. Drawn over its card. At the end step, a horizontal
  purple-magenta rift with jagged lightning cracks tears open across Quantum
  Riddler as a dark vortex pulls it inward, then collapses into a bright
  white-violet horizontal flash in about one second (EyXrltZ1IBE 5:48.83).
  Vellum: linear.
- **airbend.** Thin pale rings of wind race round an airbent card where it lies
  for about half a second, over faint mist, then close to one bright circle at
  its edge as it leaves the table. Baseline and reduced motion show no rings.
  Drawn over its card. White rings of wind on wide tilted ellipses sweep round
  the permanent and close to a bright circle in about 0.4 s, and the whole card
  then appears in its place and lifts (VD56jU2JIbo 9:13.1, VD56jU2JIbo 9:38.0).
  Vellum: 560 ms, linear.
- **airbend-trail.** A white streak follows an airbent card from the table to
  its owner's hand fan or exile pile. Baseline and reduced motion show the
  flight without it. Drawn over its card. A white ribbon of wind follows the
  card's path across the table, a moment behind it (VD56jU2JIbo 9:14.1,
  VD56jU2JIbo 9:38.8). Vellum: 1400 ms, linear.
- **airbend-cast.** The same wind in a short burst round an airbent card as it
  leaves its owner's hand fan or exile pile to be cast. Baseline and reduced
  motion show no rings. Drawn over its card. White wind bursts from the card as
  it leaves the hand for the stack (VD56jU2JIbo 9:39.2). Vellum: 320 ms, linear.
- **web.** A white web is thrown over a creature returned to its owner's hand
  for a web-slinging cost, under a puff of white that clears at once. It stays
  where the creature was while the card flies away, and its threads come apart
  as it ends. Baseline has the orange burst and ring of any other return to a
  hand. Drawn over its card. A web about twice as wide as the creature appears
  around its middle within a few frames, with pale shafts of light, and fades
  about 0.9 s later (VXnx3DA7NkQ 30:01.53). Vellum: 950 ms, linear.
- **cover.** A dark cover lights up along warm cracks as a card changes faces.
  An orange border flares, a blue-violet ring expands, and sparks scatter as the
  cover clears. Baseline uses a light veil, a warm burst, and a violet ring.
  Drawn over its card. A dark red, cracked cover brightens to orange over
  Concealing Curtains and clears to reveal Revealing Eye in about one second
  (WCknTZNbraE 35:49.2). Vellum: linear.
- **impact.** Where a creature's blow or a streak of damage lands, on a card or
  a player's life total, a flash that is bigger the more damage it deals, gone
  in about a second. With no damage, a pale warm glow, faint shock rings and a
  few chips. With 1 to 5 damage, an orange glow about one and a half card widths
  across, a white-hot core with short rays for about 0.15 s, two gold shock
  rings and a blue soft ring that run out in about 0.25 s, and chips thrown
  outward. With 6 or more, a deeper glow, a brighter core, wider orange rings, a
  violet soft ring, an orange dome glow, four red-orange streaks of light and
  drifting embers. In Baseline, a glow, a ring and a white-hot burst with rays,
  each larger as the damage rises. Drawn over its card. Where a blow lands, a
  white-hot flash with rays and a blue-violet ring flashes over the card, about
  one and a half card widths across, gone in about 0.3 s, with chips thrown out.
  Arena picks a no, low or high damage hit from the attacker's power (0 or less,
  1 to 5, 6 or more) (IEXcjBn3BXk 22:25.4). Vellum: 1000 ms, linear.
- **shake.** The whole table jolts side to side and a little up and down, twice,
  each swing smaller than the last, as a creature's blow lands. The cards in
  both hands jolt too, each on its own: at once each card moves a little away
  from the middle of its hand, drops toward the window's edge, more at the
  middle of the fan, and tilts a few degrees away from the middle, then slides
  straight back as the shake ends. Seen in Arena recording 2VW6ZzmS8U4 at about
  33:48.8. The same in Baseline and Enhanced. Drawn over its card. Vellum: 170
  ms, linear.
- **trail.** A streak of energy behind a creature as it dashes at what it
  strikes: a wide amber glow, a paler gold streak inside it and a thin white-hot
  core inside that, widest at the card and thinning behind it, trailing about as
  far as the card goes in a few frames, gone as the blow lands. Seen in Arena
  recording UrGalw_f35w at about 22:55.5. In both Baseline and Enhanced, built
  from three streaks. Drawn over its card. Vellum: 150 ms, linear.
- **flash.** A flare of white light with rays over a spell or ability as the
  mana that pays for it lands, brightest at once, that spreads to about twice
  the card's width and is gone. Drawn over its card. Vellum: 330 ms, linear.
- **mana-birth.** As mana leaves a tapped land or other source, light in the
  mana's color swirls round a hot white point over it, with a dark glow under
  it, a thin ring that runs outward and white sparks thrown out from the middle,
  and is gone in about 0.6 s. A land of two colors glows in the color of the
  mana it gives. In Baseline, a glow in the mana's color with a white middle and
  a ring that spreads. Drawn over its card. Each tapped land bursts into a swirl
  of its mana's color round the tap symbol, with sparks and a dark under-glow,
  as its streak rises out of it (3sEoP_s4DQE 45:30.85, TbrYIs2juCw 33:32.45).
  Vellum: 600 ms, linear.
- **energy.** Energy leaves a spell or ability on a curved streak and flashes at
  the player's badge as it lands. A payment reverses the direction. The streak
  and flash use the blue palette for both players. Enhanced draws a procedural
  head at the front of the streak and a procedural flash. Baseline uses the
  streak, sparks and a soft flash. Drawn over its card. An electric blue streak
  curls between the stack and a seat's lightning badge. It starts with a bright
  point and scatters sparks in a flash at the destination (g_Oit-lEcs4 12:28.5,
  2VW6ZzmS8U4 28:49.2, bJQDi6NIrZA 20:46.5). Vellum: 320 ms, linear.
- **mana-hit.** As mana lands on the spell or ability it pays for, a white
  four-point flare with long side rays flashes over it, light and wisps in the
  mana's color spread across it, and sparks of that color scatter outward, all
  gone in about 0.45 s. In Baseline, a white flare with rays and a glow in the
  mana's color. Drawn over its card. Where a land's streak meets the spell on
  the stack, a white star flare with side rays flashes and colored glints
  scatter over the card (3sEoP_s4DQE 45:31.2, TbrYIs2juCw 33:32.85). Vellum: 450
  ms, linear.
- **fire-burst.** As firebending's fire lands in the mana pool, a white-hot
  flash in a red glow breaks over the symbol, flames curl round it and embers
  scatter, all gone in about 0.6 s. In Baseline, a red glow with a pale middle.
  Drawn over its card. The fireball flashes beside the portrait, flames curl
  round the mana symbol and embers scatter upward (Z7v8MeRXmR0 9:27.3,
  Z7v8MeRXmR0 10:44.2). Vellum: 600 ms, linear.
- **fire-ring.** As a firebending ability resolves, flames flare outward from
  the edges of its plate on the stack, thin to a burning rim and go out in about
  0.9 s. In Baseline, an orange ring that spreads and fades. Drawn over its
  card. Large flames burst from the edges of the plate as the ability resolves,
  then small flames cling to its rim and go out (Z7v8MeRXmR0 9:27.33,
  Z7v8MeRXmR0 10:44.5). Vellum: 900 ms, linear.
- **stack-enter.** As a spell lands on the stack, a gold flash fills the card's
  own outline, brightest at once and gone by the half, with soft smoke round it,
  10 gold sparks thrown outward from its edge, a few flecks of dark debris and a
  white glitter that builds over the card, all gone in about 0.9 s. In Baseline,
  a gold flare that spreads and fades. Drawn over its card. A card arriving on
  the stack flashes gold in its own outline for about 0.4 s with soft smoke,
  gold sparks, dark debris and white glitter (vfx_stack_flare_enter)
  (TbrYIs2juCw 19:11.5, 0VsYGs88NXA 19:44.5). Vellum: 900 ms, linear.
- **stack-exit.** As a card leaves the stack, a smaller puff of smoke over it, 5
  wisps that curl away from the middle, a ghost outline of the card that thins
  away and a few pale spores that drift up, all gone in about 0.7 s. In
  Baseline, a pale halo that spreads and fades. Drawn over its card. A card
  leaving the stack puffs into smoke with wisps, a ghost outline and spores
  (vfx_stack_flare_exit) (TbrYIs2juCw 19:11.5, 0VsYGs88NXA 19:44.5). Vellum: 700
  ms, linear.
- **bounce.** As a permanent is returned to its owner's hand, a wide horizontal
  lens flare is up at once and gone by the half, with a few soft bokeh discs,
  two rings of fire-colored waves with radial spokes spreading from the card,
  wispy lines that rise as it lifts away, warm motes and a thin fog, all gone in
  about 1.2 s. In Baseline, an orange burst and ring. Drawn over its card. A
  permanent returned to its owner's hand pops with bokeh, a lens flare, motes
  and a ring of fire-like waves as it lifts away for about 1 to 3 s
  (vfx_bounce_card) (TbrYIs2juCw 20:19.5, 3sEoP_s4DQE 45:30.5). Vellum: 1200 ms,
  linear.
- **bolt-birth.** As a spell or ability that destroys a permanent fires its
  bolt, a flash in the spell's colors on it: a hot white core with a front and a
  back glow, a ring that runs outward and 12 sparks thrown out, all gone in
  about 0.35 s. In Baseline, a glow and a ring in the spell's colors. Drawn over
  its card. A destroying spell flashes in its color as its bolt leaves it, with
  sparks (Bucket_Projectile BirthVFX: a front and a back flash and 12 sparks)
  (TbrYIs2juCw 20:07.67). Vellum: 350 ms, linear.
- **bolt-hit.** As a bolt lands on the permanent it destroys, a white star flash
  with rays over it, a glow behind it and licks of light in the spell's colors
  that curl round it, and 18 sparks scattered outward, all gone in about 0.6 s
  while the permanent breaks up under it. In Baseline, a white flare and a ring
  in the spell's colors. Drawn over its card. Where the bolt lands, a white
  flash with spikes, then a violet glow, circular licks of light and sparks
  round the creature as it breaks up (Bucket_Projectile HitVFX: 18 sparks,
  flashes, a back glow, circular licks and a white flash) (TbrYIs2juCw 20:08.0).
  Vellum: 600 ms, linear.
- **beam.** A cone of white and yellow light shoots from the side of a triggered
  ability that has come to rest on the stack, toward the middle of the table,
  from a little above its middle: it reaches nearly two cards' widths in a
  quarter of its time, narrows to a streak and fades, with a bloom on the card's
  edge where it leaves and gold sparks hanging along the way behind it. Drawn
  over its card. Vellum: 300 ms, linear.
- **pulse.** A ring of light while a number swells and settles: a counter on a
  player, or a card's counters, loyalty, power and toughness. Drawn over its
  card. Vellum: 320 ms, ease-out.
- **loss.** A life total drops: a dark red flare throws a hot white-gold core, a
  four-pointed star flare, sharp rays and sparks outward from the avatar, then
  fades, while the number that says how much it lost sinks away from it and
  fades, for as long as its step (UrGalw_f35w 18:31.0;
  Bucket_LifeChange.LifeLossVfx). Baseline draws a red ring and a soft burst
  instead. Drawn over its card. Vellum: linear.
- **gain.** The amount gained rises in green from the life total. In the
  Enhanced tier a bright green pulse at the total sends light upward through the
  avatar, then an expanding ring, mist and sparks fade. Arena shows the pulse
  and rising number at UrGalw_f35w 37:05.88 (2 life) and 21:43.50 (3 life), at
  5UHzpVvUkfI 59:43.75 (6 life from lifelink), and at Q-Hlet3WXig 16:53.70 (10
  life). The effect grows with the gain: small for 1 to 4, medium for 5 to 9 and
  large for 10 or more. Baseline draws a ring and the rising number. Drawn over
  its card. Vellum: linear.
- **counter-add.** A white-cyan vertical flare and hot core flash on the counter
  badge, followed by an expanding shockwave ring and wispy energy smoke across
  the card when a positive or standard counter is added (2VW6ZzmS8U4 20:29;
  PS_Counter_Spawn_Sm_KH). Drawn over its card. Vellum: 520 ms, linear.
- **amass.** A magenta-violet flash and vertical flare on the Army creature as
  its counters arrive, with cyan-violet radial rays, an expanding dark-indigo
  smoky shroud, and outward magenta sparks (6aai5sMxV1o 32:43.0;
  vfx_LTR_amassorc_counter). Baseline draws an expanding magenta-violet ring.
  Drawn over its card. Vellum: 800 ms, linear.
- **earthbend.** A white flash on the land as its earthbend counters arrive,
  then tall stones fanned behind its top edge with small ones at its lower
  corners. They stand for about 0.6 s and sink as the land leaves for the
  creatures' row (Z7v8MeRXmR0 6:05.8 to 6:06.6). Baseline draws a stone-colored
  cloud, ring and burst. Drawn over its card. Vellum: 900 ms, linear.
- **earthbend-settle.** Fewer stones follow the earthbent land into the
  creatures' row and break up into chips as it settles, with no flash
  (Z7v8MeRXmR0 6:06.7 to 6:07.4). Baseline draws a stone-colored cloud and ring.
  Drawn over its card. Vellum: 750 ms, linear.
- **crew.** A warm ring and a pale flash follow the Vehicle into the creature
  row when crew resolves (UrGalw_f35w 57:14.0, 5UHzpVvUkfI 17:53.0). Enhanced
  adds a brief pale flash after the slide. Baseline draws an expanding ring.
  Drawn over its card. Vellum: 790 ms, linear.
- **station-unfold.** As a station ability leaves its source for the stack, cyan
  light flares round the source, three sheets of a pale blue blueprint open over
  it one after another, and they fade in the order they came (T3rHEyTB-xw
  5:20.3-5:21.4). Baseline and reduced motion draw no sheets. Drawn over its
  card. Vellum: 1100 ms, linear.
- **station-fill.** As a station ability resolves, its source flashes cyan with
  the field round it while short cyan streaks fall into its upper right corner,
  and the light fades (T3rHEyTB-xw 5:33.1-5:33.8, lD1ugQMKlDo
  1:04:16.5-1:04:17.2). Baseline and reduced motion draw neither. Drawn over its
  card. Vellum: 700 ms, linear.
- **water-wave.** As a spell or ability with a waterbend cost resolves, a thick
  blue wave with white foam enters at the lower right of where it stood on the
  stack, curls round its left and breaks into drops at the upper right
  (Z7v8MeRXmR0 5:43.6-5:44.3, 6:44.0, 7:31.2-7:32.0). Baseline draws an
  expanding blue ring. Drawn over its card. Vellum: 850 ms, linear.
- **storm-pulse.** A brief golden flare pulses on the original spell's storm
  count as each copy arrives (3SEgIYXJgdQ 44:51.7-44:52.0, 44:54.5-44:55.5;
  G-0349Izc0U 10:59.5-10:59.7; vfx_stormcount_pulse). Enhanced draws a
  four-point golden flare with wisps and sparks over the exposed storm count.
  Baseline briefly brightens the source spell. Drawn over its card. Vellum: 420
  ms, linear.
- **pt-plump.** The power and toughness box flashes with a pale outline as its
  numbers change, and a thin, wispy ring expands around it and fades over about
  a second (IEXcjBn3BXk 42:34.4; FGsR_FGChOU 11:50.9). Baseline plays a single
  soft ring. Drawn over its card. Vellum: 1000 ms, linear.
- **counter-add-neg.** A harsher crimson-violet cross-flare, tight shockwave
  ring, and dark smoky wisps across the card when a harmful (-1/-1 style)
  counter is added (vfx_counter_spawn_neg). Moonshadow's red counter disc
  flashes violet after it lands with six counters (6aai5sMxV1o 25:00.55). Drawn
  over its card. Vellum: 500 ms, linear.
- **counter-remove.** A flash and expanding shockwave ring on the counter badge
  with outward sparks, wispy smoke, and tumbling shatter pieces when a counter
  is removed (vfx_counter_removal). In Arena, Walking Ballista loses counters
  with a visible burst at its badge (gIhJjyoJ0_M 48:12.5 and 48:15.0);
  Moonshadow's disc flashes as its first -1/-1 counter is removed (6aai5sMxV1o
  25:06.90). Drawn over its card. Vellum: 560 ms, linear.
- **shield-add.** A white-cyan flash and shield graphic appear over the card,
  followed by an expanding ring when a shield counter is added (2poKH9LyehA
  45:05.60–45:06.40; VFX_SNC_Shield_Counter_Add). The scry overlay obscures the
  end of the effect. Drawn over its card. Vellum: 620 ms, linear.
- **loyalty-up.** Five gold-white glow bits rise from the loyalty shield on a
  planeswalker's bottom-right corner along a thin vertical beam, with the
  shield's glow pulsing twice, when its loyalty goes up (0VsYGs88NXA 31:09.5;
  VFX_Planeswalker_Loyalty_Increase). Drawn over its card. Vellum: 600 ms,
  linear.
- **loyalty-down.** Five violet glow bits fall from the loyalty shield along a
  longer vertical beam, with the shield's glow pulsing twice, when a
  planeswalker's loyalty goes down (0VsYGs88NXA 31:09.5;
  VFX_Planeswalker_Loyalty_Decrease). Drawn over its card. Vellum: 600 ms,
  linear.
- **shield-remove.** A dark blue shield over the card cracks and splits in a
  bright cyan flash with flying shards when a shield counter is removed
  (2poKH9LyehA 08:24.35–08:25.10; VFX_SNC_Shield_Counter_Break). Other creatures
  die at the same time. Drawn over its card. Vellum: 600 ms, linear.
- **choice-helpful.** A blue-white flash and curling wisps mark each permanent
  affected by a resolving effect. The group flashes together (FGsR_FGChOU
  11:50.87–11:52.12); sacrifice overlaps the departure (WMK0KcVqdS8
  12:46.3–12:47.8). Baseline uses a burst. Drawn over its card. Vellum: 750 ms,
  linear.
- **choice-harmful.** A red flash and curling wisps mark each permanent affected
  by a resolving effect. The group flashes together (FGsR_FGChOU
  11:50.87–11:52.12); sacrifice overlaps the departure (WMK0KcVqdS8
  12:46.3–12:47.8). Baseline uses a burst. Drawn over its card. Vellum: 750 ms,
  linear.
- **mill.** A blue glow and circling sparks rise over the library beside the
  milled cards. One glow spans the whole group. Baseline draws one blue ring.
  Drawn over its card. The blue library effect runs from the first milled card
  until the last settles, then contracts and fades (6aai5sMxV1o 4:28.07,
  EyXrltZ1IBE 3:03.13). Vellum: linear.
- **mill-end.** A flash, spreading ring and sparks finish the glow after the
  last card lands. Baseline draws one fading burst. Drawn over its card. The
  blue library effect runs from the first milled card until the last settles,
  then contracts and fades (6aai5sMxV1o 4:28.07, EyXrltZ1IBE 3:03.13). Vellum:
  450 ms, linear.
- **cycle.** A pale flash and spiraling light appear over the library as cycling
  resolves. Baseline draws a fading ring. Drawn over its card. The cycling
  ability resolves before the search opens or the card is drawn (9-iWvWANENU
  42:53.0, RwKoGGUmw2k 19:25.0). Vellum: 600 ms, linear.
- **shuffle.** A dark swirling dust puff with faint pale specks expands over a
  shuffled library and fades out. Baseline draws an expanding dark ring. Drawn
  over its card. A dark smoky dust puff with pale specks expands over the
  library pile for about 0.7 s (XQi0k3X_Zu0 17:14.0, 3SEgIYXJgdQ 15:34.0,
  TbrYIs2juCw 1:01:49.0). Vellum: 700 ms, linear.
- **defeat-library.** Blue sparks burst over the empty library when its player
  loses after a failed draw. Baseline uses a blue burst. Drawn over its card. A
  blue-white glow remains over the emptied library as its player loses on the
  draw step (IT6nwh6HtYk 15:08.0). Vellum: 1500 ms, linear.
- **defeat.** As a player loses the game, a red flash at their avatar sends a
  shock front and tapered sparks outward. The burst clears during the
  game-ending dwell. A failed draw from an empty library flashes blue-white at
  the avatar and over the library. Baseline uses a red burst and ring, or blue
  bursts at the avatar and library for a failed draw. Drawn over its card. The
  avatar flashes red and throws fragments outward before the result overlay.
  After a failed draw, it flashes white and blue and scatters dark fragments
  instead (UrGalw_f35w 38:03.7, IT6nwh6HtYk 15:08.25). Vellum: 1500 ms, linear.
- **escape.** A chain falls away as a card is cast with escape, with a brief
  pale flash. Enhanced draws the breaking chain; Baseline draws a fading ring
  (XYkigNjhINU 1:17:46.7). Drawn over its card. Vellum: 500 ms, linear.

## Marks

A mark is the only highlight a card, an ability or a player carries, in a script
or in a prompt (K26). The list is closed, and each mark has one look. What a
card's own state says (tapped, summoning sick, counters, attacking) is its face,
not a mark.

- **eligible.** The player may pick or use it now: a card to play, a permanent
  with an ability, a legal target, an attacker or blocker to declare, an option.
  A cyan outline that shimmers with a slow scrolling flare and pops outward once
  over 0.4 s when it first appears (Enhanced procedural shimmer and pop;
  Baseline animated outline tint). Under a desktop mouse pointer the card it
  points at plays the same pop again, with the shimmer in cyan-blue (Enhanced
  only; Baseline keeps the outline). Arena outlines all of these in one
  shimmering cyan-mint outline with a one-shot 0.4 s outward pop on appear, and
  neither dims nor outlines what cannot be picked. Pointing at one of them plays
  the highlight's pop again with a cyan-blue palette (highlight type Hover;
  IEXcjBn3BXk 17:59) (IEXcjBn3BXk 17:59.5, IEXcjBn3BXk 19:43.5, UrGalw_f35w
  26:55.0, IEXcjBn3BXk 22:20.5, UrGalw_f35w 19:51.0).
- **selected.** The player has picked it in the open prompt. A gold outline, the
  brightest frame on the table, that shimmers like the eligible one. When it
  first appears it throws a flash, 16 dust motes and three blue smoke wisps over
  1.1 s (Enhanced procedural burst; Baseline animated outline tint). A clicked
  attacker and a chosen blocker turn gold, with a burst of dust motes and blue
  smoke wisps as they are picked (SswBO8aOOgc 33:30.5, UrGalw_f35w 42:50.0).
- **blocked.** The cards already picked leave this card without a distinct type
  it can contribute to the open prompt. The eligible outline goes away. A press
  gives the refusal sound. The selected card gains a yellow-to-red outline. The
  other cards that can no longer be picked lose their cyan outlines (krskVfn2v5Q
  23:46.5).
- **suggested.** The offered default would use it: a permanent Auto Pay would
  tap, the blocker the session would deal lethal damage to next. A violet ring.
  Not seen in Arena.
- **paying.** Picked to pay a cost. The permanent turns and carries a tap mark,
  with no outline. Not seen in Arena.
- **friendly-target.** A target its chooser controls. A green outline, by
  exception 4.
- **hostile-target.** A target its chooser does not control. A red outline, by
  exception 4.
