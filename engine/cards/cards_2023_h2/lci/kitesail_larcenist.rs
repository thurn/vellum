// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitesail Larcenist {2}{U}
//! Creature — Human Pirate, 2/3
//!
//! Flying, ward {1}
//! When this creature enters, for each player, choose up to one other target artifact or creature
//! that player controls. For as long as this creature remains on the battlefield, the chosen
//! permanents become Treasure artifacts with "{T}, Sacrifice this artifact: Add one mana of any
//! color" and lose all other abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Artifact or creature that player controls", for each player.
const TREASURE_TO_BE: TargetSpec =
    TargetSpec::permanent(Filter::Types(Types::ARTIFACT.union(Types::CREATURE)))
        .for_each_player()
        .other();

pub static CARD: CardDef = Printed::KitesailLarcenist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        when_enters(&modify(
            target(),
            &[
                Modification::SetTypes(Types::ARTIFACT),
                Modification::SetSubtype(Subtype::Treasure),
                Modification::LoseAllAbilities,
                Modification::grant(0),
            ],
            Duration::WhileSource(SourceBound::REMAINS),
        ))
        .target(&TREASURE_TO_BE),
    ])
    .grants(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet::any_color(1),
    )])
    .card();
