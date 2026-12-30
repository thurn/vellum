// Generated from the card store by `just card header`: notes go below the end marker.
//! Moira Brown, Guide Author {1}{R}{W}
//! Legendary Creature — Human Citizen, 2/3
//!
//! When Moira Brown enters, create a colorless Book Equipment artifact token named Wasteland
//! Survival Guide with "Equipped creature gets +1/+1 for each quest counter among permanents you
//! control" and equip {1}.
//! Whenever you attack, put a quest counter on target nonland permanent you control.
// End of the generated card header.

use crate::prelude::*;
static WASTELAND_SURVIVAL_GUIDE: CardDef = unprinted_token(
    "Wasteland Survival Guide",
    Supertypes::NONE,
    Types::ARTIFACT,
    Subtypes::of(&[Subtype::Book, Subtype::Equipment]),
    Colors::NONE,
    None,
)
.abilities(&[
    Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Counters(
                permanents_controlled_by(&Players::You, Filter::Any),
                CounterKind::Quest,
            ),
            &Amount::Counters(
                permanents_controlled_by(&Players::You, Filter::Any),
                CounterKind::Quest,
            ),
            PtSigns::Plus,
        )],
    }),
    Ability::equip(ManaCost::generic(1)),
])
.wordings(&[Wording::of(0).says_among()])
.card();

pub static CARD: CardDef = Printed::MoiraBrownGuideAuthor
    .abilities(&[
        when_enters(&create_tokens(you(), &WASTELAND_SURVIVAL_GUIDE, 1)),
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::Quest, 1)),
    ])
    .card()
    .creating(&[&WASTELAND_SURVIVAL_GUIDE]);
