// Generated from the card store by `just card header`: notes go below the end marker.
//! Eccentric Apprentice {2}{U}
//! Creature — Tiefling Wizard, 2/2
//!
//! Flying
//! When this creature enters, venture into the dungeon. (Enter the first room or advance to the
//! next room.)
//! At the beginning of combat on your turn, if you've completed a dungeon, up to one target
//! creature becomes a Bird with base power and toughness 1/1 and flying until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VENTURE: &[&CardDef] = &[
    &crate::tafr::lost_mine_of_phandelver::CARD,
    &crate::tafr::dungeon_of_the_mad_mage::CARD,
    &crate::tafr::tomb_of_annihilation::CARD,
];

pub static CARD: CardDef = Printed::EccentricApprentice
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&venture(you())),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CompletedDungeon(Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetSubtype(Subtype::Bird),
                    Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(VENTURE);
