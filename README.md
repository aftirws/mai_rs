# mai-rs

A tiny pure std Rust library, exposing a single wrapper type: `MinAccessInterval`, which prevents mutable access to inner data unless a predetermined time period (`Duration`) has elapsed since last mutable access.
