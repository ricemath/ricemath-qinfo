Will inspect PLAN.md and the existing lint standard implementation before making changes.
Will implement the packet's lint configuration, checker and gate requirements without changing numeric results.
Will verify with checker self-tests and tools/gate.sh, retaining Cargo.lock and generated fixtures.
Initial checker and self-test pass; all requested configuration files and gate steps already exist. Full gate is running. Checking conditional attribute coverage before making a focused checker improvement.
Reproduced R3 missing allow as the second cfg_attr entry. Implemented scanning of all conditional entries with quoted strings masked, and added regression cases to the required self-test; resolving lint feedback next.
