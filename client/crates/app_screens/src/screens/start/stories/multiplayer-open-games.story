story table 1728x1117 desktop
// Two past opponents are hosting, including a Commander room with two open seats.
message {"kind":"response","command":"list_agents","value":[{"description":{"id":"agent-pimc72-hidden-30m-anchor-description"},"name":"pimc72-hidden-30m-anchor","title":{"id":"agent-pimc72-hidden-30m-anchor-title"}}]}
message {"kind":"event","event":"vellum-client-open","payload":"start"}
message {"kind":"response","command":"watch_lobbies","request":true,"value":null}
message {"kind":"event","event":"vellum-client-lobbies","payload":[{"invite":"dandan-invite","host":"Sam","format":"dandan","open_seats":1,"seats":2},{"invite":"commander-invite","host":"Alex","format":"commander","open_seats":2,"seats":4}]}
action still
action press button "Multiplayer"
action still
