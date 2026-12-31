# Judge a family

You make films and pictures, and a new Opus subagent judges them. You never
score your own reading of the design.

## 1. Make the packet

One folder outside the repository, with a folder `m1`, `m2` and so on for each
mechanic (no names). The records that the builds landed say which recording and
moments show each (`shown`). For each, from both seats (`you`, `opponent`) on
both layouts (`desktop`, and `phone`, which is portrait):

```sh
just client info <recording> --seat you
just client film <recording> --from <moment> --to <moment> --seat you \
  --layout phone --tier enhanced --rate 15 --frame-width 760
just client png <recording> --at prompt:1 --seat you --layout phone \
  --tier enhanced --scale 2
just client timeline <recording> --seat you
```

Include a picture of each new prompt, state and effect. A film holds 24 frames,
so cut a longer span into several. Copy each printed PNG to
`m1/<seat>-<layout>-<n>.png`. The critic can't hear, so write `m1/sounds.txt`:
one line per sound with its time and its `base` names, from the record's layers
and the timeline, and nothing else.

Where the record names an Arena recording, add the clip as `m1/arena.jpg`. In a
cloud session this command runs on a machine that has the recordings:

```sh
just video film <id> <mm:ss> --span 3 --fps 8 --width 480
```

## 2. One critic a round

Start one subagent with the Agent tool: `model: "opus"`,
`run_in_background: false`. Its prompt is the whole text of
[critic.md](critic.md) and then one line, `Packet: <folder>`. Add nothing: no
mechanic names, intent, code, ticket or earlier finding. Run one at a time, and
never continue a critic: each round gets a new one.

## 3. After a fail

Give the critic's words for the failed lines to a `sonnet` subagent, which fixes
them in your tree as [build.md](build.md) says. Make new films and start a new
critic. After the second round, keep whichever version failed fewer lines, and
file each line that still fails as a repair (see [SKILL.md](SKILL.md)) with the
critic's words. A `note` needs no change.

## 4. Record

End the landing or closing note with one line per mechanic and round, naming the
mechanic, with the eight questions in the critic's order:

```text
critic: <mechanic> round 1: 1 pass, 2 note, 3 fail, 4 pass, 5 pass, 6 pass, 7 note, 8 pass
```
