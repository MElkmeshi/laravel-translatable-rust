---
title: Serializing translations
weight: 1
---

The real model's Serde serialization includes raw locale maps. Keep these raw JSON values for persistence.

`item.translations(&settings).to_array()?` returns all declared locale maps with `access_translation` applied to each value. `to_localized_array()?` replaces each map with its current-locale value. Nested fields preserve their siblings and other serialized model fields remain intact.

Customize the returned map in application code rather than overriding framework serialization. Never pass a localized presentation map to a create/update builder: doing so would discard the other locales.
