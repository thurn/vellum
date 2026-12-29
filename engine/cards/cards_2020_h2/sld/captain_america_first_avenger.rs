// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America, First Avenger {R}{W}{U}
//! Legendary Creature — Human Soldier Hero, 4/4
//!
//! Throw ... — {3}, Unattach an Equipment from Captain America: He deals damage equal to that
//! Equipment's mana value divided as you choose among one, two, or three targets.
//! ... Catch — At the beginning of combat on your turn, attach up to one target Equipment you
//! control to Captain America.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT: Filter = Filter::Subtype(Subtype::Equipment);

pub static CARD: CardDef = Printed::CaptainAmericaFirstAvenger
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::UnattachFromSource(&EQUIPMENT)],
        ))
        .target(&TargetSpec::any_target().range(1, 3))
        .effect(&Effect::DealDamage {
            to: Recipients::target(vellum_card::SpecIx::new(0)),
            amount: Amount::Divided {
                spec: vellum_card::SpecIx::new(0),
                total: vellum_card::DividedTotal::Of(&Amount::ManaValue(Objects::Paid(
                    CostAction::Unattach,
                ))),
            },
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[EQUIPMENT, yours()])).optional())
            .effect(&attach(target(), this())),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Throw ..."),
        FlavorWord::new(1, "... Catch"),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
