// Generated from the card store by `just card header`: notes go below the end marker.
//! Daredevil, Man Without Fear {2}{R}{W}
//! Legendary Creature — Human Hero, 3/4
//!
//! Vigilance, haste
//! Radar Sense — You may look at the top card of your library any time.
//! Whenever you attack, you may exile the top card of your library. If that card is a Hero card,
//! Daredevil gets +2/+1 until end of turn. You may play that card this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaredevilManWithoutFear
    .keywords(Keywords::HASTE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&may(
            you(),
            &sequence(&[
                exile(top_of_library(&you(), 1)),
                if_then(
                    Condition::Is(those(), Filter::Subtype(Subtype::Hero)),
                    &modify(this(), &[Modification::ModifyPt(2, 1)], Duration::EndOfTurn),
                ),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played(),
                ),
            ]),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Radar Sense")])
    .card();
