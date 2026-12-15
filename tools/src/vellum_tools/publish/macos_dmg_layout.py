"""Write the Finder settings for the mounted installer during packaging."""

from __future__ import annotations

import sys
from pathlib import Path

# These libraries are installed on the macOS packaging host and supply no stubs.
from ds_store import DSStore  # pyre-ignore[21]
from mac_alias import Alias  # pyre-ignore[21]


def write_layout(volume: Path, app_name: str) -> None:
    background = volume / ".background.tiff"
    # Build the alias on the disk image, where its volume and file IDs will
    # still match after the image is compressed and mounted on another Mac.
    background_alias = Alias.for_file(str(background)).to_bytes()

    with DSStore.open(str(volume / ".DS_Store"), "w+") as layout:
        root = layout["."]
        root["vSrn"] = ("long", 1)
        root["icvl"] = (b"type", b"icnv")
        root["bwsp"] = {
            "WindowBounds": "{{120, 120}, {640, 324}}",
            "ContainerShowSidebar": False,
            "ShowSidebar": False,
            "ShowToolbar": False,
            "ShowStatusBar": False,
            "ShowPathbar": False,
            "ShowTabView": False,
        }
        root["icvp"] = {
            "viewOptionsVersion": 1,
            "backgroundType": 2,
            "backgroundImageAlias": background_alias,
            "arrangeBy": "none",
            "gridSpacing": 100.0,
            "gridOffsetX": 0.0,
            "gridOffsetY": 0.0,
            "iconSize": 96.0,
            "textSize": 14.0,
            "labelOnBottom": True,
        }
        # Center each icon in the corresponding panel in the 640 × 324 pt artwork.
        layout[app_name]["Iloc"] = (168, 206)
        layout["Applications"]["Iloc"] = (472, 206)


if __name__ == "__main__":
    write_layout(Path(sys.argv[1]), sys.argv[2])
