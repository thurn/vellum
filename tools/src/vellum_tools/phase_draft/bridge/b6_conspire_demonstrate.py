"""Conspire and demonstrate, the keywords that copy a spell as it is cast.

Phase lists both as bare strings, `"Conspire"` and `"Demonstrate"`, with no trigger node
spelling out either ability. Conspire becomes `CastingOption::Conspire` on the face's
`.casting(&[..])`: its tap of two untapped creatures that share a color with the spell is the
option's cost, and its copy is the option's cast trigger. Demonstrate becomes
`Ability::DEMONSTRATE`, the cast trigger that copies the spell for its controller and for a
chosen opponent. Each reader accepts only the line the keyword prints without its reminder
text (`Conspire`, `Demonstrate`), and rejects a keyword given a parameter.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Unsupported
from ..registry import KEYWORDS
from .b6_extort_squad import printed_line


def bare(value: object, keyword: str, build: Build) -> None:
    """Accepts a keyword with no parameter whose line the card prints as `keyword`."""
    if value is not None:
        raise Unsupported(
            f"keyword:{keyword}: unsupported {value!r}", f"keyword:{keyword}"
        )
    printed_line(build, keyword, keyword)


def conspire(value: object, build: Build) -> None:
    """Conspire: the casting option that taps two creatures and copies the spell."""
    bare(value, "Conspire", build)
    build.casting.append("CastingOption::Conspire")
    return None


def demonstrate(value: object, build: Build) -> Ability:
    """Demonstrate: `Ability::DEMONSTRATE`."""
    bare(value, "Demonstrate", build)
    return Ability("Ability::DEMONSTRATE")


KEYWORDS.register("Conspire", conspire)
KEYWORDS.register("Demonstrate", demonstrate)
