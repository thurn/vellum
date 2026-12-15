---
name: gameplay-backgrounds
description: Revise and review Vellum’s 3D tabletop while keeping cards and controls legible.
---

Both graphics tiers draw the clockwork table in `client/crates/vellum_render/src/enhanced/observatory.rs`. The mesh lives in `observatory/model.rs` and the finishes in `observatory.wgsl`. The glass closes the depth buffer at the play surface. Keep raised parts below it so cards can cross the mechanism.

Use `just client tree` on a crowded combat frame, an early Dandân turn and a view with a spell or ability on the stack. Leave room for full rows and hands, both kinds of piles and the lower-right prompt. Only resting battlefield cards request space from the panels. Test a drag across both windows as well as a growing row.

Use `just client png --scale 2` with `--tier baseline` and `--tier enhanced` to inspect the same moment on desktop and phone. Baseline uses contact shadows and stays still at rest. Enhanced adds the shadow map and ambient clock. Check both orientations, the menu before a game starts and the reduced-motion setting.
