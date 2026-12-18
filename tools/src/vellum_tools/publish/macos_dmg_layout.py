"""Write the Finder settings for the mounted installer during packaging."""

from __future__ import annotations

import sys
from pathlib import Path

# These libraries are installed on the macOS packaging host and supply no stubs.
from ds_store import DSStore  # pyre-ignore[21]
from mac_alias import ALIAS_EJECTABLE_DISK, Alias  # pyre-ignore[21]


def write_layout(volume: Path, app_name: str) -> None:
    background = volume / ".background.tiff"
    # Build the alias on the disk image, where its volume identity and file ID will
    # still match after the image is compressed and mounted on another Mac.
    alias = Alias.for_file(str(background))
    # A fixed-disk alias can resolve to an older installer with the same volume
    # name. Mark the disk image as ejectable so macOS selects this volume.
    alias.volume.disk_type = ALIAS_EJECTABLE_DISK

    with DSStore.open(str(volume / ".DS_Store"), "w+") as layout:
        root = layout["."]
        root["vSrn"] = ("long", 1)
        root["icvl"] = (b"type", b"icnv")
        # Finder reads WindowBounds in Cocoa screen coordinates, whose origin is
        # the bottom-left corner of the screen, so a small y opens the window at
        # the bottom. Finder moves an off-screen window back onto the display, so
        # a very large y places it just below the menu bar on any screen size.
        root["bwsp"] = {
            "WindowBounds": "{{200, 100000}, {640, 324}}",
            "ContainerShowSidebar": False,
            "ShowSidebar": False,
            "ShowToolbar": False,
            "ShowStatusBar": False,
            "ShowPathbar": False,
            "ShowTabView": False,
        }
        # Finder ignores the entire icon view record if required fields are absent.
        root["icvp"] = {
            "viewOptionsVersion": 1,
            "backgroundType": 2,
            "backgroundColorRed": 1.0,
            "backgroundColorGreen": 1.0,
            "backgroundColorBlue": 1.0,
            "backgroundImageAlias": alias.to_bytes(),
            "arrangeBy": "none",
            "gridSpacing": 100.0,
            "gridOffsetX": 0.0,
            "gridOffsetY": 0.0,
            "scrollPositionX": 0.0,
            "scrollPositionY": 0.0,
            "showIconPreview": True,
            "showItemInfo": False,
            "iconSize": 96.0,
            "textSize": 14.0,
            "labelOnBottom": True,
        }
        # Center each icon in the corresponding panel in the 640 × 324 pt artwork.
        layout[app_name]["Iloc"] = (168, 206)
        layout["Applications"]["Iloc"] = (472, 206)


if __name__ == "__main__":
    write_layout(Path(sys.argv[1]), sys.argv[2])
