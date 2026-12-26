// Generated from the card store by `just card header`: notes go below the end marker.
//! Niko Defies Destiny {1}{W}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You gain 2 life for each foretold card you own in exile.
//! II — Add {W}{U}. Spend this mana only to foretell cards or cast spells that have foretell.
//! III — Return target card with foretell from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOR_FORETELL: ManaRestriction = ManaRestriction {
    cast: Filter::HasForetell,
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::FORETELL),
    rider: None,
};

pub static CARD: CardDef = Printed::NikoDefiesDestiny
    .abilities(&[
        Ability::chapter(1).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::Count(&Objects::All {
                    zone: Zone::Exile,
                    filter: Filter::All(&[Filter::Foretold, Filter::Owned(&Players::You)]),
                }),
            ),
        }),
        Ability::chapter(2).effect(&sequence(&[
            add_restricted_mana_of_kind(you(), ManaColor::White, Amount::Fixed(1), &FOR_FORETELL),
            add_restricted_mana_of_kind(you(), ManaColor::Blue, Amount::Fixed(1), &FOR_FORETELL),
        ])),
        Ability::chapter(3)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::HasForetell,
                Filter::Whose(&Players::You),
            ])))
            .effect(&return_to_hand(target())),
    ])
    .card();
