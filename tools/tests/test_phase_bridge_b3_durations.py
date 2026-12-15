"""The readers of durations bound to their source and "until end of combat"
(`bridge/b3_durations.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, compose, triggers
from vellum_tools.phase_draft.bridge import b3_durations
from vellum_tools.phase_draft.registry import DURATIONS

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b3_durations.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def card(name: str) -> tuple[dict[str, object], Build]:
    """The card's Phase entry and a build with its Oracle lines."""
    entry = CARDS[name]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    return entry, build


def node(entry: dict[str, object], part: str, index: int = 0) -> dict[str, object]:
    nodes = entry[part]
    assert isinstance(nodes, list)
    found = copy.deepcopy(nodes[index])
    assert isinstance(found, dict)
    return found


def test_until_end_of_combat_reads_as_its_duration() -> None:
    reader = DURATIONS.reader("UntilEndOfCombat")
    assert reader("UntilEndOfCombat", Build()) == "Duration::EndOfCombat"


def test_sowers_steal_lasts_while_sower_remains_on_the_battlefield() -> None:
    entry, build = card("sower of temptation")
    trigger = node(entry, "triggers")
    execute = trigger["execute"]
    assert isinstance(execute, dict)
    build.description = str(trigger["description"])
    duration = execute["duration"]
    assert duration == "UntilHostLeavesPlay"
    assert (
        b3_durations.host_leaves(duration, build)
        == "Duration::WhileSource(SourceBound::REMAINS)"
    )


def test_icefall_regents_lock_folds_into_a_tap_and_a_rule_change_while_you_control_it() -> (
    None
):
    # Phase tags the lock `UntilHostLeavesPlay`, though the sentence says "for as long as
    # you control this creature": the reader goes by the sentence.
    entry, build = card("icefall regent")
    (drafted,) = triggers.abilities(node(entry, "triggers"), build)
    assert drafted.builder == "Ability::triggered(&Trigger::ENTERS)"
    assert drafted.effects == (
        "sequence(&[Effect::Tap(target()), Effect::ChangeRule { rule: &RuleChange { "
        "players: Players::You, what: Governed::UntapInUntapStep(target()), when: "
        "When::Never }, duration: Duration::WhileSource(SourceBound::YOU_CONTROL) }])",
    )
    assert drafted.targets == (
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::EachOpponent)]))",
    )


def test_kill_switch_locks_every_other_artifact_while_it_remains_tapped() -> None:
    # The lock names the whole set "tap all" names, not only the artifacts that became
    # tapped, since it also holds those that were tapped already.
    entry, build = card("kill switch")
    drafted = compose.ability(node(entry, "abilities"), build)
    others = (
        "Objects::Other(&Objects::All { zone: Zone::Battlefield, "
        "filter: Filter::Types(Types::ARTIFACT) })"
    )
    assert drafted.effects == (
        f"sequence(&[Effect::Tap({others}), Effect::ChangeRule {{ rule: &RuleChange {{ "
        f"players: Players::You, what: Governed::UntapInUntapStep({others}), when: "
        "When::Never }, duration: Duration::WhileSource(SourceBound::TAPPED) }])",
    )


def test_rubinias_steal_lasts_while_you_control_her_and_she_remains_tapped() -> None:
    entry, build = card("rubinia soulsinger")
    ability = node(entry, "abilities")
    build.description = str(ability["description"])
    duration = ability["duration"]
    assert DURATIONS.reader("ForAsLongAs")(duration, build) == (
        "Duration::WhileSource(SourceBound::YOU_CONTROL_TAPPED)"
    )


def test_a_counter_condition_is_rejected() -> None:
    # Dread Wight's "for as long as it has a paralyzation counter on it".
    entry, build = card("dread wight")
    text = json.dumps(entry)
    start = text.index('{"ForAsLongAs"')
    duration, _ = json.JSONDecoder().raw_decode(text, start)
    with pytest.raises(Unsupported) as raised:
        DURATIONS.reader("ForAsLongAs")(duration, build)
    assert raised.value.node_kind == "duration:ForAsLongAs:HasCounters"


def test_another_wording_of_a_host_leaving_is_rejected() -> None:
    build = Build()
    build.description = (
        "Exile target creature until this creature leaves the battlefield."
    )
    with pytest.raises(Unsupported) as raised:
        b3_durations.host_leaves("UntilHostLeavesPlay", build)
    assert raised.value.node_kind == "duration:UntilHostLeavesPlay"


def test_murk_dwellers_pump_is_rejected_because_phase_drops_its_duration() -> None:
    # Phase reads "it gets +2/+0 until end of combat" with no duration, so the pump has none
    # and the reader refuses it rather than draft a lasting bonus.
    entry, build = card("murk dwellers")
    with pytest.raises(Unsupported):
        triggers.abilities(node(entry, "triggers"), build)


def test_for_as_long_as_with_extra_fields_is_rejected() -> None:
    with pytest.raises(Unsupported):
        DURATIONS.reader("ForAsLongAs")(
            {"ForAsLongAs": {"condition": {"type": "SourceIsTapped"}, "extra": True}},
            Build(),
        )
    with pytest.raises(Unsupported) as raised:
        DURATIONS.reader("ForAsLongAs")(
            {"ForAsLongAs": {"condition": {"type": "SourceIsTapped", "extra": True}}},
            Build(),
        )
    assert raised.value.node_kind == "duration:ForAsLongAs:SourceIsTapped"
