// Generated from the card store by `just card header`: notes go below the end marker.
//! Patchwork Crawler {1}{U}
//! Creature — Zombie Horror, 1/2
//!
//! {2}{U}: Exile target creature card from your graveyard and put a +1/+1 counter on this creature.
//! This creature has all activated abilities of all creature cards exiled with it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LENT: Lent = Lent {
    from: LentFrom::ExiledWithThis(Filter::Types(Types::CREATURE)),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::PatchworkCrawler
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile_linked(target()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SORCERER: &str = Card::ProdigalSorcerer;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Patchwork Crawler has the ability of the creature card it exiled")
                .interaction(&[SORCERER])
                .battlefield(
                    P0,
                    &[
                        Card::PatchworkCrawler,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .graveyard(P0, &[SORCERER])
                .actions(&[
                    ME.activates(Card::PatchworkCrawler, 0),
                    Resolve,
                    ME.activates_lent(Card::PatchworkCrawler, 0, 0),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(19),
                ]),
        ];
}
