"""XMage's answer to the materials of a craft ability's cost (see CR 702.167a)."""

from __future__ import annotations

from typing import TYPE_CHECKING

from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter


def material(exporter: Exporter, who: str, name: str | None) -> None:
    """Queues `name`, one of Vellum's picks of materials, or nothing for the Done that ends
    them. Vellum asks for one material after another. XMage's `CraftCost` asks once, for all of
    them, and its test player takes them from one target that joins their names with "^", so
    each pick after the first is added to the target just queued."""
    if name is None:
        return
    queued = target(who, exporter.materials)
    if not (exporter.materials and exporter.lines and exporter.lines[-1] == queued):
        exporter.materials = [name]
        exporter.emit(target(who, exporter.materials))
        return
    exporter.materials.append(name)
    exporter.lines[-1] = target(who, exporter.materials)


def target(who: str, names: list[str]) -> str:
    """The command that names `names` as the materials."""
    return f"addTarget({who}, {java_string('^'.join(names))});"
