story table 1728x1117 desktop
// Open a deck dropdown on the Constructed page: the list slides out of its field.
message {"kind":"response","command":"list_agents","value":[{"description":{"id":"agent-pimc72-hidden-30m-anchor-description"},"name":"pimc72-hidden-30m-anchor","title":{"id":"agent-pimc72-hidden-30m-anchor-title"}}]}
message {"kind":"event","event":"vellum-client-open","payload":"amethyst"}
action still
action press button "Single Player"
action step 500ms
action press button "Constructed"
action step 500ms
action press button "OPPONENT'S DECK"
action step 60ms
