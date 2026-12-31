### The start, settings, gallery, testing and bug report screens.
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

# Composed: the title of the main menu.
screen-vellum = Vellum

# Composed: the main menu's button that resumes the saved game the app did not resume at launch.
screen-continue = Continue

# Composed: the game setup page.
screen-single-player = Single Player

# Composed: the title of the multiplayer page and of the main menu button that opens it.
screen-multiplayer = Multiplayer

# Composed: the placeholder of a search field.
screen-search = Search

# Composed: the accessible name and tooltip for the desktop exit button.
screen-quit-game = Quit Game

# Composed: the application information page.
screen-about = About

# Composed for the desktop About page and the confirmation button.
screen-uninstall = Uninstall

# Composed for the desktop confirmation.
screen-uninstall-title = Uninstall Vellum?

# Composed for macOS, where uninstalling also clears the player's local data.
screen-uninstall-mac = This will quit Vellum and permanently delete the app and all local data, including saved games, decks, and settings.

# Composed for Windows.
screen-uninstall-windows = This will quit Vellum and remove the app. Your saved games, decks, and settings will stay on this computer.

# Composed for Linux.
screen-uninstall-linux = This will quit Vellum and remove the game and its updates. Removing the system launcher affects all users and may require administrator approval. Your saved games, decks, and settings will stay on this computer.

# Composed: the directory of utilities under About.
screen-developer-tools = Developer Tools

# Composed: the page of testing settings under Developer Tools.
screen-developer-settings = Developer Settings

# Composed: the switch that keeps multiplayer from connecting two players directly.
screen-always-relay = Always use relay

# Composed: under a setting that the app reads only when it starts.
screen-after-restart = Applies after a restart.

# Composed: the heading over the connections of a multiplayer game.
screen-connections = Connections

# Composed.
screen-no-connections = None

# Composed: a connection through a relay on the internet, before a round trip is measured.
screen-link-relayed = Relayed

# Composed: a connection through a relay and its round trip.
screen-link-relayed-ms = Relayed, { $ms } ms

# Composed: a connection straight to the other player's app, before a round trip is measured.
screen-link-direct = Direct

# Composed: a connection straight to the other player's app and its round trip.
screen-link-direct-ms = Direct, { $ms } ms

# Composed: the link in About, and on the information cards of the two reporting settings,
# that opens the website's privacy policy in the browser.
screen-privacy-policy = Privacy Policy

# Composed: headings in About.
screen-about-credits = Credits

# Composed.
screen-about-licenses = Licenses

# Composed: the project license identifier comes from the Cargo workspace.
screen-about-source = Vellum · { $license }

# Composed from the typeface notices in the bundled fonts and the download page.
screen-about-fonts = Cinzel, Crimson Pro, Open Sans, Tinos, LocaleNames, LocaleNames Latin and Noto Sans JP use the SIL Open Font License 1.1.

# Composed from the attribution supplied with the Mana font.
screen-about-symbols = Mana by Andrew Gioia uses the SIL Open Font License 1.1. The mana, tap and card type symbols are copyright Wizards of the Coast.

# Composed from the icon attribution on the download page.
screen-about-icons = Phosphor Icons · Copyright 2023 Phosphor Icons · MIT License

# Composed: the settings' title, and the game menu's action that opens them.
screen-settings = Settings

# Composed: the label of the gear and of the phone's menu button, which open the game menu, and
# the game menu's title.
screen-menu = Menu

# Composed: the label of the button that closes a sheet.
screen-close = close

# Composed: the button and the title of the bug report.
screen-report-bug = Report bug

# The hover tooltip on the corner bug report button, with or without a keyboard shortcut.
screen-report-bug-tooltip = Report a bug ({ $key })
screen-report-bug-tooltip-unbound = Report a bug

# The one-time callout shown when a new player is idle at the start of their first main phase.
screen-bug-hint-corner = Something not working? Report a bug!
screen-bug-hint-gesture = Something not working? Double-tap with two fingers to report a bug!

screen-console-placeholder = Command...
screen-console-open = Console
screen-console-hint-keyboard = Something went wrong. Press ` for the debug console.
screen-console-hint-gesture = Hold three fingers for the debug console.
screen-console-recovery = Recovery mode:
screen-console-last-error = Last journal error:
screen-console-suggestions = Suggested commands:
screen-console-reverse-search = (reverse-i-search)'{ $query }': 
# The debug console's button that makes it cover most of the window, and the one that makes it
# short again.
screen-console-expand = Expand
screen-console-shrink = Shrink

# The failure notice when joining another player's game fails: the host runs another version, has
# no open seat, or has started without this player, or the connection to the host was lost.
screen-join-version-mismatch = Both players need the same version of Vellum.
screen-join-room-full = This game is full.
screen-join-game-started = This game has already started.
screen-join-host-lost = Lost the connection to the host.

# Composed: the failure notice when a join never reaches a host: the invite is not one, this app
# is offline, or the host does not answer.
screen-join-bad-invite = That invite isn't valid.
screen-join-offline = You're offline.
screen-join-no-answer = The host isn't answering.

# Composed: the failure notice when the room this app hosts could not open its connection, so no
# guest can reach it yet. The room keeps trying.
screen-host-unreachable = Other players can't reach your room yet. Retrying.

# Composed.
screen-undo = Undo

# Composed.
screen-log = Log

# Composed.
screen-concede = Concede

# Composed.

# Composed.
screen-concede-confirm = Confirm Concede

# Composed.
screen-on = On

# Composed.
screen-off = Off

# Composed.
screen-back = Back

# HZqIS7wFshc 19:14 (Options menu) and 19:17 (Gameplay screen).
screen-tab-gameplay = Gameplay

# HZqIS7wFshc 19:14 (Options menu).
screen-tab-graphics = Graphics

# HZqIS7wFshc 19:14 (Options menu).
screen-tab-audio = Audio

# Composed.
screen-tab-input = Input

# Composed. These headings group the main menu settings.
screen-section-accessibility = Accessibility
screen-section-language-privacy = Language & Privacy

# Composed: the credits list, one author with their license.
screen-credit-heading = { $kinds }: { $author } { $license }

# Composed.
screen-master = Master

# Composed.
screen-music = Music

# Composed.
screen-effects = Effects

# Composed.
screen-mute = Mute

# Composed.
screen-mute-in-background = Mute in background

# Composed.
screen-fps-limit = FPS Limit

# Composed.
screen-fps-display = Display

# Composed.
screen-fps-sixty = 60

# Composed.
screen-fps-thirty = 30

# Composed.
screen-full-screen = Full Screen

# Composed.
screen-font-scale = Font Scale

# Composed: a share of the display, or a text size, in percent.
screen-percent = { $percent }%

# Composed: a window's size in points, or the pixels drawn in full screen.
screen-window-size = { $width } x { $height }

# Composed.
screen-reduce-motion = Reduce Motion

# Composed.
screen-motion-system = System

# Composed.
screen-colorblind-indicators = Colorblind indicators

# Composed.
screen-fps-monitor = FPS monitor

# Composed.
screen-quality-level = Quality Level

# Composed.
screen-quality-automatic = Automatic

# Composed.
screen-quality-baseline = Baseline

# Composed.
screen-quality-enhanced = Enhanced

# Composed.
screen-enhanced-unavailable = Enhanced unavailable

# Composed.
screen-resolution = Resolution

# HZqIS7wFshc 19:17 (Gameplay screen).
screen-auto-tap = Auto Tap

# HZqIS7wFshc 19:17 (Gameplay screen).
screen-auto-order-triggers = Auto Order Triggered Abilities

# HZqIS7wFshc 19:17 (Gameplay screen).
screen-auto-choose-replacements = Auto Choose Replacement Effects

# HZqIS7wFshc 19:17 (Gameplay screen, shortcuts table).
screen-full-control = Full Control

# Composed.
screen-send-crash-reports = Send crash reports

# Composed.
screen-send-gameplay-logs = Send gameplay logs

# Composed: the card of the information button beside "Send crash reports". It says what
# `vellum_telemetry` sends to Sentry under this switch.
# It is short because the card has to fit a phone held sideways with its Privacy Policy link,
# and the policy has the details.
screen-crash-reports-info = If Vellum crashes or a game gets stuck, sends the error, recent log, system details and any stuck game's replay to Sentry, to fix bugs.

# Composed: the card of the information button beside "Send gameplay logs". It says what
# `vellum_telemetry` sends to PostHog and the intake server under this switch.
screen-gameplay-logs-info = Sends app events and system details to PostHog, and finished games' replays to Vellum's server, to fix bugs and improve the AI.

# Composed.
screen-language = Card Language

# Composed.
screen-language-english = English

# Composed: a language is named in itself.
screen-language-japanese = 日本語

# Composed: a language is named in itself.
screen-language-french = Français

# Composed: a language is named in itself.
screen-language-italian = Italiano

# Composed: a language is named in itself.
screen-language-german = Deutsch

# Composed: a language is named in itself.
screen-language-spanish = Español

# Composed.
screen-gallery = Gallery

# Composed.
screen-testing = Testing

# Composed.
screen-new-game = New Game

# Composed.
screen-ai-effort = AI effort

# Composed.
screen-dealing = Dealing…

# Composed.
screen-start = Start

# Composed.
screen-concede-and-start = Concede & Start

# Composed.
screen-return-to-game = Return to Game

# Composed.
screen-fair-deal = Fair deal

# Composed: the explanation opened by the Fair deal info button.
screen-fair-deal-info = Vellum looks for a deal where each player has a similar chance to win.

# Arena, 4NAmeM3Eoj4 10:40.
screen-best-of-one = Best of 1
screen-best-of-three = Best of 3

# Composed: the optional ante setting in Constructed setup and its read-only values in a room.
screen-ante = Ante
screen-ante-description = Cards won or lost to ante change decks only for this match.
screen-ante-on = Ante on
screen-ante-off = Ante off

# Composed: the format of fixed decklists between two players.
screen-constructed = Constructed

# Composed: the free-for-all format with a commander.
screen-commander = Commander

# Composed: the two-player format in which both players draw from one shared library.
screen-dandan = Dandân

# Composed: the format of building a deck from packs opened at the table.
screen-draft = Draft

# Composed: the whole page that Draft opens while it has no game.
screen-draft-coming = Draft is coming soon.

# Composed: the label of the opponent count of a Commander game.
screen-opponents = Opponents

# Composed: the legend over the player's deck dropdown.
screen-deck-legend = YOUR DECK

# Composed: the legend over the opponent's deck dropdown.
screen-opponent-deck-legend = OPPONENT'S DECK

# Composed: the deck dropdowns' choice of a deck the game's seed picks.
screen-random-deck = Random

# Composed.
screen-drag-to-select = Drag to select

# Composed: the bug report field's placeholder.
screen-what-went-wrong = What went wrong?

# Composed: the line under the bug report's description field.
screen-bug-sends = Sends this report to Vellum's developer.

# Composed.
screen-saving = Saving…

# Composed.
screen-submit = Submit

# Composed.
screen-saved = Saved

# Composed.
screen-ai-play = AI play error?

# Composed.
screen-whole-window = Whole window

# Composed.
screen-close-tool = Close

# Composed.
screen-no-examples = No examples

# Composed.
screen-them = Them

# Composed.
screen-scenarios = Scenarios
screen-previous-page = Previous page
screen-next-page = Next page

# Composed.
screen-stories = Stories

# Composed.
screen-play-a-card = Play a card

# Composed.
screen-playground = Playground

# Composed: an example's title, then its label where that says more.
screen-example-text = { $title } · { $label }

# Composed: the card, the example played now and where it is among the card's examples.
screen-example-caption = { $card } · { $example } ({ $number }/{ $count })

# Composed.
screen-no-stories = No stories available

# Composed.
screen-replay = Replay

# Composed: as the owner wrote it.
screen-analytics-title = Analytics

# Composed: as the owner wrote it.
screen-analytics-body = Is it ok if we collect anonymized crash reports and gameplay logs in order to help with debugging? You can change this at any time in the Settings.

# Composed: as the owner wrote it.
screen-analytics-yes = Sure

# Composed: as the owner wrote it.
screen-analytics-no = No Thanks

### The Input section's column and context headings and controller button names.

# Composed.
screen-input-keyboard = Keyboard
# Composed.
screen-input-controller = Controller
# Composed.
screen-input-cell = { $action } ({ $device })
# Composed.
screen-input-unbound = None
# Composed.
screen-input-reset = Reset
# Composed.
screen-input-press-key = Press a key
# Composed.
screen-input-press-button = Press a button
# Composed: shown when a captured key or button is already bound to another action in the same context.
screen-input-conflict = { $action } uses { $binding }. Press again to take it.
# Composed: the notice after a key or button was bound to an action.
screen-input-saved = Binding saved.
# Composed: the notice after a key or button was taken from the action `$action` for another.
screen-input-lost = { $action } lost its binding.
# Composed: the notice after the input bindings were restored to their defaults.
screen-input-reset-notice = Bindings reset.

# Composed.
screen-input-global = Global
# Composed.
screen-input-game = Game
# Composed.
screen-input-sheet = Sheets
# Composed.
screen-input-start = Start screen
# Composed.
screen-input-testing = Testing

# Composed from the positions and names of Xbox controller buttons.
screen-pad-a = A
screen-pad-b = B
screen-pad-x = X
screen-pad-y = Y
screen-pad-left-shoulder = Left shoulder
screen-pad-right-shoulder = Right shoulder
screen-pad-left-trigger = Left trigger
screen-pad-right-trigger = Right trigger
screen-pad-menu = Menu
screen-pad-view = View
screen-pad-up = D-pad up
screen-pad-down = D-pad down
screen-pad-left = D-pad left
screen-pad-right = D-pad right
screen-pad-left-stick = Left stick
screen-pad-right-stick = Right stick

# Composed: beside a turning spinner in the corner of the start screen while the app
# downloads a newer version of itself.
screen-updating = Updating

# Composed: in the corner of the start screen for ten seconds after the app switched
# to a newer version of itself; the release number of that version.
screen-updated = Updated to v{ $serial }

# Composed: at the foot of the main menu when a newer release is available through an
# external installer such as AltStore Classic or SideStore.
screen-update-available = Update available

# Composed: in the corner of the start screen whenever no update notice shows there;
# the release number of the version that is running.
screen-version = v{ $serial }

# Composed: the button on the Multiplayer page that opens the host setup, and that setup's title.
screen-host-game = Host game

# Composed: the heading above rooms available to join from known hosts.
screen-open-games = Open games

# Composed: the accessible name of an open room's row.
screen-lobby-row = Open game { $number }

# Composed: the host name and format of an open room.
screen-lobby = { $host } · { $format }

# Composed: the room description and available seats in a room for more than two players.
screen-lobby-seats = { $lobby } · { $count } open

# Composed: the heading above the invite field on the Multiplayer page.
screen-join-label = Have an invite?

# Composed: the button that joins the game named by the invite field.
screen-join-game = Join game

# Composed: the placeholder of the field that takes an invite link or its code.
screen-invite-placeholder = Invite link or code

# Composed: the shorter placeholder for the invite field on a narrow card.
screen-invite-short = Invite

# Composed: the button that joins an open room in the Open games list.
screen-join = Join

# Composed: what other players see when the player's name is empty.
screen-player-name = Player

# Composed: the button that goes back to the game of the last host this app joined.
screen-rejoin = Rejoin { $host }

# Composed: the button that resumes a hosted game that was left unfinished.
screen-resume = Resume

# Composed: the title of the room's card, where the host and the guests gather before a game.
screen-room = Room
# Composed: the heading above the host's name and deck in the room.
screen-room-host = Host
# Composed: the label above the player's editable name in the room.
screen-room-name = Your name
# Composed: the label above the player's deck selector in the room.
screen-room-deck = Your deck

# Composed: the page that edits what a player brings beside their deck, and the button that opens
# it. Arena has neither Attractions nor stickers.
screen-supplements = Attractions and stickers
screen-supplement-attractions =
    { $count } { $count ->
        [one] Attraction
       *[other] Attractions
    }
screen-supplement-sheets =
    { $count } { $count ->
        [one] sticker sheet
       *[other] sticker sheets
    }
screen-supplement-none = None
# One printing of an Attraction, by the numbers lit up on it.
screen-attraction-printing = { $name } ({ $lights })
screen-supplement-add = Add { $name }
screen-supplement-remove = Remove { $name }
# A sticker sheet by its number and its name.
screen-sheet-title = { $number }. { $name }

# Composed: the name of a seat of the room that no player has taken yet.
screen-open-seat = Open seat

# Composed: the name of a seat of the room that the AI plays.
screen-ai-seat = AI

# Composed: a guest's mark in the room when it is ready to start, and the guest's toggle for it.
screen-ready = Ready

# Composed: the guest's deck dropdown before the guest picks a deck.
screen-choose-deck = Choose a deck

# Composed: the room's button that copies the invite link to the clipboard.
screen-copy-invite = Copy invite link

# Composed: the label of Copy invite link once it has copied the link, until the next press in the room.
screen-copied = Copied

# Composed: on a phone, the room's button that offers the invite link to the share sheet.
screen-share = Share

# Composed: the room's invite button while the room's connection is still opening, before there
# is an invite to copy or share.
screen-connecting = Connecting…

# Composed: the host's button under the room's seats that adds an open seat.
screen-add-seat = Add seat

# Composed: the host's button under the room's seats that has the AI play an open seat, or adds a seat the AI plays.
screen-add-ai = Add AI

# Composed: the name of the host's X button that removes a seat from the room, or its player.
screen-remove-seat = Remove seat

# Composed: after a hosted game, the host's button that gathers the room again.
screen-play-again = Play again

# Composed: the button on a refused join that switches to the newer version already downloaded.
screen-update = Update

# The debug console overlay's name, input placeholder, and reverse-search prompt.
screen-console = Debug console

# Composed: the shortcut of the start screen's primary button.
screen-play = Play

# Composed.
screen-next-example = Next example

# Composed.
screen-previous-example = Previous example

# Composed.
screen-restart-example = Restart example

# Composed: the About header button and top-level title of the Amethyst design system gallery.
screen-amethyst = Amethyst

# Composed: brief subtitle at the top of the Amethyst design system gallery.
screen-amethyst-intro = Reference for Vellum’s design system across menus and in-game controls.

# Composed: topic titles and detail links inside the Amethyst gallery.
screen-amethyst-palette = Color & Materials

# Composed.
screen-amethyst-typography = Typography

# Composed.
screen-amethyst-controls = Controls

# Composed.
screen-amethyst-in-game = Table HUD

# Composed.
screen-amethyst-icons = Icons & Symbols

# Composed.
screen-amethyst-motion = Light, Motion & Input

# Composed: section summaries on the Amethyst gallery overview and detail pages.
screen-amethyst-palette-summary = Silver defines structure; violet marks interaction. States remain distinguishable in grayscale.

# Composed.
screen-amethyst-core-palette = Core Palette

# Composed.
screen-amethyst-surfaces = Surfaces & Gradients

# Composed.
screen-amethyst-arena-colors = Preserved Arena Colors

# Composed.
screen-amethyst-arena-colors-note = Game-state marks keep Arena’s meaning and are never recolored to violet.

# Composed.
screen-amethyst-typography-summary = Bundled OFL typefaces: Cinzel for display, Crimson Pro for controls, and Open Sans for values and help.

# Composed.
screen-amethyst-display-type = Display & Headings

# Composed.
screen-amethyst-control-type = Controls & Labels

# Composed.
screen-amethyst-body-type = Values & Help

# Composed.
screen-amethyst-controls-summary = Unified button variants (tone, size, width, surface) and shared interactive controls.

# Composed.
screen-amethyst-buttons = Buttons

# Composed.
screen-amethyst-primary-action = Primary

# Composed.
screen-amethyst-secondary-action = Secondary

# Composed.
screen-amethyst-main-action = Main Action

# Composed: feedback counter for interactive button presses in the Amethyst gallery.
screen-amethyst-pressed-count =
    { $count ->
        [0] Press any button to test lift, sink, and ripple.
        [one] Pressed once.
       *[other] Pressed { $count } times.
    }

# Composed.
screen-amethyst-segmented = Segmented

# Composed.
screen-amethyst-toggles = Checkboxes & Help

# Composed.
screen-amethyst-toggle-on = Active option

# Composed.
screen-amethyst-toggle-off = Inactive option

# Composed.
screen-amethyst-toggle-help = Info popups explain a setting without shifting the rows beneath them.

# Composed.
screen-amethyst-dropdowns = Dropdown & Slider

# Composed.
screen-amethyst-choice = Sample choice

# Composed.
screen-amethyst-choice-unavailable = Unavailable

# Composed.
screen-amethyst-level = Sample level

# Composed.
screen-amethyst-fields = Text Field & Disclosure

# Composed.
screen-amethyst-field-label = Sample field

# Composed.
screen-amethyst-field-placeholder = Type sample text…

# Composed.
screen-amethyst-disclosure = Expandable group

# Composed.
screen-amethyst-disclosure-note = Disclosure groups collapse related rows and return focus to the heading when closed.

# Composed.
screen-amethyst-bindings = Binding Caps

# Composed.
screen-amethyst-binding-idle = Resting

# Composed.
screen-amethyst-binding-active = Capturing

# Composed.
screen-amethyst-chrome = Header, Dialog & Notice

# Composed.
screen-amethyst-dialog-note = Two-answer dialogs place the safe answer first and focus it automatically.

# Composed.
screen-amethyst-notice-sample = Inline notices attach to the foot of the card while the body scrolls.

# Composed.
screen-amethyst-in-game-summary = Table-specific HUD elements and preserved Arena gameplay colors.

# Composed.
screen-amethyst-action-dock = Action Dock

# Composed.
screen-amethyst-dock-note = Only the expected action uses violet. Secondary actions stay slate under a silver rim.

# Composed.
screen-amethyst-submit = Submit

# Composed.
screen-amethyst-cancel = Cancel

# Composed.
screen-amethyst-pass-on = Pass on

# Composed.
screen-amethyst-table-icons = Table Icon Buttons

# Composed.
screen-amethyst-game-menu = Game Menu & Pills

# Composed.
screen-amethyst-game-menu-note = The modal 5:7 game menu dims the table, confirms Concede safely, and prints the short commit at its foot.

# Composed.
screen-amethyst-stat-plaques = Stat & Badge Indicators

# Composed.
screen-amethyst-icons-summary = Shared vector icon atlas rasterized crisply at each widget’s logical size.

# Composed.
screen-amethyst-icons-chrome = Interface & Header

# Composed.
screen-amethyst-icons-sections = Section Headings

# Composed.
screen-amethyst-icons-marks = Corner Badges & Counters

# Composed.
screen-amethyst-icons-phases = Phases & Step Stops

# Composed.
screen-amethyst-icons-pad = Controller Buttons

# Composed.
screen-amethyst-motion-summary = One 5:7 card at every size, spring-driven elevation, local pointer light, and complete keyboard or controller focus.

# Composed.
screen-amethyst-geometry = Card Geometry & Tokens

# Composed.
screen-amethyst-current-card = Current card

# Composed.
screen-amethyst-lighting = Light & Spring Timing

# Composed.
screen-amethyst-lighting-note = Hover lifts 1 pt (120 ms), press sinks to -1 pt (72 ms), and release settles (144 ms).

# Composed.
screen-amethyst-focus-section = Focus, Selection & Reduce Motion

# Composed.
screen-amethyst-focus-note = Focus answers what Confirm will do; Selection answers what is saved now.

# Composed.
screen-amethyst-reduce-motion-note = Reduce Motion holds ambient light still, hides motes, and resolves springs immediately while keeping focus rings and contrast.

# Composed: disabled state suffix for specimen buttons in the Amethyst gallery.
screen-amethyst-disabled-variant = { $label } (Disabled)

# Composed: typography preview lines on the Amethyst gallery overview.
screen-amethyst-type-display = Cinzel · Display

# Composed.
screen-amethyst-type-controls = Crimson Pro · Actions & Labels

# Composed.
screen-amethyst-type-body = Open Sans · Values, help text, and bindings

# Composed: typography specimen metadata heading.
screen-amethyst-type-meta = { $role } — { $meta }

# Composed: material specimen heading for the tapered divider and glint.
screen-amethyst-divider-glint = Divider & Glint

# Composed: static checkbox tick-mark specimen row label.
screen-amethyst-tick-marks = Tick marks

# Composed: sample turn banner title in the In-Game Controls detail page.
screen-amethyst-your-turn = Your Turn

# Composed: sample scry result pill in the In-Game Controls detail page.
screen-amethyst-scry-pill = Scry 2 · 1 top, 1 bottom

# Composed: interactive elevation buttons in the Light, Motion & Input detail page.
screen-amethyst-test-lift = Test lift & ripple

# Composed.
screen-amethyst-test-sink = Test neutral sink
