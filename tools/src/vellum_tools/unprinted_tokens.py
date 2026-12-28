"""Tokens and emblems that no Scryfall printing has, and type lines that a printing has wrong."""

from __future__ import annotations

Json = dict[str, object]

_CAMARID_TOKEN: Json = {
    "name": "Camarid Token",
    "oracle_id": "85a92546-0b35-5e45-ab15-2948c03934e7",
    "scryfall_id": "f78617d8-f2ac-597b-892c-a97b9965ebd4",
    "set": "tsp",
    "collector_number": "",
    "layout": "token",
    "artist": "",
    "keywords": [],
    "faces": [
        {
            "name": "Camarid Token",
            "mana_cost": "",
            "type_line": "Token Creature — Camarid",
            "oracle_text": "",
            "power": "1",
            "toughness": "1",
            "colors": ["U"],
            "side": "front",
        }
    ],
}

# Tokens and emblems that were never printed, so Scryfall has no record of them, by the name of the card
# that makes them. Each is the record a printing would give, read from the maker's Oracle
# text, under fixed ids of its own (uuid5 of its name), which name no Scryfall image, so the
# app draws it without art.
UNPRINTED_TOKENS: dict[str, list[Json]] = {
    # Its color, creature type and size are what the artifact chose and counts, and its name
    # follows from the type, so the record says none of them.
    "Riptide Replicator": [
        {
            "name": "Creature Token",
            "oracle_id": "aa4f7c4d-b023-5c5e-8293-6ea19fbba1a7",
            "scryfall_id": "16f7ff28-1f3a-50ed-ac53-59e7e0f86b93",
            "set": "ons",
            "collector_number": "",
            "layout": "token",
            "artist": "",
            "keywords": [],
            "faces": [
                {
                    "name": "Creature Token",
                    "mana_cost": "",
                    "type_line": "Token Creature",
                    "oracle_text": "",
                    "power": "*",
                    "toughness": "*",
                    "colors": [],
                    "side": "front",
                }
            ],
        }
    ],
    "Sarpadian Empires, Vol. VII": [_CAMARID_TOKEN],
    "Homarid Spawning Bed": [_CAMARID_TOKEN],
    "Master of the Hunt": [
        {
            "name": "Wolves of the Hunt",
            "oracle_id": "3b9bc0a5-3cb7-54f1-b5eb-dbc73164d8e8",
            "scryfall_id": "dc63a476-da19-5dbb-a22b-abdbefa52afb",
            "set": "leg",
            "collector_number": "",
            "layout": "token",
            "artist": "",
            "keywords": [],
            "faces": [
                {
                    "name": "Wolves of the Hunt",
                    "mana_cost": "",
                    "type_line": "Token Creature — Wolf",
                    "oracle_text": "Bands with other creatures named Wolves of the Hunt.",
                    "power": "1",
                    "toughness": "1",
                    "colors": ["G"],
                    "side": "front",
                }
            ],
        }
    ],
    "Karn, Living Legacy": [
        {
            "name": "Karn, Living Legacy Emblem",
            "oracle_id": "53ba0bcf-3c07-5cf6-aec9-8ebdb05426f7",
            "scryfall_id": "dfdaaab5-17b9-5572-a039-38873c02977b",
            "set": "dmu",
            "collector_number": "",
            "layout": "emblem",
            "artist": "",
            "keywords": [],
            "faces": [
                {
                    "name": "Karn, Living Legacy Emblem",
                    "mana_cost": "",
                    "type_line": "Emblem",
                    "oracle_text": "Tap an untapped artifact you control: This emblem deals 1 "
                    "damage to any target.",
                    "colors": [],
                    "side": "front",
                }
            ],
        }
    ],
    "Nested Ghoul": [
        {
            "name": "Phyrexian Zombie Token",
            "oracle_id": "c1a8023e-ee81-5cbd-80e1-cdd03fd6aa94",
            "scryfall_id": "f6c63001-3ce1-5f25-b9e2-e421db593dbb",
            "set": "mbs",
            "collector_number": "",
            "layout": "token",
            "artist": "",
            "keywords": [],
            "faces": [
                {
                    "name": "Phyrexian Zombie Token",
                    "mana_cost": "",
                    "type_line": "Token Creature — Phyrexian Zombie",
                    "oracle_text": "",
                    "power": "2",
                    "toughness": "2",
                    "colors": ["B"],
                    "side": "front",
                }
            ],
        }
    ],
    "Dune-Brood Nephilim": [
        {
            "name": "Sand Token",
            "oracle_id": "be1903ee-7b67-5e61-88e0-d33d096cc3e4",
            "scryfall_id": "4ab96b8b-579a-5c10-b263-c106cb0da00a",
            "set": "gpt",
            "collector_number": "",
            "layout": "token",
            "artist": "",
            "keywords": [],
            "faces": [
                {
                    "name": "Sand Token",
                    "mana_cost": "",
                    "type_line": "Token Creature — Sand",
                    "oracle_text": "",
                    "power": "1",
                    "toughness": "1",
                    "colors": [],
                    "side": "front",
                },
            ],
        },
    ],
}

# Token type lines that Scryfall has not brought up to date with the Oracle text of the card
# that makes the token, by the token's name: the line Scryfall has, and the line the maker's text
# gives. "Create Tamiyo's Notebook, a legendary colorless Book artifact token": Tamiyo,
# Compleated Sage, whose token was printed before Book was an artifact type. An entry changes
# nothing once Scryfall's own line is right.
TOKEN_TYPE_LINES: dict[str, tuple[str, str]] = {
    "Tamiyo's Notebook": (
        "Token Legendary Artifact",
        "Token Legendary Artifact — Book",
    ),
}
