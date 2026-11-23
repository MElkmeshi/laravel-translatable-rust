---
title: Available events
weight: 1
---

Right after calling `set_translation`, the `TranslationHasBeenSetEvent::NAME` event will be fired.

This is how that event looks like:

```rust
use serde_json::Value;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct TranslationHasBeenSetEvent {
    pub model: Value,
    pub key: String,
    pub locale: String,
    pub old_value: Value,
    pub new_value: Value,
}
# let event = spatie_translatable::TranslationHasBeenSetEvent {
#     model: serde_json::json!({"id": 1}), key: "name".into(), locale: "en".into(),
#     old_value: serde_json::json!(""), new_value: serde_json::json!("Hello"),
# };
# let documented: TranslationHasBeenSetEvent = serde_json::from_value(serde_json::to_value(event)?)?;
# assert_eq!(documented.new_value, "Hello");
# Ok::<(), serde_json::Error>(())
```
