---
name: gameplay-backgrounds
description: Create, revise or review reactive 3D gameplay backgrounds for Vellum. Use for stylized in-game concepts, physically based materials, interactive props and scenery that makes room for cards across game formats and screen sizes.
---

# Start with reactivity

Design a small, stylized 3D world that makes room for a game of Magic. Use
a card as the measure of size. Aim for the charm and clarity of a miniature
game environment, with simple silhouettes, sculpted edges and quiet surfaces
under the cards. Avoid photorealistic concept art. Put the realism in how
materials catch light, how objects carry weight and how they move. Invent
the place for each brief. Leave the prototype out of the art direction.

**Describe the scene in motion before asking for pictures.** Give each
direction a rule the player can see at work. What holds things up? Why
would a card move them? What brings them back? How can a tap play with
the same forces? A spell can change the physics. Show its effect even
while the player is idle.

By default, show two in-game concepts, recommend one and proceed to a
finished, playable 3D background. For a concept-only request, stop after
the comparison. For a revision or review, apply the relevant steps to the
existing scene and preserve the qualities the user wants to keep. When
the user is still exploring the look or rejects a concept, stay with
concept art. Show revised pictures that address the feedback before
moving on to implementation.

## Decide what reacts and why

**Lay out the playable surface first.** Trace the full footprint of every
resting card and pile on the table plane, including the libraries in the
corners. What bears the weight of each stack? A deck needs a surface under
its whole bottom card. Keep ledges, holes and drops outside those footprints.
If a deck needs a shelf, show how the shelf joins the rest of the scene.
The spell that lifts scenery does not also hold up the game pieces.

For each concept, trace a row growing from one card to a full battlefield,
then clearing. Do this before settling on the composition.

- **Separate fixed scenery from moving pieces.** Keep obstacles clear of
  future card positions. A nailed mat stays put. A pillar needs a visible
  mechanism or force to move. If everything interesting is fixed at the
  edges, rethink what occupies the open board.
- **Trace each moving group.** Name its support or suspension, its starting
  place, the path it takes, where it fits at full occupancy and what draws
  it back. Account for the space it leaves behind. Check that all the pieces
  can fit at once, including beside shared piles and on a narrow phone.
  Avoid solving collisions by shrinking, fading or sliding props offscreen.
- **Keep the place recognizable when crowded.** Identify what stays visible
  at the rim and where the player can still reach the toy.

For example, a spell suspends loose stones above intact paving. The gap
between each stone and its shadow shows the lift. A settling card pushes
nearby stones into tighter orbits around crystals at the rim. A tap speeds
up one orbit. As it slows, the stones stay clear of the card. When the
card leaves, their orbits widen again.

Every scene responds to cards, layout and touch. Add atmospheric cues where
they enrich the setting. Keep automatic reactions subtle enough that players
can follow a spell or attack without looking away.

| What changes | How the place responds |
| --- | --- |
| Battlefield occupancy | Begin with more 3D scenery extending into open play space. As cards settle, nearby features smoothly make room. Keep decorative elements at the edges even on a full board. |
| Game layout or window shape | Recompose the same place around the visible seats, piles and usable edges. Preserve its identity through rotation, resizing and changes in player count. |
| A deliberate click or tap | Let players hear what they touched. Give them at least one physical object they can play with repeatedly, even late in a game. |
| Optional game cues | Combat might stir the water. The light might shift toward the active player at the start of a turn. A visible permanent might attract motes, or a spell on the stack might tint a reflection. Choose cues that belong together. |

**Only committed battlefield positions make scenery move aside.** Use the
cards’ intended resting footprints. Start local motion when placement is
committed. Leave distant areas undisturbed. After a board wipe or a smaller
change, let the layout settle before gradually reclaiming space. Reverse
smoothly if another card arrives. Drags, previews, hands, the stack and
controls never request clearance. Keep them readable as they cross the scene.
An atmospheric cue never changes how much space a card gets.

## Compare two directions in a real game

Use the [arena-video skill](../arena-video/SKILL.md) to look at a few
gameplay frames for scale, camera angle and the balance of detail between
the edges and the play surface. Give the scene its own visual identity
and its own reason to react to cards.

**Put the game camera in both image prompts.** Ask for a stylized miniature
3D environment viewed from the supplied game camera. Describe the surface
that continues under each pile, the size of the main props relative to a
card and which faces the camera can see.
Place every prop in the same perspective as the cards. Show where it
touches, overlaps, grows out of or floats above another surface. Give
cards and props a common light direction and shadows that reveal height.

Reject camera-facing cutouts, decorative borders drawn over the view and
objects that each present their best side to the player. From above, an
upright crystal shows mostly its tip and a foreshortened shaft. A leaning
one exposes more of its side. Its base can disappear behind a nearer rock.
Use this test on the corners and the toy as well as the central props.

1. Use the [client skill](../client/SKILL.md) to find a plausible midgame
   with permanents on both sides, a hand, controls and enough exposed table
   to see the setting. Try `just client info late-game`. Set `n` to a middle
   view number. Open the same moment in all three captures below.
2. Use `$imagegen` for two independent edits of the **same desktop capture**.
   Given a theme, explore two interpretations. With no prompt, invent two
   places. Vary the physical setting, light and way the scene responds to play.
3. Ask for the whole screen as the player would see it. Replace the entire
   environment, including the old border, props and lighting. Preserve the
   camera, crop, card faces, positions, tapped orientations, hands, piles,
   prompts and controls. Show which features have yielded to the cards and
   what invites touch. Reject invented UI and changed layouts. Minor lettering
   drift is acceptable in a mockup. Verify legibility in the client.
   **Inspect every pile before showing the picture.** Follow the corners of
   its bottom card to the surface and check the contact shadow. If a deck
   floats over a drop, straddles a rim or intersects a prop, redraw the
   environment around the unchanged game layout.
4. Show both pictures at play size. Can you immediately read the board and
   find the next action? Point to a specific object in each picture and
   describe what the next card would do to it through its return to rest.
   Show a sparse and a crowded study of the same place if the path or
   destination is hard to picture. Explain where the toy fits on phones.
5. **Choose for sustained atmosphere.** Name the particular light, material
   contrast or composition that makes the stronger place worth returning to.
   If neither is compelling, or the winner has an unresolved visual problem,
   refine one thing at a time with ImageGen. Treat an impossible viewpoint
   or an unexplained move as unresolved. Keep the game state fixed.
   Compare again until the direction works. Explain the recommendation.
   For a playable background, carry the chosen direction into 3D once the
   concept addresses the brief and the user's feedback.

```sh
just client png late-game --at "view:$n" --layout desktop --size 1600x900 --scale 2 --tier enhanced --tree
just client png late-game --at "view:$n" --layout phone --size 375x647 --scale 1 --tier enhanced --tree
just client png late-game --at "view:$n" --layout phone --size 667x375 --scale 2 --tier enhanced --tree
```

## Compose one place for every layout

Use the client’s visible table plane, seat regions, pile positions, card
scale and safe insets. Check these compositions while building the first
3D area. Judge each view at its actual play size. Check both the base and
the height of each pile as it grows. Allow room for the full stack and for
nearby props to pass without clipping it, even midway through a retreat.

- **1v1.** Show how the two sides meet through the setting itself. Carry
  that boundary through a sparse opening and a full combat step.
- **Commander.** Make four equally sized play spaces visually distinct on
  the desktop grid using the same boundary motif as 1v1. On the phone pager,
  frame the visible pair and keep the opponent selector clear.
- **Dandân.** Extend the supporting surface under the shared library at
  middle left and its neighboring piles. Keep their full area usable as
  cards move between them.
- **Portrait and landscape.** Find room at the exposed edges between hands,
  controls and piles in portrait. Use the extra width in shallow landscape.
  Reposition or simplify secondary details to keep the toy reachable.
- **Tablet, desktop and ultrawide.** Reveal more of the world as space opens
  up. Cover every corner at intermediate sizes too. Avoid stretched surfaces,
  clipped features, repeated side strips and empty margins. Preserve material
  scale relative to cards. Pixel density alone must leave composition and hit
  locations unchanged in logical points.

On resize or rotation, recompute placement and clearance together. Preserve
ongoing motion and toy state. Reprojecting the same cards must never replay
their arrival or trigger a wave of retreat.

## Prove the atmosphere in 3D

Finish one representative area first. Include a real card, a pile and
the full path of a nearby prop as it makes room and returns. Use real
geometry for silhouettes and moving parts. Orient them in world space.
Build realistic materials with physically based shaders. Give each surface
believable relief, roughness and reflectance. Let cards and scenery share the
light. Cast shadows should agree in direction, and contact shadows should
soften as objects lift. Keep the concept image outside the build.

Compare the client with the chosen mockup at the same moment and play size.
Does the card sit convincingly on the surface? Can you distinguish materials
by how they catch the light? Film the prop moving aside and returning.
Check how its visible faces, overlaps, highlights and cast shadow change
together. Resolve perspective problems in the game camera without turning
the mesh to face the viewer. Render both phone orientations and
`5120x1440` too. If the scene feels flat or loses its atmosphere, revise
the geometry, shaders, lighting or composition and compare again before
building out the rest.

## Reward idle hands

Give gameplay and UI first use of every input. An unused click or tap on bare
scenery should sound like contact with that material. Make a toy discoverable
through its shape and placement. For example, a tap spins a wheel, another
adds momentum, and friction brings it to rest. Allow a more pronounced local
response to deliberate play. Bound motion and overlapping sounds so repeated
taps stay pleasant. Project hit areas with the moving props. Respect audio
and reduced-motion settings. Keep effects local to presentation and independent
of game decisions and randomness.

## Put the scene in play

Register a stable `TableScene` name in `TABLE_SCENES` in
`client/crates/kit_base/src/table_scene.rs`. Keep existing scenes available.
Make `Renderer::build_table` in `client/crates/vellum_render/src/renderer.rs`
construct the correct scene for each name. While the renderer has only one
scene type, extend the drawing and lighting paths to handle the new geometry
and materials. Verify that switching names actually changes the picture.

Include the scene in random rotation. Keep one draw throughout a match,
including sideboarding and resume. The client currently runs standalone games
and draws from the replay name. Recordings default to the first scene.
**Pass `--background <name>` to each `just client tree`, `check`, `png` and
`film` command when inspecting the new scene.** For example, set `scene` to
the registered name and run the check and film on the same recording.

```sh
just client check combat-attackers --background "$scene" --tier enhanced
just client film combat-attackers --background "$scene" --tier enhanced --from start --to end
```

In `vl console`, use `background list` to see
available names, `background <name>` to switch and `background auto` to
restore the draw.

## Verify what the player sees and hears

Run `just client test <prefix>` on affected recordings across the
[window matrix](../../../data/client/profiles/) for layout faults. Run
`every_table_scene_draws_in_both_tiers` in
`client/crates/vellum_render/tests/all/tabletop.rs` for rendering coverage.
Open matching PNGs and films of the selected scene in Baseline and Enhanced.
Check the pregame view and reduced motion. Compare work per frame with the limits
in `data/client/budgets.json` using `just client gate --json`. Report which
scene the gate exercised. A pass on the default table leaves a new scene’s
performance unverified.

- Compare sparse and crowded views at the three sizes above, `1180x820@2`,
  `430x932`, `5120x1440` and an intermediate size. At `1920x1080`, compare
  `--scale 1` and `--scale 1.25`. Look for seams, shimmer and lost detail.
- Rotate and resize the same headless client mid-reaction, then tap again.
  Check for jumps, stale shadows and misplaced hit areas. See the successive
  `surface` inputs in [game_compact.rs](../../../client/crates/app_client_tests/tests/all/game_compact.rs).
  Use [table story](../../../client/crates/game_probe/AGENTS.md) `safe` insets
  to check cutouts.
- Film a growing row and a board wipe through the return to rest. Hold
  battlefield positions fixed during a drag, a preview and a spell on the
  stack. Verify that nothing retreats and cards, arrows and prompts stay clear.
  Check any optional cues both when they start and when they end.
- Inspect `combat-attackers`, `commander-pod-4`, a `pager-*` story,
  `shared-verbs-piles` and `shared-piles-crowded`. Check boundaries, the shared
  deck and persistent edge details at the narrowest size. Trace the support
  under every pile again after rotation and at the widest size.
- Test the bare surface, repeated taps on the toy, a card and a control.
  Check sound cues in `Frame::sounds`, listen for repetition and clipping,
  and verify that gameplay wins every contested input.

Show the chosen concept beside the matching client view, the same moment in
portrait and landscape, and a short film of the reaction. Report tested sizes
and scales, what changed in translation and anything unverified. Keep run
output out of version control.
