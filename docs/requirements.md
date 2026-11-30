---
title: Requirements
weight: 3
---

The spatie-laravel-translatable package requires **Rust 1.99+** and uses edition **2024**.

This private package depends on `laravel-rust` 0.1.0 with SQLite enabled. Models use the real `Json<Value>` cast and migrations create JSON columns. SQLite builds need a C compiler. Do not publish this crate or these guides.
