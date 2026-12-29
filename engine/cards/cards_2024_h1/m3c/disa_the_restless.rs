// Generated from the card store by `just card header`: notes go below the end marker.
//! Disa the Restless {2}{B}{R}{G}
//! Legendary Creature — Human Scout, 5/6
//!
//! Whenever a Lhurgoyf permanent card is put into your graveyard from anywhere other than the
//! battlefield, put it onto the battlefield.
//! Whenever one or more creatures you control deal combat damage to a player, create a Tarmogoyf
//! token.
// End of the generated card header.

use crate::prelude::*;

use vellum_card::Subject;

const FROM_ELSEWHERE: Trigger = Trigger::put_into_graveyard_from(
    ZoneSet::ALL.without(ZoneSet::BATTLEFIELD),
    Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Lhurgoyf),
        Filter::Types(Types::PERMANENT),
    ])),
)
.whose(Players::You);
const COMBAT: Trigger = Trigger::combat_damage_batch(creature_you_control(), Players::EachPlayer);

const CARD_TYPES: Amount = Amount::CardTypesAmong(&Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Any,
});

static GOYF: CardDef = Token::Tarmogoyf
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&CARD_TYPES, &Amount::Plus(1, &CARD_TYPES))],
    })])
    .card();

pub static CARD: CardDef = Printed::DisaTheRestless
    .abilities(&[
        Ability::triggered(&FROM_ELSEWHERE).effect(&return_to_battlefield(that_card())),
        Ability::triggered(&COMBAT).effect(&create_tokens(you(), &GOYF, 1)),
    ])
    .card()
    .creating(&[&GOYF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DISA: &str = Card::DisaTheRestless;
    const GOYF: &str = Card::Tarmogoyf;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two attackers hitting one player make a single Tarmogoyf that counts both graveyards")
            .battlefield(P0, &[DISA, Prop::GreenCreature])
            .graveyard(P0, &[Card::Forest])
            .graveyard(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DISA),
                ME.attacks_with(Prop::GreenCreature),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                ME.controls(GOYF, 1),
                ME.token_pt(GOYF, 2, 3),
            ]),
        Scenario::new("Disa puts a milled Lhurgoyf onto the battlefield but leaves a dead one in the graveyard")
            .interaction(&[Card::Millstone, Card::LightningBolt])
            .battlefield(P0, &[DISA, Card::Millstone, Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[GOYF, Card::Island])
            .actions(&[
                ME.activates(Card::Millstone, 0),
                ME.targets_player(ME),
                Resolve,
                Resolve,
                ME.controls(GOYF, 1),
                ME.casts(Card::LightningBolt),
                ME.targets(GOYF),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, GOYF, 1),
            ]),
    ];
}
