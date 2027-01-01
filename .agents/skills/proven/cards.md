# Read and settle a batch of cards

Your ticket lists the cards and their level of depth (its brief or the day
epic's design section it names). Read "Composing a definition" and "Recording
rulings" in the `card-writing` skill. Its advice to use `--mark` is not for this
sprint: these cards lose their line.

## 1. Read, by level

```sh
just card brief "<name>" "<name>"   # Oracle text, draft, rulings; ten at a time
just card path "<name>"             # the file to read
```

| Level | What each card gets |
| --- | --- |
| Plain | one read of the definition beside the Oracle text, many cards at a time |
| Standard | clause by clause against the Oracle text, then the rulings, then the questions below |
| Deep | all of Standard, plus a scenario for each risky case, a ledger entry for every ruling (`just card rulings "<name>" --add`, then complete each) and its moments from both seats (`just client spec <card> --layout both`) |

The questions:

- What if the source, the target or its controller has left?
- What if the object is a token in a stack, a copy, face down, or has another
  face?
- What if there are three players, two teams, or a player who has left? Whom
  does "they" mean?
- What if controller and owner differ?
- What if there are none, one or two of these? What if X is 0?
- What if the player declines, or can't do all of it?
- What if a replacement effect changes the event? What if two do?
- When does it end, and what remembers it?
- Who may see this information?

A doubt becomes a scenario, not an argument. Most cards need none.

## 2. Fix or file

Fix a fault in the card's own file. A fault in the engine or a shared prompt is
a repair (see [SKILL.md](SKILL.md)); do not fix it here, and do not leave a
scenario that fails. Its ledger entry says `failing`.

## 3. Delete the lines

A card whose line says `proof` must be in `data/unproven-cards.txt` first, or
`card-scenarios` fails it. Put your batch's names in the loop:

```sh
for name in "<name>" "<name>"; do
  file=$(just card path "$name")   # not `path`: zsh ties it to PATH
  entry=${file#*engine/cards/}; entry=${entry%.rs}
  if grep -q '^// Provisional (.*proof' "$file" &&
     ! grep -qx "$entry" data/unproven-cards.txt; then
    echo "$entry" >>data/unproven-cards.txt
    LC_ALL=C sort -o data/unproven-cards.txt data/unproven-cards.txt
  fi
  sed -i.bak '/^\/\/ Provisional (/d' "$file" && rm "$file.bak"
done
```

## 4. Check the batch at once

Deleting the line touched every file, so these test the whole batch:

```sh
just set check --fast     # build, rendered text, scenarios; repeat until clean
just set check            # adds both oracles and the spec moments
```

After a failure, rerun only the failed names. A card that fails only because of
a fault you filed still loses its line. Once they are settled, run
`just set check` on the whole batch again, because its record below reads only
the last run.

Then play the paired games of all the cards, once. Each card with a difference,
or with a board that failed, is left for a repair:

```sh
just card pairs "<name>" "<name>"
```

A `pass` can still say `(owes ...)`. Whatever the batch can't settle gets a
ticket; one ticket may hold many cards:

| Owes | What to do | Ticket |
| --- | --- | --- |
| `proof` | write the scenario that catches the mistake; if the card is not in `data/unproven-cards.txt`, `card-scenarios` fails the landing without it | a repair, for a card that still misses |
| `ui` | the output names the fault: fix it in the card's file | a repair, for a fault not fixed |
| `no-oracle` | add a scenario that XMage or Forge can play | a repair saying why neither can |
| `oracle-gap` | add a scenario that the oracle can play, where one exists | a repair naming the part no oracle played |
| `rulings` | only Deep cards need every ruling entered | one follow-up for the batch's cards with rulings missing |

A card that shows a new kind of prompt, state or effect also gets
`just client corpus --update <card>/`, where `<card>` is the name of its file
with hyphens, such as `vincent-valentine/`.

## 5. Record what is left, and land

```sh
just sprint record --day <n> --batch <m> \
  --open <ticket> "<name>" "<name>" --open <ticket> "<name>"
```

This writes the batch's rows in `data/proven/day-<nn>/`, and refuses them while
a card has something left and no `--open` ticket: misses, missing rulings, an
oracle that confirmed nothing or only part, a differing or failed paired game,
a `ui` debt or a failed check. Commit the file with the cards.

The command reads the batch's cards and level from the day's epic. A card that
the last `just set check` did not cover is written as `not measured`, with no
refusal, so check that no row of the file says that.

`ignite land -m "<cards read, faults fixed, repairs filed>"`
