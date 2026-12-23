story table 780x360 phone
// An open game's Join pressed: it reads Connecting…, with Cancel.
message {"kind":"response","command":"list_agents","value":[{"description":{"id":"agent-pimc72-hidden-30m-anchor-description"},"name":"pimc72-hidden-30m-anchor","title":{"id":"agent-pimc72-hidden-30m-anchor-title"}}]}
message {"kind":"event","event":"vellum-client-open","payload":"start"}
message {"kind":"response","command":"watch_lobbies","request":true,"value":null}
message {"kind":"event","event":"vellum-client-lobbies","payload":[{"invite":"dandan-invite","host":"Sam","format":"dandan","open_seats":1,"seats":2},{"invite":"commander-invite","host":"Alex","format":"commander","open_seats":2,"seats":4}]}
message {"kind":"response","command":"watch_lobbies","request":false,"value":null}
message {"kind":"response","command":"join","value":null}
action still
action press button "Multiplayer"
action still
action wheel region "menu body" 0,-8000
action still
action press region "Open game 2" > button "Join"
action still
