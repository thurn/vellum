package org.mage.test.cards.fixtures;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.abilities.keyword.FlyingAbility;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CloneChoiceTest extends CardTestPlayerBase {

    @Test
    public void testCloneCopiesAngel() {
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, "Clone");
        addCard(Zone.BATTLEFIELD, playerB, "Serra Angel");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Clone");
        setChoice(playerA, true); // copy a creature
        setChoice(playerA, "Serra Angel");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Serra Angel", 1);
        assertPermanentCount(playerB, "Serra Angel", 1);
        assertPowerToughness(playerA, "Serra Angel", 4, 4);
        assertAbility(playerA, "Serra Angel", FlyingAbility.getInstance(), true);
    }
}
