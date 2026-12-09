---
title: Requirements
weight: 3
---

The spatie-laravel-translatable package requires **Rust 1.99+** and uses edition **2024**.

This release requires Laravel Rust 0.3 or newer through package-tools 0.1.8. The direct Laravel requirement remains >=0.1.0, <1.0. Select SQLite, MySQL, or PostgreSQL in your application; no database driver is enabled by default. Models use the native `Json<Value>` cast and migrations create JSON columns. SQLite builds need a C compiler. Install the package from crates.io as shown in [Installation & setup](installation-setup.md).
