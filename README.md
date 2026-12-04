# Maple Run

A fork of Nan Ha’s three-track autumn railway runner. Dodge trains, collect maple leaves, and jump or roll through four seasonal environments. Rust and WebAssembly generate tileable normal maps for water, ballast, roof tiles, and wood.

The opening screen supports two-finger pinch zoom on portrait phones. Rust builds the production site and serves the local development preview.

From the directory containing `package.json`, use `npm run dev` to start the development server, and use `npm run build` to produce a build.

The browser entry point is [index.html](index.html). Keep it alongside the other project files when serving a local copy so the browser can load its supporting assets.
