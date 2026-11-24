---
title: Validating translations
weight: 6
---

Use your application's validator to check translated attributes before saving them. For uniqueness, query the relevant locale's value and exclude the current record when updating. Enforce database constraints where possible so concurrent writes cannot bypass validation.
