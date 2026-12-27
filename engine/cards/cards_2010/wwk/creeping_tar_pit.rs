// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Tar Pit
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {B}.
//! {1}{U}{B}: Until end of turn, this land becomes a 3/2 blue and black Elemental creature. It's
//! still a land. It can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreepingTarPit
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{1}{U}{B}"))).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
                    Modification::SetColors(Colors::BLUE.union(Colors::BLACK)),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Elemental),
                ],
                Duration::EndOfTurn,
            ),
            modify(
                this(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
