---
title: Validating translations
weight: 6
---

If you want to validate an attribute for uniqueness before saving or updating the database, query the translated value first:

```rust
use spatie_translatable::{Comparison, Query, TranslationQuery};

let mut query = Query::default();
query.where_json_contains_locale("name", "en", "Taken name", Comparison::Equal);
```

Run the query before showing validation feedback. Enforce uniqueness with a database constraint or transaction too, so concurrent writes cannot create duplicates. This package does not include a uniqueness validator.
