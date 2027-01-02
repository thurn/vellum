# Nebula design studies

Start with [Nebula Menus](menus). It puts the current Multiplayer experiments
and the in-game prompts in one macOS app. The studies are local Swift and Metal
mockups. They simulate presses, invite entry and screen changes. They never
create a lobby, send an invite or play a game.

**These prototypes are temporary.** At the end of design iteration, we will
migrate the Vellum client to the new Nebula design system. As part of that
migration epic, we will delete the entire `prototypes/nebula/` directory,
including all five prototypes, their shaders, build script and this README. The
epic is complete only when the client implements the chosen behavior, its own
checks cover it, and the prototype code has been removed. Keep the shipping
client independent of this directory.

## Where the design stands

The preferred primary action is the original **Pulsar**. Stars and ribbons of
purple light move behind the label. A press bends the field around the point of
contact and sends a ripple across the button. The lettering and rim stay in
place as the wave passes.

- **In play.** Matching points work best in a stack. The current mockup gives
  Decline and Mulligan a slower, pearly Opal sky above the brighter Take Action
  and Keep 7 buttons. Both actions respond to a press. The rectangular hit
  targets include the cut corners and leave the gap between buttons clear. Opal
  is a candidate. The secondary palette and amount of trim are still open.
- **Multiplayer.** Both layouts try a restrained rounded rectangle with one fine
  edge, a slower starfield and the same press ripple. In **Direct**, Host game
  starts lit. Type an invite to move the emphasis to Join game. Clear it to
  restore Host. Rejoin cygnus stays one click away. In **Selector**, choose a
  row to change the single action at the bottom. Rejoining takes an extra click.
  Neither layout is final.
- **Still to decide.** Compare the menu layouts and the full and calmer effects
  at gameplay size. The studies explore one button family and a few screens.
  They do not yet define the complete component set, typography, spacing,
  accessibility behavior or motion rules for each client platform.

## Build and try it

Use an Apple Silicon Mac running macOS 14 or later with the Xcode command line
tools. From the repository root, build the current study and run its offscreen
checks with this command.

```sh
ignite run -- prototypes/nebula/build.command menus --check
```

Open `out/nebula/Nebula Menus.app` in Finder to interact with it. The first
build also builds the original Buttons study to draw the shared icon. The apps
compile their Metal shaders at runtime. Generated files stay under the ignored
`out/` directory.

- Use **1** through **4** for Direct, Selector, In play and Opening hand when
  the invite field is unfocused. Any nonblank text works as a sample invite.
- Leave **Preview match** on to follow a menu action into the mock match.
  **Esc** returns to the menu. Turn the preview off to repeat a press in place.
- **Space** replays the primary ripple. **Shift-Space** replays the in-game
  secondary. **Pause**, **50% calmer** and **Match trim** let you compare the
  motion and edges.

## Recover an earlier study

The folders preserve separate versions so the next experiment can change without
moving the baseline. Use the folder name in place of `menus` above, or use `all`
to rebuild and check every study.

| Study                      | App                | What to compare                                                            |
| -------------------------- | ------------------ | -------------------------------------------------------------------------- |
| [buttons](buttons)         | Nebula             | Veil, Eclipse and Pulsar on their own, in menus and in play                |
| [multiplayer](multiplayer) | Nebula Multiplayer | The three shaders in the original Host game layouts                        |
| [pairings](pairings)       | Pulsar Pairs       | Matching points, mixed shapes and clipped corners, stacked or side by side |
| [duets](duets)             | Pulsar Duets       | Opal, Aurora and Rose gold paired with the original Pulsar                 |
| [menus](menus)             | Nebula Menus       | Direct and Selector alongside the current in-game pair                     |

The early Multiplayer study draws stand-ins at the original button positions
when the two local screenshots are absent. For an exact comparison, set
`NEBULA_REFERENCES` when running its executable to the absolute path of a
directory containing `Panel.png` (1296 × 1758) and `Screen.png` (3456 × 2232).
Hold Option in the Panel or Desktop view to see the reference. Keep screenshots,
builds and recordings out of Git.

## Continue iterating

Start in [Interaction.swift](menus/Interaction.swift) for screen state, hit
targets and timing, [Lobby.swift](menus/Lobby.swift) for Multiplayer, and
[Scene.swift](menus/Scene.swift) for the mock table. In
[Nebula.metal](menus/Nebula.metal), `menuGlass` draws menu actions, `nebula`
colors the in-game sky and `disturb` controls the shared ripple.

[Capture.swift](menus/Capture.swift) drives the same renderer offscreen. After
building, these commands export the menu and match states without a window.

```sh
mkdir -p out/nebula/stills
ignite run -- "out/nebula/Nebula Menus.app/Contents/MacOS/Nebula" --proof out/nebula/stills
```
