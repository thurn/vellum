# Oracle gaps, scenario coverage and the audit

Three kinds of ticket with the same shape: find what is open, fix the largest
part of it, measure exactly the cards you touched, and note what is left.

## 1. Sort what is open

**Oracle gaps** (`sprint:oracle`). `data/oracle-exporter-gaps.json` holds one
entry for each scenario that XMage or Forge can't play, and its `gap` is the
cause. Sort the causes by the cards that each alone holds back, which are the
cards whose every entry has that one cause:

```sh
python3 - <<'PY'
import collections, json
causes = collections.defaultdict(set)
for entry in json.load(open("data/oracle-exporter-gaps.json")):
    causes[entry["card"]].add(entry["gap"])
alone = collections.Counter(next(iter(g)) for g in causes.values() if len(g) == 1)
for gap, cards in alone.most_common(10):
    print(cards, gap)
PY
```

**Scenario coverage** (`sprint:coverage`). The open causes are the rows of
`data/proven/day-*/batch-*.tsv` whose `scenarios` says `misses <n>`. Group their
cards by what the scenarios miss (`just set check <name>...` names it).

**Audit** (`sprint:audit`). Take 100 cards at random from the rows whose `read`
says `Standard` or `Plain`.

## 2. Fix the largest

- A gap: teach the exporter in `tools/` to play the cause, then delete the
  entries it frees.
- Coverage: write the scenarios that catch the mistakes.
- Audit: read each card as the Deep row of [cards.md](cards.md) says. Fix a
  fault in the card's own file, and file any other as a repair
  ([SKILL.md](SKILL.md)).

## 3. Measure exactly those cards

Run the oracles again on the cards you freed or changed, and no others, then
write their rows:

`just sprint record` rewrites the row a card has already. A card that no batch
has read has none: leave it out, name it in your note, and let its batch record
it. Never record it with `--day` and `--batch`.

```sh
just set check "<name>" "<name>"
just sprint record "<name>" "<name>" --open <ticket> "<name>"
```

An audited card is recorded with `--level Deep`.

## 4. Note and land

Your note names the cause, the cards it freed and the count that is left (the
entries of the file, the rows that still miss, or for the audit the faults found
in 100 cards). Then `ignite land -m "<note>"`.
