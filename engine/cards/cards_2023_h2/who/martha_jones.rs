// Generated from the card store by `just card header`: notes go below the end marker.
//! Martha Jones {2}{U}
//! Legendary Creature — Human Cleric, 3/2
//!
//! Woman Who Walked the Earth — When Martha Jones enters, investigate. (Create a Clue token. It's
//! an artifact with "{2}, Sacrifice this token: Draw a card.")
//! Whenever you sacrifice a Clue, Martha Jones and up to one other target creature can't be blocked
//! this turn.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

/// "Martha Jones and up to one other target creature".
const BOTH: Objects = Objects::And(&this(), &target());

const UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(BOTH),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::MarthaJones
    .abilities(&[
        when_enters(&investigate()),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Clue)),
                )
            },
        )
        .target(&TargetSpec::creature().other().optional())
        .effect(&change_rule(&UNBLOCKABLE, Duration::EndOfTurn)),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .flavor_words(&[FlavorWord::new(0, "Woman Who Walked the Earth")])
    .card()
    .creating(&[&crate::tokens::CLUE]);
