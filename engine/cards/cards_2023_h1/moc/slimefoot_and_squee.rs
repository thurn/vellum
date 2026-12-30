// Generated from the card store by `just card header`: notes go below the end marker.
//! Slimefoot and Squee {B}{R}{G}
//! Legendary Creature — Fungus Goblin, 3/3
//!
//! Whenever Slimefoot and Squee enters or attacks, create a 1/1 green Saproling creature token.
//! {1}{B}{R}{G}, Sacrifice a Saproling: Return this card and up to one other target creature card
//! from your graveyard to the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Slimefoot and Squee
static SAPROLING: CardDef = Token::SaprolingToken.card();
static CREATE_SAPROLING: Effect = create_tokens(you(), &SAPROLING, 1);

pub static CARD: CardDef = Printed::SlimefootAndSquee
    .abilities(&[
        when_enters(&CREATE_SAPROLING),
        whenever_attacks(&CREATE_SAPROLING).in_paragraph_before(),
        Ability::activated(Cost::of(
            mana("{1}{B}{R}{G}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Saproling))],
        ))
        .in_zones(ZoneSet::GRAVEYARD)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&put_onto_battlefield(&PutOnto {
            objects: Objects::And(&this(), &target()),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))
        .as_a_sorcery(),
    ])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PAIR: &str = Card::SlimefootAndSquee;
    const BEAR: &str = Prop::GreenCreature;
    const CREMATE: &str = Card::Cremate;
    const SAPROLING: &str = "Saproling Token";

    const SAPROLINGS: &[Permanent] = &[Permanent::token(SAPROLING)];

    const fn returning(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(
                P0,
                &[Card::Swamp, Card::Mountain, Card::Forest, Card::Forest],
            )
            .permanents(P0, SAPROLINGS)
            .graveyard(P0, &[PAIR, BEAR])
    }

    pub const SCENARIOS: &[Scenario] = &[
        returning("both cards return together").actions(&[
            ME.activates(PAIR, 2),
            ME.target_count(1),
            Resolve,
            ME.controls(PAIR, 1),
            ME.controls(BEAR, 1),
        ]),
        returning("with its only target gone, Slimefoot and Squee stays in the graveyard")
            .interaction(&[CREMATE])
            .hand(P1, &[CREMATE])
            .battlefield(P1, &[Card::Swamp])
            .actions(&[
                ME.activates(PAIR, 2),
                ME.target_count(1),
                THEM.casts(CREMATE),
                THEM.targets(BEAR),
                Resolve,
                ME.has(Zone::Graveyard, PAIR, 1),
                ME.controls(PAIR, 0),
            ]),
    ];
}
