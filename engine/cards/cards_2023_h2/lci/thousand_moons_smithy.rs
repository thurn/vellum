// Generated from the card store by `just card header`: notes go below the end marker.
//! Thousand Moons Smithy {2}{W}{W}
//! Legendary Artifact
//!
//! When Thousand Moons Smithy enters, create a white Gnome Soldier artifact creature token with
//! "This token's power and toughness are each equal to the number of artifacts and/or creatures you
//! control."
//! At the beginning of your first main phase, you may tap five untapped artifacts and/or creatures
//! you control. If you do, transform Thousand Moons Smithy.
//!
//! Barracks of the Thousand
//! Legendary Artifact Land
//!
//! (Transforms from Thousand Moons Smithy.)
//! {T}: Add {W}.
//! Whenever you cast an artifact or creature spell using mana produced by Barracks of the Thousand,
//! create a white Gnome Soldier artifact creature token with "This token's power and toughness are
//! each equal to the number of artifacts and/or creatures you control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACTS_AND_CREATURES: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE));

const YOUR_ARTIFACTS_AND_CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    ARTIFACTS_AND_CREATURES,
    yours(),
])));

static GNOME_SOLDIER: CardDef = Token::GnomeSoldierToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &YOUR_ARTIFACTS_AND_CREATURES,
            &YOUR_ARTIFACTS_AND_CREATURES,
        )],
    })])
    .card();

static MAKES_GNOME: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::WheneverCast {
        spells: ARTIFACTS_AND_CREATURES,
        ability: AbilityIx::new(1),
    }),
};

pub static CARD: CardDef = card_with_shape(
    Card::ThousandMoonsSmithy,
    PrintedShape::ThousandMoonsSmithy,
    &[
        Printed::ThousandMoonsSmithy.abilities(&[
            when_enters(&create_tokens(you(), &GNOME_SOLDIER, 1)),
            Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
                &sequence(&[
                    may_pay_cost(
                        you(),
                        Cost::of_parts(&[CostPart::tap_n(ARTIFACTS_AND_CREATURES, 5)]),
                    ),
                    if_then(if_you_do(), &transform(this())),
                ]),
            ),
        ]),
        Printed::BarracksOfTheThousand.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)).spent_only(&MAKES_GNOME),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&create_tokens(
                you(),
                &GNOME_SOLDIER,
                1,
            )),
        ]),
    ],
)
.creating(&[&GNOME_SOLDIER]);
