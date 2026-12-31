// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Amity {3}{W}
//! Creature — Griffin, 2/2
//!
//! Flying
//! When this creature enters, exile the top eight cards of your library. You may cast an Aura spell
//! from among them without paying its mana cost. Then put the rest on the bottom of your library in
//! a random order.
//! Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of Auras
//! you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An Aura spell", read of the face that would be cast (see CR 601.3e).
static AURA_SPELL: CastTerms = CastTerms::FREE.spells(&Filter::Subtype(Subtype::Aura));

const AURAS_YOU_CONTROL: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::HeraldOfAmity
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            exile(top_of_library(&you(), 8)),
            may_cast_on(you(), Objects::ExiledThisWay, &AURA_SPELL),
            put_into_library(Objects::ExiledThisWay, LibraryPosition::BottomRandom),
        ])),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &AURAS_YOU_CONTROL,
                    &AURAS_YOU_CONTROL,
                )],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HERALD: &str = Card::HeraldOfAmity;
    const AURA: &str = Card::Pacifism;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Herald of Amity casts an Aura spell from among the exiled cards")
                .hand(P0, &[HERALD])
                .battlefield(P0, &[Card::Plains; 4])
                .battlefield(P1, &[BEARS])
                .library(P0, &[AURA, Card::Forest])
                .interaction(&[AURA])
                .actions(&[
                    ME.casts(HERALD),
                    Resolve,
                    Resolve,
                    ME.chooses(DecisionKind::CastOffer, AURA),
                    ME.targets(BEARS),
                    Resolve,
                    ME.controls(AURA, 1),
                    ME.has(Zone::Exile, AURA, 0),
                ]),
        ];
}
