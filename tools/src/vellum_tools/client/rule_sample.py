"""`just client rule-sample`: the interface tests a landing runs when it changes a rule.

A rule in `client/crates/game_probe/src/agent/` judges every recording, so a new one can fail a
recording that has always passed. The landing's gate plays each recording at the plain desktop
and phone windows (`rule_sample` in `ignite/interface_matrix.py`), and this command plays the
same tests by hand.
"""

from __future__ import annotations

import argparse
import sys

from .command import Command


def run(_args: argparse.Namespace) -> int:
    # The interface adapter imports this package's modules.
    from ..ignite import client as adapter
    from ..ignite.interface_matrix import rule_sample

    # The `headless` product, which the gate plays the sample with too.
    built = adapter.build(product="headless")
    if built != 0:
        return built
    adapter.pack_path()
    names = sorted(rule_sample(adapter.test_names(), adapter.split_variant))
    results = adapter.interface_run([f"{adapter.INTERFACE_FAMILY}:{n}" for n in names])
    faults = [result for result in results if result.outcome != "pass"]
    for fault in faults:
        print(f"{fault.check}\n{fault.message}")
    print(f"{len(names)} tests, {len(faults)} with faults")
    if len(results) != len(names):
        print(f"{len(names) - len(results)} tests gave no result", file=sys.stderr)
        return 1
    return int(bool(faults))


COMMANDS: tuple[Command, ...] = (
    Command(
        "rule-sample",
        "every recording at two windows, as a landing that changes an interface rule runs",
        (
            (
                "ignite run -- just client rule-sample",
                "try a new or changed rule on every recording",
            ),
            ("just client rule-sample --help", "show this command's usage"),
        ),
        run,
    ),
)
