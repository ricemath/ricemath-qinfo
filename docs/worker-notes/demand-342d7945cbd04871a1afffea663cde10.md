start: read AGENTS.md, pin libm, add tests plain_api/edge_inputs/properties/api_names
libm pinned; next write tests/plain_api.rs edge_inputs.rs properties.rs api_names.rs
wrote plain_api.rs; need compile+WRITE_PINS (before src fixes)
plain_api.rs + tsv done, passing; next edge_inputs.rs
edge_inputs.rs written; faults found: concurrence_pure,i_concurrence,density_from_ket (fixed w/ finite_result in error.rs); fixing apply_kraus, complementary_channel, ptm_from_kraus
properties, api_names, gaps done; next: gate step, changelog, fmt/clippy, run gate
