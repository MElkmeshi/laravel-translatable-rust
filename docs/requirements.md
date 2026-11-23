---
title: Requirements
weight: 3
---

The spatie-translatable package requires **Rust 1.89+** and uses edition **2024**.

This package uses JSON columns. Models must implement `Model` and `HasTranslations`, with an `Events` dispatcher for translation changes. The examples use SQLite and need a C compiler to build it.
