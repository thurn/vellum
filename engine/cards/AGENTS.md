# Working in `engine/cards/`

This adds to the root `AGENTS.md` and `engine/AGENTS.md`, whose rules all apply
here.

- Prefer not to use macros in card files. Write a card with the `const fn`s of
  the prelude, and add one to `crates/vellum_card/src/phrases.rs` when cards
  share a composition. If a `const fn` can't return a `'static` borrow of what
  it builds, return the value and write the `&` in the card file, as Rooms do:
  `room(&doors(name, &halves(left, right)))`.
