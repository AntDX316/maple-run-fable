# Maple Run

A fork of Nan Ha’s three-track autumn railway runner. Dodge trains, collect maple leaves, and jump or roll through four seasonal environments. Rust and WebAssembly generate tileable normal maps for water, ballast, roof tiles, and wood.

The opening screen supports two-finger pinch zoom on portrait phones. Rust builds the production site and serves the local development preview.

Install the locked frontend dependencies with `deno install --frozen --node-modules-dir=auto` from the repository root. Build the site with `cargo run --locked --bin package-site`. Start the local development server with `cargo run --locked --features dev --bin serve-site -- --host`. Preview the production build with `cargo run --locked --features dev --bin serve-site -- --preview`.

The browser entry point is [index.html](index.html). Keep it alongside the other project files when serving a local copy so the browser can load its supporting assets.
