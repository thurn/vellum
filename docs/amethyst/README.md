# Amethyst

Amethyst is Vellum’s design system. A player looking at the main menu sees a
single card resting above the same table where they play Magic. Move the mouse
along a button and the pointer's light follows its silver edge. Press it and the
face sinks, the shadow tightens and the violet light gathers at the point of
contact. Open Settings and the same card holds a different set of controls.

![Vellum’s main menu on Tideglass Observatory. Single Player has focus. Quit is in the upper-right corner of the desktop.](images/main-menu.webp)

The [native client](../vellum-3d.md#menus) uses Amethyst for every menu, for
Settings, and for the buttons and cards over the table in a game
([the game](#the-game)). The main menu, component and Settings plates show the
layout that shipped, drawn as mockups. The button-light plate is an
illustration: its oblique view only explains depth, and the shipped camera
always faces the card squarely, including during a press or a page change. To
see the current build, run
`just client png screen/start --at end --tier enhanced --scale 2`.

The measurements here use logical points at 1600 × 900. The
[design tokens](../../data/design-tokens.json) define the dimensions and type.
The [UI conventions](../ui-conventions.md) cover behavior in play.

[Component sheet](#component-sheet) · [Layout](#one-card-at-every-size) ·
[Light](#light-and-materials) · [Motion](#motion) · [Controls](#controls) ·
[Input](#input-and-focus) · [The game](#the-game) · [Review](#review-a-menu)

## Component sheet

[![The menu frame, checkboxes, dropdown, sliders, header, icons, tooltip, bindings, type samples and six color swatches.](images/components.webp)](images/components.webp)

Open the sheet at full size to inspect the controls. Its pixel labels refer to
the reference viewport. The larger image files preserve fine edges for review.
Build the controls from geometry, materials, type and effects. The illustrations
belong in the design reference. Baking them into a screen would freeze the
light, text, interaction states and layout.

## One card at every size

The menu always occupies a **5∶7 portrait rectangle**, the proportions of a 2.5
× 3.5 inch Magic card. All menu pages share its silhouette and center. The
tabletop continues to the edges of the display. A change of page keeps the
table, camera, frame and light direction continuous.

On desktop the one application-level exception is **Quit Game**. Its door and
outward arrow sit in the upper-right of the screen, outside the card. The button
is 54 points across, inset about 30 points from the safe edges. It is available
on the main menu. The **×** in the card’s header always closes the current
sheet. It never quits Vellum.

### Fit the frame, then lay out the contents

1. Start with the usable rectangle after the system safe insets. Reserve a small
   gutter for the bevel and shadow. Use 16 points on each edge in portrait and 8
   on each edge in landscape.
2. On desktop, aim for a card height of 78.75% of the usable height. On a
   compact screen, use the largest card that fits the remaining space. Given
   available width `W` and height `H`, take the smaller of `W / 5` and `H / 7`
   as one unit. The card is five units wide and seven high. Apply the desktop
   height cap before this calculation.
3. Center the card in that rectangle. Keep the outer size constant across pages.
   Lay out the contents again at the new width and text size. Scale decorative
   insets before reducing space for fingers or text.

| Usable area                         | Card, rounded | What the player sees                                                           |
| ----------------------------------- | ------------- | ------------------------------------------------------------------------------ |
| 1600 × 900 desktop                  | 506 × 709     | The actions fit with generous space around the wordmark.                       |
| 393 × 780 portrait, 16-point gutter | 361 × 505     | The same stack nearly fills the width. Table remains visible above and below.  |
| 780 × 360 landscape, 8-point gutter | 246 × 344     | Shorter header, tighter gaps and a scrolling body keep the controls reachable. |

The desktop reference renders at 2560 × 1440 with an 810 × 1134 card. Retain
fractional dimensions through layout so that adjacent edges land together.

### Phone and touch

![Paired portrait studies. The left card shows a touch on Settings. The right card shows Audio and Language in the same frame.](images/mobile.webp)

A phone uses the same buttons, fields, headings and order. A finger supplies the
local light on contact. The glow on Settings in the study lasts through the
press. Lifting the finger leaves no persistent hover. Omit Quit on mobile. The
compact client also omits FPS Limit, Full Screen, Resolution and Mute in
background, which the host controls.

- Give each independent action at least **40 × 40 points** of unshared hit area,
  as the [phone profile](../../data/client/profiles/phone.json) requires. Aim
  for 48 where space permits. A small info glyph can sit inside a larger target.
  Exclude that target from the enclosing checkbox row.
- Keep the title, close button and scroll indicators inside the frame. Scroll
  the contents under the header. When the keyboard opens or the device turns,
  fit the card to the new usable area and bring the active field and its label
  into view. Preserve its edit, focus and position in the list.
- At 100%, 115%, 130% and 150% text size, measure the actual translated strings.
  Wrap the label in the left half. If either column no longer fits, give the
  label its own line above the control. Stack binding cells with explicit device
  labels. Grow the row and scroll before truncating text.
- In short landscape layouts, spend the available height on the current
  decision. A dropdown that cannot fit on either side of its field opens a
  scrollable list within the card with the field name as its heading. Back
  restores the previous row. No choice requires a hover or a precise drag.

## Light and materials

Amethyst borrows the quiet invitation of an arcade cabinet in attract mode. Even
while the player is thinking, a faint reflection travels across the bevel and a
few particles drift past the divider. The brightest point belongs to the
player’s current action. An unattended menu never cycles through commands, moves
focus or pretends someone has pressed a button.

![Three views of Settings. A raised neutral button casts a shadow, the pointer lights its right bevel, and a press brings the face close to the panel.](images/button-light.webp)

The oblique view exaggerates depth to show the contact shadow. The normal menu
faces the camera. **Depth must explain light.** The table receives the panel’s
shadow. The panel receives the shadow of each raised button. A dropdown casts
onto the rows beneath it. At the same instant a silver edge can catch a moving
light, cast a shadow and reflect a neighboring violet rim. These relationships
require a shared 3D scene. A CSS prototype can establish the composition and
text metrics but cannot specify the final lighting.

### Build the image from back to front

1. Keep the live tabletop and its camera. The examples show the former Tideglass
   Observatory background. Quiet the table under the menu while keeping the
   surface grain visible.
2. Give the dark glass panel a thin silver chamfer and a fine inset line. Light
   it with a broad cool key from above left. Use a soft cast shadow in the
   opposite direction, darkest at contact. On a raised surface, increasing the
   height widens and softens the shadow.
3. Use a small local 3D light at the pointer’s projection onto the panel,
   slightly above it. Smooth its position over 52 ms. Let surface normals and
   roughness move the reflection along the nearest bevel. Fade with distance and
   respect occlusion. Moving across a label changes the surrounding light
   without brightening individual letters.
4. In the material shader, use distance to the control edge for a crisp,
   approximately 1–2 point emissive line. Add a softer violet falloff over 8–14
   points and a narrow pale glint near the light. Bloom the bright emission in
   linear color. Retain the line when bloom is absent. Keep the center dark
   enough to read.
5. Composite the glyphs, checkmarks and values sharply. Mask particles away from
   text, clip each list to its viewport and keep light from a covered control
   from leaking through a popup. The outer shadow may cross the card edge. Input
   targets never move with a reflection.

### Color and type

These are sRGB reference colors. Convert them to linear values for lighting. A
swatch names a material or a light before shading. A sampled pixel on the
finished surface will vary with angle and illumination.

| Role      | Color     | Use                                                       |
| --------- | --------- | --------------------------------------------------------- |
| Panel     | `#171D28` | The darkest broad surface is ink blue.                    |
| Field     | `#303849` | Neutral fields and raised faces catch a cool reflection.  |
| Selection | `#38256C` | Indigo sits underneath a selected value or checked box.   |
| Glow      | `#9775FF` | Iris supplies the active rim, spill and nearby particles. |
| Heading   | `#D6C5FF` | Pale lavender distinguishes sections and line icons.      |
| Text      | `#F4F2FA` | Near-white text stays steady through a light sweep.       |

Use the [bundled OFL fonts](../../client/crates/kit_base/fonts). The Vellum
wordmark is ordinary Cinzel text. Keep its letterforms intact. Reserve silver
for structure and violet for interaction. A check, a line, a label or a change
in position must still distinguish states in grayscale.

| Element         | Face        | Size | Weight |
| --------------- | ----------- | ---: | -----: |
| Vellum wordmark | Cinzel      |   77 |    515 |
| Page title      | Cinzel      |   43 |    520 |
| Section heading | Cinzel      |   24 |    560 |
| Main action     | Crimson Pro |   34 |    590 |
| Setting label   | Crimson Pro |   21 |    450 |
| Field value     | Open Sans   |   16 |    500 |
| Help text       | Open Sans   |   15 |    400 |
| Binding value   | Open Sans   |   14 |    500 |

## Motion

Every visible, active menu carries a little motion at rest. Type, alignment and
hit regions remain stable. Let the reflected light and drifting dust carry the
idle motion. Give each motion a cause, an initial velocity, a destination and a
way to settle. For a button, animate its height above the panel and derive the
shadow and rim from that height. One change of height drives all three cues.

The [menu motion code](../../client/crates/kit_fx/src/effects/menu.rs) samples
the host clock. The durations describe the spring response. They never delay an
action. The pointer's light and the ripple of a press are the only lights on a
control. Nothing glints on a timer and no motes gather beside a control.

| Moment      | Response                                                                                                                                                                     |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Idle        | Dust drifts in the background only. Home draws 22 motes in Enhanced and 8 in Baseline. Other pages draw 80 in Enhanced, or 30 on a short card. A mote lives for 3–7 seconds. |
| Approach    | The light follows the pointer over 52 ms. The surface rises one point over 120 ms.                                                                                           |
| Focus       | The ring appears immediately. The light follows the control center over 100 ms.                                                                                              |
| Press       | A raised face drops from one point above rest to one below it over 72 ms. Its rim narrows and the face darkens.                                                              |
| Release     | The surface settles toward rest over 144 ms, or toward the hover height if the pointer stays over it.                                                                        |
| Change page | The old contents fade for 100 ms. The next contents fade in from 60 to 200 ms. Only the incoming page receives input.                                                        |

Retarget an interrupted spring from its current position and velocity. A quick
reversal should feel like catching the same object. Commit an action once on a
valid release, independently of animation completion. Moving off a pressed
button, starting a scroll, losing focus or losing the device cancels the press.
The next input must work while the previous surface settles.

A checkbox shows its saved state immediately. A dropdown opens toward the
available space and keeps the check on the saved value. A slider updates its
readout as the thumb moves. Scrolling carries the rows and their shadows
together beneath the fixed header.

Motes start at different ages. The renderer skips any that would cover text or a
popup. The visible count depends on the page. Ambient motion requests display
frames only while the menu is active. An interrupted clock resumes without a
burst. See
[frame scheduling](../vellum-3d.md#drawing-only-when-something-changes) and
[determinism](../vellum-3d.md#determinism).

**Reduce Motion** takes precedence over attract mode. System follows the
operating system. On holds ambient light still, suppresses particles and flares,
and resolves page changes, hover and presses immediately. Off restores normal
motion. Preserve the ring, the selected mark, the shadow at rest and the change
in contrast under a press in every mode.

## Controls

### Main menu

Place the wordmark above a tapered divider with a single four-point glint. Stack
**Single Player**, **Multiplayer**, **Settings** and **About** in that order,
with **Continue** first when an unfinished game is saved. At reference size each
button is about 398 × 71 points, with a gap of about 24. Their labels share one
axis. The first action receives initial keyboard or controller focus. The violet
light in the main menu picture belongs to whichever action has focus or hover.
It can move to any of the actions.

A fresh launch starts here. A launch that resumes a game goes straight to play.
**Single Player** lists Draft and the formats, and a format opens its deck
screen. **Multiplayer** holds hosting, joining and rejoining. **About** holds
the version, credits, licenses and, through its wrench button, Developer Tools.
When a question has two answers, focus the safe answer first. For example, a
player replacing a live game lands on **Return to Game**. Conceding takes a
separate choice.

### Settings

![Settings on desktop. The title and close button sit above a scrolling list. Long gameplay labels wrap before the checkbox column.](images/settings-gameplay.webp)

Keep a fixed header about 96 points high. The title stays centered regardless of
the close button. Inside the card, leave about 40 points on each side of the
content and a narrow lane for the scrollbar. Each section starts with a 25-point
line icon, a heading and a fading rule. The list moves under the header. Keep
scroll position when help opens, adjusting just enough to reveal the
explanation.

The following views show positions in **one scroll**, in reading order.

| Section                                             | What belongs here                                                                                                                    |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| [Gameplay](images/settings-gameplay.webp)           | Auto Tap, Auto Order Triggered Abilities and Auto Choose Replacement Effects start checked. Full Control starts unchecked.           |
| [Graphics](images/settings-graphics.webp)           | Quality Level, FPS Limit, Full Screen, Resolution and FPS monitor. Keep Enhanced visible with an explanation when unavailable.       |
| [Accessibility](images/settings-accessibility.webp) | Font Scale, Reduce Motion and Colourblind indicators. A change of font size reflows the current page around the focused row.         |
| [Audio](images/settings-audio.webp)                 | Master, Music and Effects start at 100%, 35% and 70%. Mute leaves these levels intact. Mute in background starts checked on desktop. |
| [Language & Privacy](images/settings-language.webp) | Language and the two independent choices to send crash reports and gameplay logs. Both start unchecked.                              |
| [Input](images/settings-input.webp)                 | Expand a group to edit the keyboard and controller bindings for its actions. Reset at the end applies to bindings.                   |

### Table HUD and the game menu

Menu cards and the game table share the same unified rectangular button widget
(`button_styled`), with one `7 pt` corner radius (`size::FIELD_RADIUS`) and the
same silver edge (`color::SILVER`, `#969db6`), glint, and sinking press. Over
the table, the action dock adds table-specific chrome alongside those buttons.

| HUD element                  | Look and size                                          |
| ---------------------------- | ------------------------------------------------------ |
| Dock button                  | 250 × 48 points, in the action dock beside the prompt. |
| Pass-on button               | 48 points high, stacked with the dock buttons.         |
| Icon button (log, bug, undo) | Round, 44 points across.                               |

The **game menu** is an Amethyst card over the shaded table, the same 5∶7 card
as the main menu. The player opens it with the gear at the edge of the table on
a desktop, or the Menu button on a phone. Its **Settings** action opens the
Settings page described above. The foot of the card holds one small line of dim
text with the first seven characters of the build's commit.

Some marks stay Arena's, not Amethyst's, because players read them as game state
rather than as chrome: the gold outline of a picked card, the cyan `playable`
outline, the `gold` and `cyan` marks, and the `stat-*` tokens that color power,
toughness and loyalty. Do not recolor them to violet. The
[UI conventions](../ui-conventions.md) list each numbered exception.

### Choose a control by the decision

| Decision                  | Component    | Behavior                                                                                                                                                                |
| ------------------------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Do something              | Button       | The face lifts on hover or focus and sinks on contact. A disabled action stays readable and explains its unavailability without a hover.                                |
| Turn an option on or off  | Checkbox     | Use a 26-point square and a white check. The row toggles it once. The separate info button never toggles it.                                                            |
| Choose one named value    | Dropdown     | Use a 40-point field with a 7-point radius, the value on the left and a chevron on the right. Keep the field about 46% of the row.                                      |
| Adjust a continuous level | Slider       | Use a 7-point track, a 20-point thumb and a fixed-width percentage. Keep the readout steady as digits change.                                                           |
| Understand a setting      | Info button  | A circled i reveals one line of explanation under the row. Let the explanation wrap. A second activation closes it.                                                     |
| Reveal related rows       | Disclosure   | A chevron turns up when open. If a group closes around the focused item, return focus to the group heading.                                                             |
| Bind a command            | Binding cell | Wait for input from the selected device. Name any conflicting action in that context. Require a second press to take the binding. Cancel leaves the old binding intact. |

Use a 54-point minimum row height. Increase it for a wrapped label or enlarged
type. Keep the label in the left 50% and align the controls on the right. Keep a
narrow gap between the two columns. Use one dropdown for each of Quality Level,
FPS Limit, Resolution, Font Scale, Reduce Motion and Language. A repeated line
of segmented buttons makes the values compete with the labels.

![The Resolution dropdown opens within the Settings card. The field stays visible, with its current percentage checked in the list.](images/settings-dropdown.webp)

Align the popup with its field. Leave a 6-point gap and open below when it fits,
otherwise above. Keep it within the scrolling viewport. The nearest edge casts a
short shadow onto the covered rows. While open, the list owns input. An outside
press dismisses it without activating anything behind it.

**Full Screen** changes what Resolution means. Keep separate choices for the
full-screen render scale and the window size. Switching from 85% to a 1920 ×
1080 window and back restores 85%. Changing the field’s options must never send
focus to the top of the page.

Use the 5-point scrollbar thumb to show position and the fraction visible. Give
it a larger hit region. Fade the last few points of clipped content and show the
down chevron only while more content remains below. A click, a wheel, a drag and
directional focus all update the same scroll position.

### Unified buttons

Menus and the game screen share one rectangular button widget in
[`button.rs`](../../client/crates/kit_ui/src/widgets/button.rs). Every button
uses a `7 pt` corner radius (`size::FIELD_RADIUS`) and varies along three
explicit axes:

- **Tone (`ButtonTone`):**
  - `Primary`: violet gradient (`gradient::PRIMARY`, `#5d469c` middle stop,
    `color::PRIMARY`), lavender rim (`color::PRIMARY_RIM`, `#d6c5ff`), and
    `shadow::PRIMARY`. It marks the one expected action on a screen or dock, so
    a hovered or focused secondary button never turns violet.
  - `Secondary`: dark ink-blue gradient (`gradient::SECONDARY`, `#1a202d` →
    `#101520` → `#0b101b`, `color::SECONDARY`), silver hairline rim
    (`color::SILVER`, `#969db6`), and `shadow::SECONDARY`. Used for main menu
    actions and all non-primary buttons.
  - `Ghost`: transparent at rest with no border or shadow, lit on hover or
    keyboard focus.
- **Size (`ButtonSize`)**
  - `Large` is for navigation, including the main menu, Single Player and the
    in-game Menu. Each action takes at least 8.8% of the card height, with a
    40-point minimum on short cards. At 2560 × 1440 the buttons are about 100
    points tall. The 34-point main action label scales with the card and stays
    at least 21 points. Wrapped labels and larger text can increase the button
    height.
  - `Standard` keeps in-game buttons 48 points tall. The 24-point label shrinks
    to fit one line.
  - `Compact` lets dialog answers and form controls wrap. Their minimum height
    is 36 points on desktop and 40 points on phones.
- **Width (`ButtonWidth`)**. `Intrinsic` fits the label subject to a minimum
  width of 192 points for large and standard buttons and 132 points for compact
  buttons. `Full` stretches across the container without shrinking.

Disabled buttons render flat slate with dim type and queue nothing when pressed.
In the **action dock** at the bottom right of the table, every action button is
250 points wide and 48 points tall, with a 10-point gap between stacked buttons
and no panel behind them.

- The **pass-on button** is a button 48 points tall beside the turn button. It
  shows a glyph, and its caption sits under it. Neither takes room in the dock,
  so the turn button keeps the dock's corner and its width. The glyph stands 1.5
  points right of centre, because its ink leans left of its box.
- **Icon buttons**, such as the settings gear and the bug button in the corner,
  are 44-point discs of dark glass (`color::ICON_BUTTON`) with a faint blue-grey
  rim and a soft drop shadow (`shadow::ICON_BUTTON`). Card icon buttons and
  header marks share the same widget via `IconButtonStyle`.
- A button under the pointer brightens by `BUTTON_HOVER_BRIGHTNESS` (10%).

### Game menu

The gear (desktop) or **Menu** (phone) opens the game menu: an Amethyst card
over the table, which dims and stops taking input. It lists these actions, as
buttons the size of the main menu's, in order:

1. **Return to Game** closes the card.
2. **Settings** opens Settings over the game. Closing Settings returns to the
   game menu, with focus where it was.
3. **Log** and **Report bug** appear only on the phone, where the table has no
   room for their buttons.
4. **Concede** appears only while the game is not over. It never concedes at
   once. It replaces the list with a question, **Confirm Concede**, whose safe
   answer is back to the list. Focus starts on that safe answer.

Escape or the controller's cancel closes the question first and the card next.
The foot of the card holds one line of small, dim text with the first seven
characters of the commit the app was built from, with no label, and nothing if
the commit is unknown. Settings shows no build.

### Colours that stay Arena's

Vellum paints its own surfaces, but a few colours carry meaning that players
already know from MTG Arena, so they stay as they are.

- **A picked card's outline** is gold (`#e4a242`), the brightest frame on the
  table. It shows only while the card's zone is shown.
- **Mana** keeps the five colours of its symbols, in a pool and in a cost.
- **Stat colours** show a power or toughness against the printed number. A
  raised number is green, a lowered one red and a number that replaces a printed
  star blue. On a card's pale plaque they use the deep inks (`#0e7a2c`,
  `#c0141a` and `#1664a5`). On the dark surfaces they use the bright ones
  (`#6fe08a` and `#ff6a5e`).

## Input and focus

Keyboard and controller navigation are complete ways to play. Give every action
a stable identity, a readable name, a role, a current value where applicable and
a reachable target. A controller moves directly among those targets. Never ask
the player to steer a simulated pointer.

![The saved Resolution is 100%, marked by a check. A bright outline surrounds 85%, the value that Confirm would choose.](images/focus.webp)

**Focus answers “What will Confirm do?” Selection answers “What do I have
now?”** In the study, moving down once has put the ring on 85%. The field and
check still show 100%. Confirm moves the check to 85%, updates the field and
closes the list. Cancel keeps 100%. Either path restores focus to Resolution.
Both marks remain legible with bloom and particles disabled.

### Default actions

Read the current bindings from [the input map](../../data/client/input.json) and
the player’s overrides. The examples use Xbox positional names. When displaying
a binding, show the key or button the player actually uses.

| Intent                      | Keyboard                        | Controller                         | Pointer or touch                       |
| --------------------------- | ------------------------------- | ---------------------------------- | -------------------------------------- |
| Move focus                  | Arrow keys                      | D-pad or left stick                | Hover or touch the target.             |
| Activate                    | Return                          | South face button (A)              | Release on the same enabled target.    |
| Back out one level          | Escape                          | East face button (B)               | Dismiss the list or press ×.           |
| Change group                | Tab or Shift+Tab                | Right or left shoulder             | Scroll to the section.                 |
| Scroll the body             | Page Down or Page Up            | Right stick                        | Use the wheel, thumb or vertical drag. |
| Open Settings from the menu | Focus Settings and press Return | Menu or focus Settings and press A | Press Settings.                        |

- **One owner.** The most recent deliberate input controls the highlight.
  Keyboard or controller navigation draws one pale continuous ring with a violet
  halo. A centered light replaces the pointer glint. Ignore stick drift and a
  parked cursor. Actual pointer movement hides the ring. A touch lights its own
  contact. Remember the last valid focus for return.
- **Travel.** Up and Down visit the next enabled control in reading order. Left
  and Right reach the info button or the other binding cell in the row. Group
  jumps move between sections, including the header. Make Close and desktop Quit
  reachable. Keep Quit out of the ordinary downward path through the actions.
  Reveal the whole focused row before it can disappear behind a fade.
- **Editing.** In a dropdown, Up and Down move the ring only. On a slider, Left
  and Right adjust by
  [five percentage points](../../client/crates/kit_ui/src/widgets/slider.rs) per
  step and a held input repeats. Up and Down leave the slider. On touch, lock to
  a horizontal drag only after it wins over vertical scrolling. An interrupted
  drag releases capture.
- **Scope.** A sheet owns navigation until dismissed. An open list or binding
  capture takes precedence over the sheet. Cancel unwinds one level per press.
  Returning to the menu restores the action that opened the page. If an action
  disappears, choose its nearest enabled neighbor.
- **Help.** The desktop exit icon shows “Quit Game” on hover or focus. Keep the
  tooltip out of the focus order. Give the button that same accessible name even
  while the tooltip is hidden. Essential information belongs in the row or its
  explanation.

### A complete path with no pointer

From Single Player, move down twice to Settings and confirm. Start on Auto Tap.
Jump to the next group to reach Quality Level, then move down through FPS Limit
and Full Screen to Resolution. Open the list and move down once. Cancel twice.
The first cancel discards the highlighted value. The second closes Settings and
restores focus to the Settings button on the main menu. The same path works with
arrows, Tab, Return and Escape or with the D-pad, right shoulder, A and B.

## Rendering in Vellum

Keep one logical layout for rendering, picking and focus. The
[flat layer](../vellum-3d.md#the-flat-layer) supplies identities, text bounds,
clipping and input. Project its rectangles to the menu plane for the depth,
lighting and shadow passes. Keep the screen-space press rectangle fixed through
a lift. Particle quads, bloom, reflections and drop shadows never receive a hit.

- The [card](../../client/crates/kit_ui/src/widgets/amethyst.rs) fits the safe
  area. [Menu navigation](../../client/crates/app_client/src/client/menu.rs)
  restores the opener and scroll position. The
  [Settings views](../../client/crates/app_screens/src/screens/settings/view)
  share actions and persistence with the in-game sheet.
- A [menu face](../../client/crates/kit_frame/src/frame/menu.rs) records the
  clipped box, material, elevation and state separately from its text. Adjacent
  controls can draw together. A popup still paints above earlier labels.
- [Baseline](../../client/crates/vellum_render/src/menu.wgsl) computes the
  contact shadow and rim analytically.
  [Enhanced](../../client/crates/vellum_render/src/enhanced/menu.wgsl) uses
  depth shadows, a cool key and a local light. Bloom combines the emitted light
  before the renderer draws crisp text, checks and icons. Both
  [graphics tiers](../vellum-3d.md#the-baseline-tier) keep the same targets. A
  live game frame supplies no menu faces or light.

## The game

Amethyst also draws the controls that float over the table during play. The
table itself keeps Arena's look, so only buttons and cards of the interface are
Amethyst's.

### Button tones and surfaces

Both menu cards and the game table render buttons from the same `ButtonTone`,
`ButtonSize`, and `ButtonWidth` definitions, with the `7 pt` `FIELD_RADIUS` and
unprefixed design tokens (`color::PRIMARY`, `color::PRIMARY_RIM`,
`color::SECONDARY`, `color::SILVER`, `gradient::PRIMARY`, `gradient::SECONDARY`,
`shadow::PRIMARY`, `shadow::SECONDARY`).

- `ButtonTone::Primary` uses the violet gradient under a pale lavender rim for
  the action a prompt expects, such as Keep 7 at the mulligan or Submit.
- `ButtonTone::Secondary` uses the near-black ink-blue gradient under a silver
  hairline rim (`color::SILVER`). Hovering lifts it toward `color::BUTTON_HOVER`
  under a brighter rim, so it never turns violet like the primary button.
- `ButtonTone::Ghost` is transparent at rest and lights only on hover or focus.
- Disabled buttons are flat slate with dim type.

Focus still reads on a violet button because the focus ring is not its rim. The
ring is a lavender border at least the border-width token wide, inside the
button's box, and it is wider than the hairline rim. The ring appears only while
keyboard or controller navigation is active, and moving the pointer hides it.

### Card surfaces vs table surfaces

Menu cards opt buttons into a lit card surface with
`.surface(MenuSurface::Button)`. Action and icon buttons over the table default
to `Element::table_surface(MenuSurface::Button)`:

- **Enhanced** draws each as a lit face floating over the table: an analytic
  contact shadow that widens with elevation, the pointer's light, a lift on
  hover and a sink on press, and the ripple of a press. Both Enhanced and
  Baseline paint `Secondary` buttons with `color::SECONDARY` (`#101520`) and
  `Primary` buttons with `color::PRIMARY` (`#5d469c`).
- **Baseline** draws table-surface buttons with ordinary flat paint, with no lit
  face and no light. A Baseline table at rest requests no frames for its
  buttons.

Nothing on a button moves on its own. A frame is requested only while a face
rises, sinks, ripples or follows the pointer, and with Reduce Motion on, hover
and press resolve at once.

### The game menu and Settings

The gear on a desktop and the Menu button on a phone open the **game menu**, a
5∶7 Amethyst card titled Menu over a dimmed table. It lists Return to Game,
Settings, Log and Report bug (on a compact window only) and Concede, which is
absent once the game is over, as `Large` navigation buttons like the main
menu's. Concede turns the card into a question. Its safe answer, Back, takes the
focus first. The foot shows the build's short commit.

The card is modal: it takes every press, and priority shortcuts do nothing while
it is open. Escape and the controller's cancel put the concede question away
first, then close the card. Settings is the same scrolling card as the main
menu's, built once with no branch on the screen. Closing Settings or a bug
report returns to the game menu with focus on the action that opened it.

### Colours that are Arena's

Four things on the table are not Amethyst's, because they copy Arena. Do not
restyle them to the palette.

- **Picked and eligible outlines.** Eligible cards have a cyan outline and
  picked ones a gold outline.
- **Attack and block lines**, the arrows that join creatures, and the green and
  red outlines of friendly and hostile targets.
- **The turn glow** on a player's life orb: orange on the viewer's orb and blue
  on the opponent's, with its pale gold rays for the player who must decide.
- **Effects**, the light and smoke of spells, damage and counters. Their colours
  come from the effects palette, not from Amethyst's violet.

The [UI conventions](../ui-conventions.md) list each with its exceptions.

## Review a menu

| Exercise                                                                                           | What to look for                                                                                                              |
| -------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| Leave it alone for ten seconds, then move the pointer slowly along a bevel.                        | Particles drift from the first frame. The reflection follows the pointer. The letters and hit area stay put.                  |
| Press, slide off, release, then press again before it settles.                                     | The shadow follows the face. The canceled press does nothing. The second press acts once.                                     |
| Navigate from the first action to Resolution using only the keyboard, then repeat on a controller. | The ring survives scrolling and group changes. Cancel dismisses the options first, then the sheet. Focus returns to Settings. |
| Open the last visible dropdown and rotate a phone with enlarged text.                              | The card stays 5∶7. All options remain reachable. No two controls compete for the same touch.                                 |
| Swap input devices with a list open, then disconnect the controller while pressing.                | Only one target has focus. A lost release never commits a value or leaves a stuck press.                                      |
| Compare both tiers with Reduce Motion on, then off.                                                | Static marks identify focus and selection in both. Motion resumes without a burst. Shadows stay on the same side.             |

Use a still for proportions, a timed sequence for light and depth, and a
complete input path for reachability. A beautiful first frame cannot show
whether a player can close the last dropdown and find their way back.
