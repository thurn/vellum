# One spelling for each idea

The family's cards are read after you, so leave them a smaller vocabulary.

1. List the clauses that are written in more than one way:

   ```sh
   just sprint spellings <day>
   just sprint spellings --mechanic <name>
   ```

2. For each, keep the spelling that reads closest to the card's English. An
   entry that one card uses suggests that a general one is missing: add the
   general one. `data/card-text-allowlist.json` lists cards whose generated text
   differs from the Oracle text, and is a second place to look.
3. Rewrite the other cards with a throwaway script outside the repository, then
   delete the entries that nothing uses (`just code uses <name>`).
4. A rewrite changes no behavior. Every scenario of each touched card passes
   before and after, and no pinned decision of the AI changes.

   ```sh
   just set check --fast      # the card files your change touches
   just set check             # then with both oracles
   ```

   A kernel change also runs `just count-gate`, and a drawing change
   `just client gate`.
5. The definitions and vocabulary must not grow. Report the numbers in the
   landing note:

   ```sh
   git diff --shortstat origin/staging... -- engine/cards engine/crates/vellum_card
   ```

6. A spelling that needs a complex rules change gets its own ticket, with the
   tier that [ticket-tiers.md](../../../docs/ticket-tiers.md) gives it.
   `ignite land`.
