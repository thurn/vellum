// Generated from the card store by `just card header`: notes go below the end marker.
//! Emeritus of Truce {1}{W}{W}
//! Creature — Cat Cleric, 3/3
//!
//! When this creature enters, target player creates a 1/1 white and black Inkling creature token
//! with flying. Then if an opponent controls more creatures than you, this creature becomes
//! prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Swords to Plowshares {W}
//! Instant
//!
//! Exile target creature. Its controller gains life equal to its power.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INKLING: CardDef = Token::InklingTokenWb11.keywords(Keywords::FLYING).card();

const CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[creature(), yours()])));

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::EmeritusOfTruceSwordsToPlowshares,
    PrintedShape::EmeritusOfTruce,
    &[
        Printed::EmeritusOfTruce
            .abilities(&[when_enters(&sequence(&[
                create_tokens(target_player(), &INKLING, 1),
                if_then(
                    Condition::Compare(
                        Amount::Most(Players::EachOpponent, &CREATURES),
                        Comparison::MoreThan,
                        CREATURES,
                    ),
                    &PREPARE,
                ),
            ]))
            .target(&TargetSpec::player())])
            .wordings(&[Wording::of(0).joined(&[Join::StopThen])]),
        Printed::SwordsToPlowshares.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                exile(target()),
                Effect::GainLife {
                    player: its_controller(),
                    amount: Amount::Power(target()),
                },
            ]))]),
    ],
)
.creating(&[&INKLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Emeritus of Truce counts the Inkling its target creates")
                .interaction(&[Card::GrizzlyBears])
                .battlefield(P0, &[Card::Plains; 3])
                .battlefield(P1, &[Card::GrizzlyBears])
                .hand(P0, &[Card::EmeritusOfTruceSwordsToPlowshares])
                .actions(&[
                    ME.casts("Emeritus of Truce"),
                    Resolve,
                    ME.targets_player(THEM),
                    Resolve,
                    ME.has(Zone::Exile, "Swords to Plowshares", 1),
                ]),
        ];
}
