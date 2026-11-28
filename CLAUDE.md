# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source denylist, the fixture rule and the
citation rule. They apply to every task in this repository and override convenience.

Short form: never type a fixture value; never write a citation locator you did not read (the
ASHRAE Handbook was not read: write "as cited by PsychroLib", `read: via`); never read GPL or
LGPL code; do not publish or push; keep `tools/gate.sh` green.
