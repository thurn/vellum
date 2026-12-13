"""Phase readers for vocabulary, one module per vocabulary change.

Importing this package imports every module in it whose name does not start with `_`,
in sorted order, so that each registers its readers into `phase_draft.registry`. A
module that registers a key a family module or another bridge module already has
raises `RegistryError` at import. Adding a module needs no edit here.
"""

from __future__ import annotations

import importlib
import pkgutil

MODULES: tuple[str, ...] = tuple(
    sorted(
        info.name
        for info in pkgutil.iter_modules(__path__)
        if not info.name.startswith("_")
    )
)

for _module in MODULES:
    importlib.import_module(f"{__name__}.{_module}")
