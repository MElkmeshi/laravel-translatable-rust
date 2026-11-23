---
title: Available events
weight: 1
---

Right after calling `set_translation`, the `TranslationHasBeenSetEvent::NAME` event will be fired.

The event contains these fields:

```rust
use spatie_translatable::{TranslationHasBeenSetEvent, json};

let change = TranslationHasBeenSetEvent {
    model: json!({"id": 1, "name": {"en": "Hello"}}),
    key: "name".into(),
    locale: "en".into(),
    old_value: json!(""),
    new_value: json!("Hello"),
};
# assert_eq!(change.new_value, json!("Hello"));
```

In your listener, deserialize `event.payload` as `TranslationHasBeenSetEvent` to read these fields.
