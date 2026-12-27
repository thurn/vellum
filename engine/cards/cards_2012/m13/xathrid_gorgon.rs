// Generated from the card store by `just card header`: notes go below the end marker.
//! Xathrid Gorgon {5}{B}
//! Creature — Gorgon, 3/6
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! {2}{B}, {T}: Put a petrification counter on target creature. It gains defender and becomes a
//! colorless artifact in addition to its other types. Its activated abilities can't be activated.
//! (A creature with defender can't attack.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XathridGorgon
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Petrification, 1),
                modify(
                    target(),
                    &[
                        Modification::AddKeywords(Keywords::DEFENDER),
                        Modification::SetColors(Colors::NONE),
                        Modification::AddTypes(Types::ARTIFACT),
                    ],
                    Duration::Indefinite,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::EachPlayer,
                        what: Governed::ActivateAbilitiesOf(target()),
                        when: When::Never,
                    },
                    Duration::Indefinite,
                ),
            ])),
    ])
    .card();
