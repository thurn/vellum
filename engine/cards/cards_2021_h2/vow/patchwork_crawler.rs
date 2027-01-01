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

    const CRAWLER: &str = Card::PatchworkCrawler;

    pub const SCENARIOS: &[Scenario] = &[
        // "This creature loses this ability" is about the borrowed ability, so as an Aura the
        // Crawler still has the one it prints. There are lands for every cost however the first is paid.
        Scenario::new("Patchwork Crawler with a Licid's ability keeps its own as an Aura")
            .interaction(&[Card::CalmingLicid])
            .battlefield(
                P0,
                &[
                    CRAWLER,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(P0, &[Card::CalmingLicid, Prop::Vanilla])
            .actions(&[
                ME.activates(CRAWLER, 0),
                ME.targets(Card::CalmingLicid),
                Resolve,
                ME.activates_lent(CRAWLER, 0, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.creature(CRAWLER, false),
                ME.has_subtype(CRAWLER, Subtype::Aura, true),
                ME.activates(CRAWLER, 0),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
    ];
}
