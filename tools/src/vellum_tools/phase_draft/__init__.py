"""Translate published typed JSON from phase.rs (MIT/Apache-2.0) into Vellum builders.

Each reader consumes the fields it understands. Unsupported or extra fields leave that
ability for the card writer, including nested fields and sub-abilities. Every point
where a reader dispatches on a Phase tag looks the tag up in a registry of `registry`,
which the family modules below fill when they are imported, then the modules under
`bridge`.
"""

from __future__ import annotations

import importlib
import importlib.util

from . import (
    ability_conditions,
    ability_fields,
    amounts,
    build,
    card,
    compose,
    compose_mana,
    costs,
    delayed,
    effects,
    effects_zones,
    keywords,
    node,
    library_search,
    mana_abilities,
    player_scopes,
    registry,
    statics,
    statics_rules,
    target_counts,
    target_numbers,
    targets,
    triggers,
)
from .build import Ability, Build, Link, Scope, Target
from .compose import ability, replacement
from .node import (
    BASIC_LAND_COLORS,
    COLORS,
    TYPES,
    Json,
    Node,
    Unsupported,
    fixed,
    is_tag_kind,
    items,
    node_kind,
    number,
)
from .registry import Registry, RegistryError
from .triggers import triggered

# The family module for effects on players is optional until it lands.
if importlib.util.find_spec(f"{__name__}.effects_players") is not None:
    importlib.import_module(f"{__name__}.effects_players")

from . import bridge  # noqa: E402  (registers after every family module)

__all__ = [
    "BASIC_LAND_COLORS",
    "COLORS",
    "TYPES",
    "Ability",
    "Build",
    "Json",
    "Link",
    "Node",
    "Registry",
    "RegistryError",
    "Scope",
    "Target",
    "Unsupported",
    "ability",
    "ability_conditions",
    "ability_fields",
    "amounts",
    "bridge",
    "build",
    "card",
    "compose",
    "compose_mana",
    "costs",
    "delayed",
    "effects",
    "effects_zones",
    "fixed",
    "is_tag_kind",
    "items",
    "keywords",
    "library_search",
    "mana_abilities",
    "node",
    "node_kind",
    "number",
    "player_scopes",
    "registry",
    "replacement",
    "statics",
    "statics_rules",
    "target_counts",
    "target_numbers",
    "targets",
    "triggered",
    "triggers",
]
