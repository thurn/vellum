"""Signed changes to power and toughness by an amount: "gets -X/-X".

Vellum says these with `Modification::ModifyPtBy`, whose `PtSigns` raise or lower each side
(`plus_pt_by`, `minus_pt_by`, `pt_by`). Phase writes them two ways.

- A static ability's `AddDynamicPower` and `AddDynamicToughness` modifications, one for each
  side, whose `value` is the amount, or a `Multiply` of it by a negative `factor` for a side
  that lowers: Death's Shadow's "gets -X/-X, where X is your life total" is
  `Multiply(-1, LifeTotal)` on both sides. Each Phase modification becomes one Vellum
  modification that changes only its own side, so `-X/-X` drafts as two parts that the card
  writer joins into one. A factor of -1 is the bare amount, another negative factor is
  `Amount::Times(|f|, amount)`, and a factor of 0 is rejected.
- A resolving `Pump` whose `power` or `toughness` is `Variable "X"` or `Variable "-X"`:
  Death Wind's "Target creature gets -X/-X until end of turn" becomes
  `minus_pt_by(&Amount::X, &Amount::X)`. Phase writes every variable as `Variable`, including
  "-(that card's mana value)", so only the spell's own X is read, and only when the ability's
  Oracle text gives X no other meaning ("where X is"). The family `Pump` reader reads fixed
  numbers; this module puts a reader in front of it that takes the variable shapes and passes
  every other shape to it unchanged.

A `Pump` side `Quantity` ("gets +X/+X, where X is the number of ...") wraps the counted amount
in `value`; it is read like a static side, so `Multiply` by a negative factor lowers.

Phase's `LifeTotal` names no player. In a static ability's amount it is read only when the
ability's Oracle text says "your life total"; otherwise it is rejected as
`statics:LifeTotal@other-player`, because the life of another player is not a layer amount.
"""

from __future__ import annotations

import re

from ..amounts import amount
from ..build import Build
from ..effects import affected, targeted, unsupported
from ..node import Node, Unsupported, number, tag
from ..registry import DURATIONS, EFFECTS, MODIFICATIONS, QUANTITIES, Reader

# "where X is the number of ...": X is not the spell's X.
X_DEFINED: re.Pattern[str] = re.compile(r"\bX is\b")
YOUR_LIFE: re.Pattern[str] = re.compile(r"\byour life total\b")
# A `Pump` side that is the spell's X, and whether it lowers.
VARIABLES: dict[str, bool] = {"X": False, "-X": True}


def life_total(node: Node, build: Build) -> str:
    """Phase's `LifeTotal`, which the ability's Oracle text must call "your life total"."""
    node.expect("player", {"type": "Controller"})
    if not YOUR_LIFE.search(build.description):
        raise Unsupported(
            "qty: LifeTotal of another player", "statics:LifeTotal@other-player"
        )
    return "Amount::Life(Players::You)"


def signed_amount(value: object, build: Build) -> tuple[str, bool]:
    """The `Amount` expression of a static side and whether it lowers."""
    if tag(value) != "Multiply":
        return amount(value, build), False
    node = Node(value, "value")
    node.take("type")
    factor = number(node.take("factor"), -255, 255)
    inner = amount(node.take("inner"), build)
    node.finish()
    if factor == 0:
        raise Unsupported("value.factor: 0", "Multiply.factor:0")
    size = abs(factor)
    expression = inner if size == 1 else f"Amount::Times({size}, &{inner})"
    return expression, factor < 0


def dynamic(side: str) -> Reader:
    """The reader of `AddDynamicPower` or `AddDynamicToughness`."""

    def read(node: Node, build: Build) -> str:
        changed, lowers = signed_amount(node.take("value"), build)
        sign = "Minus" if lowers else "Plus"
        if side == "power":
            return (
                f"Modification::pt_by(&{changed}, &Amount::Fixed(0), PtSigns::{sign})"
            )
        return f"Modification::pt_by(&Amount::Fixed(0), &{changed}, PtSigns::{sign})"

    return read


def side_of(value: object, build: Build) -> tuple[str, bool]:
    """A `Pump` side as an amount and whether it lowers."""
    node = Node(value, "amount")
    kind = node.take("type")
    if kind == "Fixed":
        count = number(node.take("value"), -255, 255)
        node.finish()
        return f"Amount::Fixed({abs(count)})", count < 0
    if kind == "Quantity":
        # "gets +X/+X, where X is the number of ...": the counted amount, which may be a
        # `Multiply` by a negative factor for a side that lowers.
        counted, lowers = signed_amount(node.take("value"), build)
        node.finish()
        return counted, lowers
    if kind != "Variable":
        raise Unsupported(f"amount.type: unsupported {kind!r}")
    name = node.take("value")
    node.finish()
    if not isinstance(name, str) or name not in VARIABLES:
        raise Unsupported(f"amount.value: unsupported {name!r}", "Pump:Variable")
    if X_DEFINED.search(build.description):
        raise Unsupported("amount.value: X defined by the text", "Pump:Variable@where")
    return "Amount::X", VARIABLES[name]


SIGNS: dict[tuple[bool, bool], str] = {
    (False, False): "Plus",
    (True, True): "Minus",
    (False, True): "PlusMinus",
    (True, False): "MinusPlus",
}


def variable_pump(fixed_pump: Reader) -> Reader:
    """A `Pump` reader that reads a variable side and leaves every other pump to
    `fixed_pump`."""

    def read(code: Node, build: Build) -> str:
        if not any(
            tag(code.fields.get(key)) in ("Variable", "Quantity")
            for key in ("power", "toughness")
        ):
            return fixed_pump(code, build)
        subject = affected(code, build, "Pump")
        duration = build.scope.duration
        if not subject.objects or duration not in DURATIONS:
            raise unsupported("Pump")
        power, lowers_power = side_of(code.take("power"), build)
        toughness, lowers_toughness = side_of(code.take("toughness"), build)
        signs = SIGNS[(lowers_power, lowers_toughness)]
        if signs == "Plus":
            modification = f"Modification::plus_pt_by(&{power}, &{toughness})"
        elif signs == "Minus":
            modification = f"Modification::minus_pt_by(&{power}, &{toughness})"
        else:
            modification = (
                f"Modification::pt_by(&{power}, &{toughness}, PtSigns::{signs})"
            )
        modifications = modification
        if build.scope.keyword:
            modifications += (
                f", Modification::AddKeywords(Keywords::{build.scope.keyword})"
            )
        until = DURATIONS.reader(duration)(duration, build)
        return targeted(
            build, subject, f"modify({subject.objects}, &[{modifications}], {until})"
        )

    return read


QUANTITIES.register("LifeTotal", life_total)
MODIFICATIONS.register("AddDynamicPower", dynamic("power"))
MODIFICATIONS.register("AddDynamicToughness", dynamic("toughness"))
# The family module registered `Pump` for fixed numbers: this reader goes in front of it.
EFFECTS.readers["Pump"] = variable_pump(EFFECTS.reader("Pump"))
