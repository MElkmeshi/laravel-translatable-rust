---
title: Available events
weight: 1
---

`set_translation(...).await?` sends a typed `TranslationHasBeenSetEvent` through `laravel::event::dispatch`. It contains the serialized model and the key, locale, old value, and new stored value. There is no string-named local dispatcher.

```rust
use laravel::{Application, config::Env};
use laravel::event::Event;
use spatie_translatable::TranslationHasBeenSetEvent;

let app = Application::configure()
    .replace_env(Env::default())
    .with_events(|events, _| {
        events.listen(|event: Event<TranslationHasBeenSetEvent>| async move {
            eprintln!("Changed {} in {}", event.key, event.locale);
        });
    })
    .create();
```

Setters must run inside a request, command, or `Application::scope`. Listener failures propagate, leaving the in-memory field changed but not saved. A missing old translation is represented by an empty string. Bulk setters dispatch per locale; clearing with an empty map does not dispatch.

These are translation-set events, not save notifications. The real framework normally defers listeners inside database transactions until commit. A rollback discards held events; an after-commit listener failure cannot undo an already committed database write. Outside transactions, awaiting the setter awaits its listeners immediately.
