// Generated from the card store by `just card header`: notes go below the end marker.
//! Mourner's Shield {4}
//! Artifact
//!
//! Imprint — When this artifact enters, you may exile target card from a graveyard.
//! {2}, {T}: Prevent all damage that would be dealt this turn by a source of your choice that
//! shares a color with the exiled card.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHARES_A_COLOR: Filter = Filter::SharesColorWithObjects(&Objects::ExiledWithThis);

pub static CARD: CardDef = Printed::MournersShield
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&may(you(), &exile_linked(target()))),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&prevent_damage(
            Recipients::Both(Players::EachPlayer, permanents(Filter::Any)),
            Prevention::All,
            Some(&SHARES_A_COLOR),
            PreventSide::To,
            false,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mourner's Shield prevents the damage of a source that shares a color")
                .interaction(&[Card::LightningBolt])
                .permanents(
                    P0,
                    &[Permanent::new(Card::MournersShield).exiled_with(&[Card::LightningBolt])],
                )
                .battlefield(P0, &[Card::Plains, Card::Plains])
                .battlefield(P1, &[Card::Mountain])
                .hand(P1, &[Card::LightningBolt])
                .actions(&[
                    ME.passes(),
                    THEM.casts(Card::LightningBolt),
                    THEM.targets_player(ME),
                    ME.activates(Card::MournersShield, 1),
                    Resolve,
                    Resolve,
                    ME.life(20),
                ]),
        ];
}
