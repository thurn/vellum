// Generated from the card store by `just card header`: notes go below the end marker.
//! Kellan, Inquisitive Prodigy {2}{G}{U}
//! Legendary Creature — Human Faerie Detective, 3/4
//!
//! Flying, vigilance
//! Whenever Kellan attacks, destroy up to one target artifact. If you controlled that permanent,
//! draw a card.
//!
//! Tail the Suspect {G}{U}
//! Sorcery — Adventure
//!
//! Investigate. You may play an additional land this turn. (Then exile this card. You may cast the
//! creature later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};

const ADDITIONAL_LAND: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ExtraLandPlays(1),
    when: When::AsUsual,
};

pub static CARD: CardDef = card_with_shape(
    Card::KellanInquisitiveProdigy,
    PrintedShape::KellanInquisitiveProdigy,
    &[
        Printed::KellanInquisitiveProdigy
            .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
            .abilities(&[Ability::triggered(&Trigger::ATTACKS)
                .target(&TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                ))
                .effect(&sequence(&[
                    destroy(target()),
                    if_then(
                        Condition::WasControlledBy(target(), &Players::You),
                        &draw(you(), 1),
                    ),
                ]))]),
        Printed::TailTheSuspect.abilities(&[Ability::spell().effect(&sequence(&[
            investigate(),
            change_rule(&ADDITIONAL_LAND, Duration::EndOfTurn),
        ]))]),
    ],
)
.creating(&[&CLUE]);
