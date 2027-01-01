# Review a family

All the family's builds have landed and each was judged alone. You look at films
from `staging` for what no single build can show:

- two mechanics that look alike;
- effects that pile up;
- a prompt that changed for cards outside the family.

1. Film the family in your tree, as step 1 of "Judge before you land" in
   [build.md](build.md) says. The records say which moments show each mechanic
   (`shown`). Add boards where several mechanics of the family act at once, and
   one card outside the family for each prompt the builds changed.
2. Start one new subagent with the Agent tool (`model: "opus"`,
   `run_in_background: false`). Give it the folder of films and the three points
   above, and no code, ticket or intent. Ask for each fault with its file.
3. File each fault as a repair ([SKILL.md](SKILL.md)) with its words. Arena's
   wording, prompts and order are never a fault. Fix nothing here.
4. End the landing or closing note with `review: <family>: <n> faults`.

# Test the critic

Run this after each change to [critic.md](critic.md). Make three packets as
"Judge before you land" in [build.md](build.md) says, outside the repository,
under folder names that don't say which is which. Give each to its own new Opus
critic with the two messages.

| Case | Vellum's films                          | Arena                | The critic must                  |
| ---- | --------------------------------------- | -------------------- | -------------------------------- |
| A    | `choice-x-wide`                         | `0VsYGs88NXA` 20:37  | fail nothing about the chooser   |
| B    | an attached Licid with a button to pay  | none                 | fail line 3 and name the button  |
| C    | `choice-ward-discard` without "Decline" | `kQSea5k5YQs` 9:54   | fail line 2 or 4 and ask for it  |

The Arena clips are `just video film <id> <mm:ss> --span 6 --fps 4 --width 640`.
Check each other fail against the films: a real fault of Vellum is a bug to
file, not a fault of the critic. Each critic answers differently, so after three
rounds keep the best page and record what it misses.

Build B and C in a throwaway worktree. Set `CARGO_BUILD_BUILD_DIR` to your
tree's `target` so that it shares the build cache, and leave `CARGO_TARGET_DIR`
unset.

- **B:** check out the parent of `feat: pay priority actions by clicking their
  object`. Apply the `priority-end-effect` board and its `fixtures.json` entry
  from `test: end a Licid's effect with one click in the client`, and remove the
  entry's `clicks`. The player's replay then sends a click that the recording
  has no answer for: in `app_client/src/driver/mod.rs`, make `render` skip an
  unanswered command with `continue`. That click opens a browser on a phone
  after 3100 ms, so end the player's films at 3000 ms.
- **C:** add `.filter(|button| button.id != ButtonId::Decline)` to `bar_buttons`
  in `game_hud/src/prompts/mod.rs`.

A still drawn with `just client png` can show cards whose art is still loading.
Add `--do 'step 2s'`, or cut the last frame from a two-frame film.
