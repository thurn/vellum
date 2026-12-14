---
trigger: always_on
---
# Identifying and Reading Ignite Tickets

This repository tracks tasks and epics in Ignite. Users frequently refer to a
ticket by its bare ID without saying "ticket" or "Ignite".

## Recognizing a ticket ID

An Ignite ticket ID is five uppercase letters and digits, optionally followed by
one or more dot-separated child numbers (for example, a five-character root ID
for an epic or standalone task, or `<root>.<n>` / `<root>.<n>.<m>` for child
tasks).

When the user mentions an unfamiliar token that matches this shape, check
whether it is an Ignite ticket with `ignite show <id>` before searching the web
or asking the user what it refers to.

## Reading a ticket

- Run `ignite show <id>` to inspect the ticket's title, status, labels,
  dependencies, body, and acceptance criteria.
- Pass `--comments` to include comments, or `--history` to inspect status and
  edit history.
- If the ticket lists a `parent:` or carries `design:<section>` labels, run
  `ignite show <parent-id>` as well to read the epic's shared design sections.
- Run `ignite list` to see open tickets (`--all` includes closed tickets).
