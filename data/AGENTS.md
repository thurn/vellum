# The files in `data/`

This adds to the root `AGENTS.md`, whose rules all apply here.

- The [client data guide](client/AGENTS.md) describes the files in `client/`.
- `client/input.json` declares the default keyboard and controller bindings and
  stick timing.
- `audio/manifest.json` selects the sources and variants for the client's music
  and sound effects. `just audio` writes the media under `audio/assets/` and the
  exact music loop lengths to `audio/loops.json`. A sound named
  `<material>-<gesture>` is a base sound, made to be layered and pitched: CC0,
  one or two variants, under 1.5 seconds.
- `pytest-reads.json` maps each Python test file of `tools/` and `efficiency/`
  to the tracked files, directories and modules its tests read or load while
  they run, and each module to those it reads while it is imported, so a pytest
  check's input hash covers them
  (`tools/src/vellum_tools/ignite/pytest_reads.py`). A test that reads something
  the record lacks fails with the entry to add;
  `uv run --project tools python -m vellum_tools.ignite.python reads <test file>...`
  runs those test files, or every one, and adds what they read.
- `telemetry/posthog-insights.json` is the definition of the `Vellum health`
  dashboard in PostHog, read by `vl dashboards` (`just dashboards sync` creates
  and updates it, `check` validates it offline). `properties` lists every event
  property name the insights use, so the telemetry events can be checked against
  it. Each insight has a `name`, a `description` and a `query`, stored verbatim
  as PostHog's `query` field; `sync` finds them by exact name.
- `card-store.tsv` is the card store, built by `just cards` from Scryfall's bulk
  data. The pool includes cards that Scryfall marks `legal` in Commander or
  gives a Vintage legality other than `not_legal`, plus dungeon and designation
  cards. The store has records for the pool and the tokens those cards make,
  sorted so it can be searched by seeking
  (`tools/src/vellum_tools/card_store.py` defines the format). The app embeds it
  (`vellum_card_store`).
- `unprinted-tokens.json` gives `just cards` the token and emblem records
  missing from Scryfall, with the cards that create them. Their fixed IDs have
  no linked art. It also gives the stale and corrected type lines and colors of
  printed tokens that have yet to be updated in Scryfall.
- `supplement-manifest.json`: the reviewed list of the Unfinity cards that use
  Attractions or stickers, the Attractions and the sticker sheets, by Oracle id.
  `just cards` writes `supplements.json` from it: every listed Attraction
  printing with its lit numbers, and every sticker sheet. A sheet is not a card,
  so the card store has no record of it (`tools/src/vellum_tools/supplements.py`
  specifies both files).
- `set-groups.json`, also written by `just cards`, says which crate each card
  file goes in. Each crate covers a fixed range of first-printing sets that
  never changes (`set_groups.py`).
- `catalogs.json`, also written by `just cards`: Scryfall's type and keyword
  catalogs plus the counter kinds the pool uses (`catalogs.py`).
- `card-pool-exclusions.json`: cards that qualify for the pool but are left out
  by name, with the reason. The Cards page's goal leaves them out too.
- `dungeon-rooms.json`: each room of each dungeon card, with the rectangle it
  takes up on the card's scan as `[left, top, right, bottom]` in thousandths of
  the scan's width and height, measured by hand on the printing that
  `scryfall_id` names. `just cards` writes them into the dungeon's store record,
  and fails when the store's printing changes, since the rectangles fit only the
  measured scan. The room chooser outlines each option's room with them.
- `census-coverage.json`: the Forge mechanics (kind names only) that
  `vellum_card` covers, each with its entry, for `just census` (`census.py`).
- `card-text-allowlist.json`: card files whose rendered rules text uses other
  words than their Oracle text, each with what the `card-text` check
  (`tools/src/vellum_tools/card_text.py`) allows: the `missing` and `extra`
  words and any change in the `order` of the instructions. A Phase draft or a
  card that neither XMage nor Forge confirmed needs its exact text, so its entry
  pins the whole word diff (`diff`). Its `reason` is `wording` (the definition
  does what the card says and the renderer has no template for Oracle's words)
  or `partial` (a clause is left out until the engine has the mechanic that the
  `note` names, and a ticket holds that work). Its `note` says why in a
  sentence. The check prints the entry a card needs. An entry that its card no
  longer needs doesn't fail it: `just set check --mark` removes those of the
  cards it checks, and `just card prune-text` removes all of them.
- `rulings-ledger.json`: Scryfall rulings for audited cards, by full card name.
  Each entry has the ruling's `published_at` date and `hash` (the first 12
  lowercase hex digits of SHA-256 of the exact UTF-8 comment), plus exactly one
  disposition. `just card rulings <name> --add` drafts the missing entries. The
  `rulings` check requires an entry for each Scryfall ruling on every listed
  card. All three audit ledgers use the same dispositions. `scenario` lists
  exact scenario titles and `covered` names an existing vocabulary entry or
  rules-library scenario. `untestable` gives the reason a scenario cannot show
  the outcome. `failing` describes the Vellum failure in a scenario on an open
  ticket. `waiting` lists the full names of cards whose files the scenario
  needs. `unconfirmed` explains why the outcome could not be established.
- `judge-questions.json`: examined judge questions, by page URL on Cranial
  Insertion, RulesGuru or Magic's Wizards site. Each entry has a `hash` of the
  question text, a `cards` list of full names from the card store, a `cr` rule
  number from the pinned release (optional for `unconfirmed`) and one
  disposition. `just citations question <url> --add` reads the question from
  standard input and drafts an entry, and
  `just citations rulesguru [N] --after <id> --add` fetches the next matching
  batch from RulesGuru's API and drafts their entries. The file keeps the hash
  and metadata only.
- `xmage-tests/<folder>.json`: examined tests of XMage's `Mage.Tests`, one file
  per test folder, keyed by test id (the file and method). A test of a subfolder
  is recorded once, in the subfolder's ledger or the folder's, and checking the
  folder counts both. Each entry has the test's `hash` and exactly one
  disposition. `scenario` lists the exact titles of the kept scenarios. `passes`
  (played and agreed, not kept) and `unsupported` (Vellum could not take the
  test, with why) are written only by `just card xmage-tests <folder> --add`,
  which may rewrite them. A person or agent writes the rest: `failing` is the
  symptom of a Vellum bug that an open ticket holds, `disputed` why the test
  contradicts the rule number in `cr`, and `harness` how the translation misread
  a test that Vellum and XMage both have right. `bug: true` beside `scenario` or
  `failing` marks a Vellum bug the test found. No Java text is committed. The
  `rulings` check holds this form. On a machine with the XMage checkout at the
  pin it also fails on a stale entry (no such test, or another `hash`) and, for
  the folders in `COMPLETE` of `xmage_pin.py`, on a test with no entry.
- `rules-examples.json`: examined example paragraphs, grouped by rule number in
  the release pinned by `rules-version.json`. Each entry has the example's
  `hash`, a `cards` list of full names from the store and one disposition.
  `just citations examples [N] --add` drafts the next batch. The `rulings` check
  matches each hash to the text under its rule in the pinned release. The
  example and judge question hashes are the first 12 lowercase hex digits of
  SHA-256 of the exact UTF-8 text with surrounding whitespace removed.
- `phase-data.json` pins the [Phase](https://github.com/phase-rs/phase)
  card-data release by its published `card_data_hash` and the SHA-256 of the
  JSON bytes. `just card brief` and `just card new` use Phase's typed parse as a
  drafting source. The MIT/Apache-2.0 project publishes the JSON at
  `https://data.phase-rs.dev/card-data-<card_data_hash>.json`. The hash is the
  first 16 hexadecimal digits of the file's SHA-256. Vellum stores the file in
  `$VELLUM_CACHE/phase/card-data-<card_data_hash>.json` and verifies it against
  the pin when loading it. Phase publishes its current coverage report at
  `https://data.phase-rs.dev/coverage-data.json` and replaces it at each
  release. Vellum keeps the pinned release's original report in
  `phase-coverage-<card_data_hash>.json.gz`. `just card phase-pin` moves the pin
  to Phase's latest release. `just set plan` verifies the uncompressed bytes
  against `coverage_sha256` in the pin before caching the report as
  `coverage-data-<card_data_hash>.json` in the same directory and using it to
  identify cards with parse gaps. `just card phase-coverage` counts, per tier,
  how many cards the translator drafts completely and which node kinds block
  most, and writes `$VELLUM_CACHE/phase/coverage-report.json`
  (`--compare <report>` shows the change since an earlier one).
  `just card ingest --crate <name>` writes the files of the cards with a
  complete draft that pass the landing rule and writes its report to
  `$VELLUM_CACHE/phase/ingest-<crates>.json`. `just card recall` drafts every
  file whose `// Provisional` line says `unread` again after the translator or
  the pin changes, rewrites or withdraws the ones nobody edited, and writes
  `$VELLUM_CACHE/phase/recall.json`.
- `rulings-groups.json`: Scryfall rulings of marked card files (drafts nobody
  has read), grouped by their text with the card's name replaced by `~`. Each
  entry is keyed by the first 12 hex digits of the group's digest and has the
  ruling's `text` plus exactly one of `covered` (a rules-library scenario) or
  `untestable` (the reason), so one entry settles the ruling for every card that
  shares it. `just card rulings` lists the groups still lacking an entry and
  writes them to `$VELLUM_CACHE/phase/rulings-groups.json`.
- `card-printings.csv`: the specific printing chosen for each card.
- `deck-printings.csv`: the printings a deck's cards show, one row per printing
  (`deck,name,set,collector_number,copies`). A deck list is only
  `(count, name)`, so a card with several arts (the Secret Lair Dandân deck has
  two Dandâns and four Islands) is listed here with how many of the deck's
  copies show each; a deck's copies for one name sum to its count. `just cards`
  writes a `printing:<set>/<collector_number>` record into `card-store.tsv` for
  each row and fails, naming the row, when Scryfall has no such printing or its
  name differs. `vellum_card_records` embeds the file, and its rows in order are
  the `PrintingIx` values. Names containing a comma are not supported.
- `rules-version.json`: the Comprehensive Rules release that every citation in
  the code is checked against.
- `rule-ownership-allowlist.json`: kernel and rules source files exempt from the
  `rule-ownership` check. It is empty: every module declares the rules it
  implements, and a new file starts with its `Implements:` header.
- `oracle-divergences.json`: rules bugs in an oracle (XMage or Forge), by the
  test scenario that shows each, and `oracle-unconfirmed.json`: the other
  scenarios where one oracle disagrees with Vellum and the other agrees. See
  "Oracle divergences" below.
- `oracle-candidates.json`: reviewed upstream test fixtures and their card and
  scenario requirements, reported by `vl oracle-candidates`. Each source names
  its pinned test and supporting files. An adaptation names its Vellum scenario
  and the assertions that carry the original test's observation.
- `oracle-token-names.json`: the tokens and designations an oracle names
  otherwise than Vellum does, which its exporter writes by the oracle's name.
- `oracle-exporter-gaps.json`: scenarios that an oracle's exporter or harness
  can't express or misplaces, that an AI chooses or pays for wrongly, or where
  the oracle asks a question whose answer changes nothing. Each names the gap
  and is reported as unsupported (`oracles.py`). An optional `failure` matches
  the exact XMage failure message and leaves other failures visible. The oracle
  run flags an entry when its scenario passes.
- `card-leaves-allowlist.json`: the crates that may depend on `vellum_cards` or
  a set crate outside `[dev-dependencies]` (`card_leaves.py`). It may only
  shrink; the check fails on an entry that no longer needs it.
- `card-names-allowlist.json`: generic code files that still mention card names,
  and one-card mechanics still in the engine. Its counts may only go down.
  `python -m vellum_tools.card_names --shrink` (from `tools/`) lowers them after
  you remove some.
- `file-length-allowlist.json`: source files allowed to be over 800 lines.
- `function-length-allowlist.json`: functions allowed to be over 100 lines, as
  `source:function-length` counts them. Counts may only go down;
  `python -m vellum_tools.function_length --shrink` (from `tools/`) lowers them.
- `literals-allowlist.json`: files that still build player-visible text as
  `Msg::Literal` or a `format!` fed to a label, each with its count and why the
  text is data (a card or player name). Counts may only go down;
  `python -m vellum_tools.literals --shrink` (from `tools/`) lowers them.
- `words-ops-allowlist.json`: client game and screen source files that may still
  change case with `to_lowercase` or `to_uppercase`, or compare names with
  `.cmp(`, instead of through the formatter (`Words`), with a count per file.
  Its counts may only go down (`tools/tests/test_words_ops.py`).
- `blunders.json`: the blunder suite, positions from recorded games where the AI
  made a play no strong player would. Each entry names the incident, the board
  in `blunders/`, the play that was made and the plays that are forbidden there.
  `just blunders` runs the suite against an agent.
- `campaigns/`: JSON campaign plans (`<name>.json`) for `just campaign`, each
  listing its `positions`, `gate`, `match` (optionally extending an earlier
  match) and `value-test` stages in priority order.
- `save-breaks.json`: frozen saves that can't be migrated past a particular
  change.
- `arena-motion.json`: MTG Arena's animation timings for each animation "verb"
  (a reusable animation such as a card moving to a zone), measured from the
  recordings. Vellum's own timings started from these.
- `design-tokens.json` supplies colors, lengths, numbers, fonts and the flat
  layer's spacing, sizes and text styles. The `kit_base` build script derives
  its `tokens` module from the file.
- `ui-conventions.json`: the UI design rules, which `just conventions` turns
  into `docs/ui-conventions.md`. Edit the JSON, never the generated page.
- `site/`: the website, https://www.playvellum.com (`index.html`, `style.css`,
  `page.js`, `windows-notice.js`, `releases.html`, `releases.js`,
  `privacy.html`, `licenses.html`), uploaded to the root of the releases bucket
  by `just publish page`. The Worker in `tools/worker/join/` serves it from
  there.
- `words/en-US/*.ftl`: the English text of every message a player reads, in
  Fluent files, one per area (`prompts`, `table`, `log`, `hud`, `screens`,
  `errors`) or per part of an area that one change moved. The header comment of
  each file gives the rules for writing them. The `vellum_messages` build script
  generates a `MessageId` for each message and attribute, an `ArgName` for each
  variable, and a typed constructor on `Msg` for each id, so a new file needs no
  edit to code. A message whose variable nobody can supply, or which refers to a
  message no file defines, fails that build.
- `words/<locale>/*.ftl`: translated messages loaded by the formatter from a
  folder at run time, with English fallback per missing message. See the
  [language file guide](../docs/vellum-3d-architecture.md#adding-a-language-file).
- `fonts.json` lists optional script-font downloads, their update groups,
  licences and hashes. `just fonts ja` downloads the Japanese font to
  `data/fonts/ja/`; the static developer host registers fonts from that folder.

## The efficiency dashboard's files

The files named `data/efficiency-*.json` are read only by the efficiency
dashboard in `efficiency/` (`docs/efficiency-dashboard.md`). A change to one
reruns only the efficiency project's checks and the repository checks.

- `efficiency-changes.json`: each change made to save time or tokens, with a
  one-sentence `label`, the `metric` it was meant to move (a name that
  `just efficiency metrics` lists, optionally with a cohort filter such as
  `bead.dollars[tier=sonnet]`; `bead` is the dashboard's name for a ticket) and
  `expect`, `up` or `down`. Add the entry in the commit that makes the change:
  that commit is found from the file's history, so the entry needs no hash. An
  entry for a change made before the file existed names it in `commit`, a full
  hash on `staging`. `just efficiency changes` shows each metric's median over
  the seven days before and after the commit reached `staging`.
- `efficiency-command-kinds.json`: the ordered table that gives each shell
  command an agent ran a kind, such as `rust tests` or `push`, for the time
  split. Each entry has a unique `kind`, a Python regular expression `pattern`
  and `heavy`, true for commands that take real time or CPU. The first entry
  whose pattern matches wins. Patterns are matched against each part of a
  command chained with `&&`, `||` or `;`, after a leading `cd <path>`,
  environment assignments and wrappers such as `timeout 600` are removed, so
  anchor them with `^`. When `just efficiency coverage` shows that commands of
  no kind are 5% or more of the week's tool time, add an entry for the longest
  ones it lists.
- `efficiency-prices.json`: dated tables of each model's price in US dollars per
  million tokens for uncached input, 5-minute cache writes (`cache_write`),
  1-hour cache writes (`cache_write_1h`), cache reads and output, each with the
  date it was copied (`as_of`) and the address of the provider's price page
  (`source`). Copy prices from that page, never from memory. When a price
  changes, add a new table and keep the old one: a request is priced by the
  latest table dated on or before its day (the earliest table also prices older
  requests). Codex's models (`gpt-*`) are in the same table, from OpenAI's page
  named in its `note`. `above` holds a model's prices for a prompt over `tokens`
  tokens. A model missing here has no dollars, and `just efficiency coverage`
  lists it.

## Card images

The app downloads card images on demand and caches them through `vellum_art`.

- `cards-<lang>.bin` (`ja`, `fr`, `it`, `de`, `es`), written by `just cards` (or
  `just cards --languages` to rebuild only these tables) from Scryfall's
  `all_cards` bulk file (`tools/src/vellum_tools/card_images.py`): packed
  32-byte records with no header, sorted in ascending big-endian (bytewise)
  order of the first 16 bytes so a reader can binary-search. Each record is
  `(english_id, localized_id)`, two 16-byte raw UUIDs, mapping an English
  printing id used by a `card:`, `token:` or `printing:` record in
  `card-store.tsv` to the printing with the same `(set, collector_number)` in
  `<lang>` whose `image_status` is `highres_scan` or `lowres`. Kept in `data/`
  and not embedded in the app.

## Native client assets

`audio/manifest.json` and `audio/loops.json` describe the files under
`audio/assets/`. `just audio` regenerates those files from the staged source
packs. See [client data](client/AGENTS.md) for game fixtures, layout profiles
and motion tuning. No images are committed.

## Oracle divergences

`oracle-divergences.json` holds only real, unambiguous rules bugs in XMage or
Forge. The user reviews this file afterwards: record a valid entry without
asking anyone. Before you add one, all of these must be true:

1. The Comprehensive Rules or an official ruling clearly side with Vellum. Read
   the rule itself. The other oracle agreeing with Vellum proves nothing, since
   both have been wrong together. When both are wrong, each gets its own entry.
2. You have opened the oracle's source under `$VELLUM_CACHE/oracles/` and found
   the line at fault. `code` names its file and member, and `reason` says how
   that line causes the wrong outcome.
3. That line is in the oracle's own engine or card definition. A fault in our
   exporter, script or harness, in Forge's AI (`forge-ai`) or in XMage's test
   player (`Mage.Tests`) is not a rules bug.
4. Two people playing that oracle by hand would reach a wrong game state, or be
   refused a legal play.

If any of them fails, the entry goes elsewhere:

- `oracle-exporter-gaps.json`: our tooling, an AI or a test player is at fault,
  or the oracle asks a question whose answer changes nothing.
- `oracle-unconfirmed.json` as `harmless`: the game ends up the same, as when
  the oracle only lists as playable something that can't be paid for.
- `oracle-unconfirmed.json` as `unproven`: you have not found the line, or the
  rule leaves room for the oracle's reading. When in doubt, use this one. Never
  guess at a cause.
- Nowhere: the rules side with the oracle. Fix Vellum.

Never edit either divergence file by hand. `just card diverge` with `--code` or
`--unconfirmed <kind>` writes the entry, and `--code` later moves an unconfirmed
entry to the rules bugs. The `divergences` check holds each entry to the pinned
rules and refuses `code` outside the oracle's own source, but no check can tell
whether that code really causes the failure: that is yours to verify.

Both files are laid out for 80 columns, with long text as a list of pieces that
are joined with nothing between them. `just fmt` and every landing apply the
layout (`tools/src/vellum_tools/oracle_lists.py`).
