package org.mage.test.cards.fixtures;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CheckMidTurnTest extends CardTestPlayerBase {

    @Test
    public void testGrowthWearsOff() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Giant Growth");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Giant Growth", "Grizzly Bears");
        checkStackSize("on the stack", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 1);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPT("pumped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears", 5, 5);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
    }
}
