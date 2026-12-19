---
name: gameplay-backgrounds
description: Design, build, or review reactive 3D gameplay backgrounds for Vellum. Use for a new setting from scratch or a theme, in-game concept art, portrait and landscape layouts, resolution changes, physical materials, and scenery that responds to cards and touch.
---

# Make a place worth spending an hour in

Design the place through its reactions. What stays familiar as the screen
turns, four players sit down, a row fills, the board clears, or a player
taps the edge? What moves, and what in this world makes it move? Find one
physical idea that connects those answers and creates a feeling worth
returning to throughout a long game.

For example, a pool might have a waterline that follows the available shore.
A portrait view reveals a deeper inlet. A wide view shows more shoreline. Reeds
trace the shallows between seats, bend away from settling cards, and spring
back with a rustle when brushed. The reflected light ties the views together.
Invent the equivalent for the brief. Scale, palette and setting can change
completely between scenes. Leave earlier backgrounds out of the art direction.

By default, take a new background all the way to playable 3D. Honor a narrower
request for concepts, a revision, or a review. For work on an existing scene,
start at the relevant step and keep the qualities the user wants to preserve.

## Compare two directions on the same midgame

1. Use the [client skill](../client/SKILL.md) to find an ordinary midgame with
   permanents on both sides, a visible hand, and room to see the table. Try
   `just client info late-game` and pick a middle view. Draw the same moment
   in desktop, portrait phone and landscape phone layouts using the commands
   below. Open all three. Find the exposed edges and see where the same
   cards need different amounts of space.
2. Use `$imagegen` for two separate edits of the same desktop capture. With
   a theme, explore two different interpretations of it. With no brief, invent
   two distinct places. Vary the physical setting, the quality of the light,
   and how the place yields to play. Make the difference visible at play size.
3. Tell ImageGen to replace the entire environment, including the old border,
   props and illumination. Keep the camera, crop, card faces, positions,
   orientations, hands, piles, prompts and controls. Describe the surface at
   card scale, how it catches the light, which parts have already moved aside,
   and what invites touch at the edge. Ask for the whole playable screen.
   Reject invented UI or changed game layouts. Minor lettering drift is fine
   for a concept. Judge actual legibility in the client.
4. Show both pictures. Look first at the decisions the player has to make.
   Can you pick out a tapped card, a target and the next action immediately?
   Then look between the cards. Which place would you still enjoy when the
   novelty wears off? Name the specific qualities that make it work. Favor
   sustained atmosphere over spectacle. Describe one reaction in each place
   from the first movement through its return to rest.
5. For each direction, point to where its defining features and toy can live
   on the two phone captures. Explain how the scene opens up on an ultrawide
   display and what survives a crowded portrait game. Choose and proceed. If
   neither works, revise the specific weakness with ImageGen and compare again.

## Compose for a changing window

Use the same recording, seat and moment throughout. For example, set `n` to
the chosen view number and run these from the build tree.

```sh
just client png late-game --at "view:$n" --layout desktop --size 1600x900 --scale 2 --tier enhanced --tree
just client png late-game --at "view:$n" --layout phone --size 375x647 --scale 1 --tier enhanced --tree
just client png late-game --at "view:$n" --layout phone --size 667x375 --scale 2 --tier enhanced --tree
```

- Build from the visible table plane, seat regions, card scale and safe
  insets. Keep the play surface continuous out to every corner. Anchor props
  to features of the place and derive their hit areas from the same projection.
- Compose portrait and landscape deliberately. In portrait, find room along
  the exposed edges between hands, piles and controls. In shallow landscape,
  use the extra width. On ultrawide, reveal more of the place. Let secondary
  details recede or regroup to keep the toy easy to touch. Preserve
  proportions, texture scale relative to cards, and the source of the light.
- Fit intermediate sizes continuously. A stretched surface, a clipped focal
  point, repeated strips at the sides or empty margins signal a composition
  problem. Rework the arrangement. A change in pixel density alone should
  leave the composition and touch locations in logical points unchanged.

## Prove the atmosphere in the client

Finish one representative area first, from the surface under a real card out
to a sculpted detail at the edge. Build real geometry for silhouettes and moving
parts. Use physically based shading. Give materials believable scale, relief,
roughness, and reflectance. Match the direction of cast shadows and the
softness of contact shadows to the light and the height of each object.
Keep the concept image as a reference outside the build.

Render the same view as the mockup. Compare at play size. Where does the
light pool? Can you tell the materials apart by how they handle that light?
Does the card sit convincingly on the surface? If the result feels flat,
adjust geometry, lighting, materials, or the idea and look again before
extending it. Render this same area in both phone orientations and at
`5120x1440` before finishing the scene. Check that the material, lighting
and response still read at each size. Resolve a weak composition here.

## Choreograph the space

- Derive the composition from the client's seat regions and pile locations.
  In 1v1, establish the relationship between the two sides. In desktop
  four-player Commander, carry the same boundary motif through four
  equally sized play spaces. Follow the visible pair on the phone pager.
  In Dandân, compose around the shared library at middle left and its piles.
  Keep decoration visible along the edges even at maximum density.
- Let 3D features extend into empty play space at the start. Only
  the resting footprints of committed battlefield cards drive local retreat.
  Make room smoothly as soon as placement is committed. Leave distant areas
  undisturbed. After cards leave, wait for the layout to settle and let
  the scenery return gradually. Handle a reversal mid-motion without a jump.
- Drags, previews, hands, the stack, and controls never request clearance.
  Keep them readable and free to cross the scene. Other visible events can
  inspire subtle cues if they suit the place. A spell might warm a reflection
  for a moment. It cannot push scenery aside or compete with a game effect.
- When the window resizes or rotates, recompute placement and clearance
  together from the new layout. Preserve the scene, ongoing motion and toy
  state. A new projection of the same cards should never replay their arrival
  or send a wave of retreat across the board.

## Reward idle hands

Let gameplay and UI handle input first. On an otherwise unused click or tap,
sound the material at the point of contact. Give at least one discoverable
prop a repeatable response. Let successive touches add momentum, then let it
dissipate. Keep a toy reachable on a busy board. Bound motion and overlapping
sounds so rapid tapping stays pleasant. Respect sound and reduced-motion
settings. Keep these effects local to presentation and independent of game
decisions and randomness.

## Put the scene in play

Register the finished scene as a `TableScene` in `TABLE_SCENES`
(`client/crates/kit_base/src/table_scene.rs`) under a stable name, and build it
for that name in `Renderer::build_table`
(`client/crates/vellum_render/src/renderer.rs`). Keep existing scenes
registered. Each game draws one scene when it starts, from its replay file's
name, so resume and tier changes keep it. A recording shows the first scene.

Select the new scene for inspection with `--background <name>` on
`just client tree`, `png` and `film`. In a running app (`vl console`),
`background list` shows the names, the scene on screen and the one drawn for
the game, `background <name>` switches to that one, and `background auto`
restores the drawn one. `every_table_scene_draws_in_both_tiers` in
`client/crates/vellum_render/tests/all/tabletop.rs` draws every registered scene
in both tiers.

## Play it back

Run `just client test <prefix>` for the affected recordings across the window
matrix in [the client profiles](../../../data/client/profiles/). Check motion
with `just client check` and `film`. Layout checks cannot judge the scenery.
Open matching PNGs in Baseline and Enhanced. Preserve the atmosphere within
each tier’s rendering budget. Check reduced motion and the pregame view too.

- Compare sparse and crowded views at the three sizes above, on a tablet
  (`1180x820@2`), on a tall phone (`430x932`) and at `5120x1440`. Try a size
  between profiles. At `1920x1080`, compare `--scale 1` and `--scale 1.25`.
  Look for seams, shimmering highlights and lost material detail.
- Exercise a resize and a rotation back and forth in the same live client
  state, headlessly. Change size mid-reaction and tap again after the change.
  Check for jumps, stale shadows and misplaced hit areas. Use a
  [table story](../../../client/crates/game_probe/AGENTS.md) with `safe`
  insets to keep the toy clear of cutouts. For a headless resize example,
  see how [game_compact.rs](../../../client/crates/app_client_tests/tests/all/game_compact.rs)
  sends successive `surface` inputs to one client.
- Follow sparse play through a growing row and a board wipe. Watch the
  transition, including the pause before scenery returns. Drag and preview
  across the same area and put a spell on the stack with positions unchanged.
  Check that nothing retreats and that cards, arrows and prompts stay clear.
- Try `combat-attackers`, `commander-pod-4`, a `pager-*` story and
  `shared-piles-crowded`. Check the seams between seats and the space by the
  shared deck. Check edge details at the narrowest size.
- Replay single and repeated taps, including attempts over a card and a
  control. Check the motion through rest and the sound cues in
  `Frame::sounds`. Verify that gameplay wins every contested input.

Show the concept beside the matching client view, the same moment in portrait
and landscape, and a short film of the reaction. Report the sizes and scales
checked, what changed in translation and what remains unverified. Keep run
output out of version control.
