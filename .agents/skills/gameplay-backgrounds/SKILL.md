---
name: gameplay-backgrounds
description: Design, build, or review reactive 3D gameplay backgrounds for Vellum. Use for a new setting from scratch or a theme, in-game concept art, physical materials, scenery that makes room for cards, and interactive tabletop props.
---

# Make a place worth spending an hour in

Start with a feeling the player should have midway through a long game.
Describe where the cards rest, what lights that surface, and what lives or
moves there. Give the movement and sounds a cause in that place. Scale,
palette, and setting can change completely between scenes. Leave earlier
backgrounds out of the art direction.

By default, take a new background all the way to playable 3D. Honor a narrower
request for concepts, a revision, or a review. For work on an existing scene,
start at the relevant step and keep the qualities the user wants to preserve.

## Compare two directions on the same midgame

1. Use the [client skill](../client/SKILL.md) to find an ordinary midgame with
   permanents on both sides, a visible hand, and room to see the table. Try
   `just client info late-game` and pick a middle view. Draw it with
   `just client png late-game --at view:<n> --scale 2 --tier enhanced --tree`
   using the chosen view number. Open the picture and check the composition.
2. Use `$imagegen` for two separate edits of that same original capture. With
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
   sustained atmosphere over spectacle. Explain the pick and proceed. If
   neither works, revise the specific weakness with ImageGen and compare again.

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
extending it. Explore the other layouts and motion in 3D.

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
- Let one physical idea do several jobs. For example, reeds might bend away
  from the cards, trace a boundary between seats, and spring back with a
  rustle when brushed. Find the equivalent in the chosen setting.

## Reward idle hands

Let gameplay and UI handle input first. On an otherwise unused click or tap,
sound the material at the point of contact. Give at least one discoverable
prop a repeatable response. Let successive touches add momentum, then let it
dissipate. Keep a toy reachable on a busy board. Bound motion and overlapping
sounds so rapid tapping stays pleasant. Respect sound and reduced-motion
settings. Keep these effects local to presentation and independent of game
decisions and randomness.

## Put the scene in play

Register the finished scene under a stable name in the random rotation.
Keep the same draw throughout a match, including sideboarding and resume.
Keep existing scenes available. Use the developer console to select the new
scene for inspection and restore automatic selection afterward. Check the
available commands first. If rotation is still unavailable, use the client's
current scene selection path and flag the missing integration.

## Play it back

Use `just client tree`, `png --scale 2`, `film` and `check` on recordings and
stories. Open the captures. Inspect matching moments in Baseline and
Enhanced on desktop and phone, including portrait and landscape. Preserve the
light direction, material distinctions and atmosphere within each tier’s
rendering budget. Check reduced motion and the pregame view too.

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

Show the chosen concept beside the matching client view and include a short
film of the reaction. State what changed in translation and what remains
unverified. Keep run output out of version control.
