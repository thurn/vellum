// Generated from the card store by `just card header`: notes go below the end marker.
//! Cactus Preserve
//! Land — Desert
//!
//! This land enters tapped.
//! {T}: Add one mana of any type that a land you control could produce.
//! {3}: Until end of turn, this land becomes an X/X green Plant creature with reach, where X is the
//! greatest mana value among your commanders. It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LAND_YOU_CONTROL: Filter = Filter::All(&[Filter::Types(Types::LAND), yours()]);
static TERMS: [Term; 1] = [Term::could_produce(&LAND_YOU_CONTROL)];

const COMMANDER_MV: Amount = Amount::GreatestCommanderManaValue(Players::You);

pub static CARD: CardDef = Printed::CactusPreserve
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(Cost::TAP, &TERMS),
        Ability::activated(Cost::mana(mana("{3}")))
            .where_x()
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&COMMANDER_MV, &COMMANDER_MV),
                    Modification::SetColors(Colors::GREEN),
                    Modification::AddKeywords(Keywords::REACH),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Plant),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CACTUS: &str = Card::CactusPreserve;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("It takes the greater mana value of two partners, not their sum")
                .format(GameFormat::Commander)
                .commander(P0, Card::ThrasiosTritonHero)
                .commander(P0, Card::TymnaTheWeaver)
                .command_zone(P0, &[Card::ThrasiosTritonHero, Card::TymnaTheWeaver])
                .command_zone(P1, &[Prop::Flier])
                .battlefield(P0, &[CACTUS, FOREST, FOREST, FOREST])
                .interaction(&[Card::ThrasiosTritonHero, Card::TymnaTheWeaver])
                .actions(&[ME.activates(CACTUS, 2), Resolve, ME.pt(CACTUS, 3, 3)]),
        ];
}
