// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Keyrune {3}
//! Artifact
//!
//! {T}: Add {U} or {B}.
//! {U}{B}: This artifact becomes a 2/2 blue and black Horror artifact creature until end of turn
//! and can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 6f8ffdfe9085, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirKeyrune
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{U}{B}"))).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                    Modification::SetColors(Colors::BLUE.union(Colors::BLACK)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetSubtype(Subtype::Horror),
                ],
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
    .wordings(&[Wording::of(1).joined(&[Join::AndShared])])
    .card();
