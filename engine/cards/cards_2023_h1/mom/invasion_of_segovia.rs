// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Segovia {2}{U}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, create two 1/1 blue Kraken creature tokens with trample.
//!
//! Caetus, Sea Tyrant of Segovia
//! Legendary Creature — Serpent, 3/3
//!
//! Noncreature spells you cast have convoke. (Your creatures can help cast those spells. Each
//! creature you tap while casting a noncreature spell pays for {1} or one mana of that creature's
//! color.)
//! At the beginning of your end step, untap up to four target creatures.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Invasion of Segovia // Caetus, Sea Tyrant of Segovia
static KRAKEN: CardDef = Token::KrakenToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfSegovia,
    PrintedShape::InvasionOfSegovia,
    &[
        Printed::InvasionOfSegovia.abilities(&[
            Ability::siege(),
            when_enters(&create_tokens(you(), &KRAKEN, 2)),
        ]),
        Printed::CaetusSeaTyrantOfSegovia.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::GrantPayment {
                    spells: Filter::Not(&Filter::Types(Types::CREATURE)),
                    keyword: Keywords::CONVOKE,
                },
                when: When::AsUsual,
            }),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .target(&TargetSpec::up_to(
                    4,
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&Effect::Untap(target())),
        ]),
    ],
)
.creating(&[&KRAKEN]);
