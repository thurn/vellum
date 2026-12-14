"""Modified, equipped, enchanted, "with a counter" and multicolored permanents.

Phase writes these as properties of a `Typed` filter and one condition:

- `Modified` ("modified creatures you control", CR 700.9) is `Filter::Modified`.
- `Multicolored` ("multicolored creatures", CR 105.2b) is `Filter::Multicolored`.
- `HasAnyCounter` (Nils, Discipline Enforcer's "each creature with one or more counters on
  it") is `with_any_counter()`, Vellum's `Filter::WithCounter(None)`.
- `HasAttachment` of kind `Aura` and controller `You` (Killian, Decisive Mentor's "creatures
  that are enchanted by an Aura you control") is `Filter::Enchanted { ours: true }`, an Aura
  that the creature's own controller controls. Killian asks it of creatures attacking for
  you, so the two are the same. Any other kind or controller is rejected
  (`HasAttachment:<kind>:<controller>`).
- The condition `SourceIsEquipped` ("as long as this creature is equipped") is
  `Condition::Is(Objects::This, Filter::Equipped)`.

Phase's `EquippedBy` and `EnchantedBy` properties name the creature an Equipment or Aura is
attached to ("equipped creature gets +1/+1"), not a creature that is equipped or enchanted,
so this module does not read them.
"""

from __future__ import annotations

from ..build import Build
from ..node import Node, Unsupported
from ..registry import CONDITIONS, PROPERTIES


def modified(node: Node, build: Build) -> str:
    return "Filter::Modified"


def multicolored(node: Node, build: Build) -> str:
    return "Filter::Multicolored"


def has_any_counter(node: Node, build: Build) -> str:
    return "with_any_counter()"


def has_attachment(node: Node, build: Build) -> str:
    """ "Enchanted by an Aura you control", the only attachment shape Vellum reads."""
    kind = node.take("kind")
    controller = node.take("controller")
    if kind != "Aura" or controller != "You":
        raise Unsupported(
            f"target property HasAttachment: unsupported {kind!r} of {controller!r}",
            f"HasAttachment:{kind}:{controller}",
        )
    return "Filter::Enchanted { ours: true }"


def source_is_equipped(node: Node, build: Build) -> str:
    """ "As long as this creature is equipped"."""
    return "Condition::Is(Objects::This, Filter::Equipped)"


PROPERTIES.register("Modified", modified)
PROPERTIES.register("Multicolored", multicolored)
PROPERTIES.register("HasAnyCounter", has_any_counter)
PROPERTIES.register("HasAttachment", has_attachment)
CONDITIONS.register("SourceIsEquipped", source_is_equipped)
