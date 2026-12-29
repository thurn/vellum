// Generated from the card store by `just card header`: notes go below the end marker.
//! Aminatou's Augury {6}{U}{U}
//! Sorcery
//!
//! Exile the top eight cards of your library. You may put a land card from among them onto the
//! battlefield. Until end of turn, for each nonland card type, you may cast a spell of that type
//! from among the exiled cards without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AminatousAugury
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&Players::You, 8)),
        may_choose(
            you(),
            matching(&Objects::ExiledThisWay, Filter::Types(Types::LAND)),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::CastOncePerType(Objects::ExiledThisWay),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
