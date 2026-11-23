---
title: Usage with factories
weight: 1
---

A small helper for making translations has been added for use in factories:

This is what a few possible usages look like:

```rust
use spatie_translatable::{factory_translations, json};

# let translations =
factory_translations(&["en"], "english")?;
// {"en": "english"}
# assert_eq!(json!(translations), json!({"en": "english"}));

# let translations =
factory_translations(&["en", "nl"], "english")?;
// {"en": "english", "nl": "english"}
# assert_eq!(json!(translations), json!({"en": "english", "nl": "english"}));

# let translations =
factory_translations(&["en", "nl"], json!(["english", "dutch"]))?;
// {"en": "english", "nl": "dutch"}
# assert_eq!(json!(translations), json!({"en": "english", "nl": "dutch"}));
# Ok::<(), spatie_translatable::Error>(())
```

The helper can also be used outside of factories using the following syntax:

```rust
# use spatie_translatable::{factory_translations, json};
# let translations =
factory_translations(&["en"], "english")?;
// {"en": "english"}
# assert_eq!(json!(translations), json!({"en": "english"}));
# Ok::<(), spatie_translatable::Error>(())
```

## In a Factory

```rust
use spatie_translatable::{Attributes, Result, factory_translations, json};

struct UserFactory;

impl UserFactory {
    pub fn definition(&self) -> Result<Attributes> {
        Ok(json!({
            "bio": factory_translations(&["en"], "english")?,
        }).as_object().unwrap().clone())
    }
}
# assert_eq!(json!(UserFactory.definition()?), json!({"bio": {"en": "english"}}));
# Ok::<(), spatie_translatable::Error>(())
```
