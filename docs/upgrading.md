---
title: Upgrading
weight: 3
---

The private integration now depends on the real `laravel-rust` 0.1.0 crates. Rust 1.99+ is required. The local contracts and stand-in runtime have been removed.

- Replace manual `Model` implementations and attribute bags with `#[laravel::model::model]` and typed `Json<Value>` columns.
- Implement `translation_attribute` and `translation_attribute_mut` for each JSON column instead of exposing a flattened attribute map.
- Drop the `events` argument from `translations`. Await setters and removals inside a real application scope. Register typed `Event<TranslationHasBeenSetEvent>` listeners.
- Replace `Models::save/find` with model create/update/find builders. Edit a clone, then submit its columns through the original model's typed update builder so change detection works.
- Apply scopes directly to the real model or table builder; they now consume and return it. Pass native comparison values such as strings or integers.
- `Comparison::Like` now explicitly means case-sensitive matching; use `LikeInsensitive` for the framework's default LIKE behavior.
- Configure `Translatable` with the real typed config/container. The framework has no locale subsystem; explicitly set this package's locale/fallback settings per application or request.
- Use application-approved language tags in query locales. The framework's path grammar cannot represent every arbitrary literal JSON key supported by the old stand-in.

Back up stored translations before changing the schema. Read and verify representative records before migrating production data.
